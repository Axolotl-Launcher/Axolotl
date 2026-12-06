#![cfg_attr(
// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
#![recursion_limit = "256"]

use native_dialog::{DialogBuilder, MessageLevel};
use serde::Serialize;
use std::sync::atomic::Ordering;
use std::{
    env, fs,
    io::Read,
    path::{Component, Path, PathBuf},
    sync::OnceLock,
    time::Instant,
};
use tauri::{
    Emitter, Listener, Manager,
    http::{Response, StatusCode, header},
};
use tauri_plugin_fs::FsExt;
use theseus::prelude::*;

mod api;
#[cfg(any(target_os = "linux", test))]
mod appimage;
mod error;
#[cfg(windows)]
#[path = "../../installer-ui/src/executable_install.rs"]
mod executable_install;
mod exit_barrier;
mod lightweight_mode;
mod mod_translation;
mod portable;
#[cfg(windows)]
#[path = "../../installer-ui/src/portable_update.rs"]
mod portable_update;
mod seed_map;
mod window_frame;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdatePreferences {
    immediate_update_fetch: bool,
    updates_paused: bool,
}

#[cfg(target_os = "macos")]
mod macos;

#[cfg(feature = "updater")]
mod updater_impl;
#[cfg(not(feature = "updater"))]
mod updater_impl_noop;

const BLOCKBENCH_SKIN_RESOURCE_DIR: &str = "resources/blockbench-skin";

static PROCESS_STARTED: OnceLock<Instant> = OnceLock::new();

fn startup_phase(phase: &'static str) {
    if let Some(started) = PROCESS_STARTED.get() {
        tracing::info!(
            phase,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "Startup timing"
        );
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct FrontendStartupTiming {
    navigation_start_unix_ms: u64,
    document_response_start_ms: Option<u64>,
    document_response_end_ms: Option<u64>,
    dom_interactive_ms: Option<u64>,
    entry_evaluated_ms: Option<u64>,
    mount_started_ms: Option<u64>,
    mount_finished_ms: Option<u64>,
    initialize_sent_ms: u64,
}

/// A toast trigger writes settings through the pool, whose SQLite
/// `busy_timeout` is 30 s — longer than the exit hard cap. Bound the write so
/// a contended database cannot preempt the install or the database close.
#[cfg(feature = "updater")]
const CHANGELOG_TOAST_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(10);

fn blockbench_skin_response(
    path: &str,
    resource_dir: &Path,
) -> Response<Vec<u8>> {
    let requested_path = path.trim_start_matches('/');
    let requested_path = if requested_path.is_empty() {
        "index.html"
    } else {
        requested_path
    };
    let relative_path = Path::new(requested_path);
    if relative_path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Vec::new())
            .expect("failed to build Blockbench skin response");
    }

    let is_compressed_bundle = requested_path == "dist/skin.bundle.js";
    let file_path = resource_dir.join(if is_compressed_bundle {
        PathBuf::from("dist/skin.bundle.js.gz")
    } else {
        relative_path.to_path_buf()
    });
    let contents = match fs::read(file_path) {
        Ok(contents) => contents,
        Err(_) => {
            return Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new())
                .expect("failed to build Blockbench skin response");
        }
    };
    let contents = if is_compressed_bundle {
        let mut decompressed = Vec::new();
        if flate2::read::GzDecoder::new(contents.as_slice())
            .read_to_end(&mut decompressed)
            .is_err()
        {
            return Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(Vec::new())
                .expect("failed to build Blockbench skin response");
        }
        decompressed
    } else {
        contents
    };

    let content_type = match relative_path
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("ico") => "image/x-icon",
        _ => "text/html; charset=utf-8",
    };
    let response =
        Response::builder().header(header::CONTENT_TYPE, content_type);
    response
        .body(contents)
        .expect("failed to build Blockbench skin response")
}

fn is_allowed_blockbench_skin_request(
    request: &tauri::http::Request<Vec<u8>>,
) -> bool {
    if !matches!(
        request.uri().host(),
        Some("localhost" | "axolotl-skin.localhost")
    ) {
        return false;
    }

    const ALLOWED_ORIGINS: [&str; 6] = [
        "http://127.0.0.1:5201",
        "http://tauri.localhost",
        "https://tauri.localhost",
        "tauri://localhost",
        "axolotl-skin://localhost",
        "http://axolotl-skin.localhost",
    ];
    let is_allowed_source = |value: &str| {
        ALLOWED_ORIGINS.iter().any(|origin| {
            value == *origin || value.starts_with(&format!("{origin}/"))
        })
    };

    if let Some(origin) = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    {
        if !is_allowed_source(origin) {
            return false;
        }

        if let Some(referer) = request
            .headers()
            .get(header::REFERER)
            .and_then(|value| value.to_str().ok())
        {
            return is_skin_editor_referer(referer, &is_allowed_source);
        }

        return true;
    }

    let Some(referer) = request
        .headers()
        .get(header::REFERER)
        .and_then(|value| value.to_str().ok())
    else {
        // WKWebView omits both Origin and Referer for custom-scheme iframe
        // navigations and their subresources. The handler only exposes packaged
        // editor assets, so a host-validated request remains safe to serve.
        return true;
    };

    is_skin_editor_referer(referer, &is_allowed_source)
}

fn is_skin_editor_referer(
    referer: &str,
    is_allowed_source: &impl Fn(&str) -> bool,
) -> bool {
    let Ok(url) = referer.parse::<url::Url>() else {
        return false;
    };
    if !is_allowed_source(url.origin().ascii_serialization().as_str()) {
        return false;
    }
    if url.path() == "/index.html" {
        return url
            .query_pairs()
            .any(|(key, value)| key == "embed" && value == "skin");
    }
    // Top-level iframe navigation initiated by the launcher, whose route
    // path (e.g. `/` or `/lab/skin-editor`) is never `/index.html`.
    true
}

// Should be called in launcher initialization
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn initialize_state(
    app: tauri::AppHandle,
    frontend_timing: Option<FrontendStartupTiming>,
) -> api::Result<Option<theseus::state::DirectoryMoveWarning>> {
    startup_phase("initialize_received");
    if let Some(timing) = frontend_timing {
        tracing::info!(
            navigation_start_unix_ms = timing.navigation_start_unix_ms,
            document_response_start_ms = ?timing.document_response_start_ms,
            document_response_end_ms = ?timing.document_response_end_ms,
            dom_interactive_ms = ?timing.dom_interactive_ms,
            entry_evaluated_ms = ?timing.entry_evaluated_ms,
            mount_started_ms = ?timing.mount_started_ms,
            mount_finished_ms = ?timing.mount_finished_ms,
            initialize_sent_ms = timing.initialize_sent_ms,
            "Webview startup timing (offsets from navigation start)"
        );
    }
    tracing::info!("Initializing app event state...");
    theseus::EventState::init(app.clone()).await?;
    startup_phase("event_state_initialized");

    tracing::info!("Initializing app state...");
    State::init(app.config().identifier.clone()).await?;
    startup_phase("launcher_state_initialized");
    api::resources::initialize_content_refresh_events(&app).await?;
    api::mcp::initialize(&app).await;
    api::observability_mcp::initialize(&app).await;
    startup_phase("app_services_initialized");
    let anti_piracy_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let status = theseus::anti_piracy::check_region().await;
        if let Err(error) =
            anti_piracy_app.emit("anti-piracy-status-changed", status)
        {
            tracing::warn!(%error, "Could not notify frontend of offline account eligibility");
        }
    });
    // A recreated webview must not recover or interrupt backup operations a second time.
    static BACKUP_STARTUP: tokio::sync::OnceCell<()> =
        tokio::sync::OnceCell::const_new();
    BACKUP_STARTUP.get_or_try_init(|| async {
        startup_phase("backup_repository_recovery_started");
        theseus::instance::recover_backup_repository().await?;
        startup_phase("backup_repository_recovery_completed");
        tauri::async_runtime::spawn(async {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            if let Some(state) = State::get_if_initialized()
                && let Err(error) = state.maintain_database_backups().await
            {
                tracing::warn!(%error, "Failed to prune old database backups");
            }
            if let Err(error) = theseus::instance::maintain_backup_repository().await {
                tracing::warn!(%error, "Failed to maintain the instance backup repository");
            }
        });
        Ok::<(), theseus::Error>(())
    }).await?;

    // The logger starts before the database is available, so the stored level
    // is applied here once settings can be read. Beta keeps enough detail for
    // diagnostics by requiring DEBUG or TRACE.
    match theseus::settings::get().await {
        Ok(mut settings) => {
            match resolve_update_channel(&app).await {
                Ok(channel) => {
                    let log_level = api::settings::log_level_for_channel(
                        &channel,
                        &settings.log_level,
                    );
                    if log_level != settings.log_level {
                        settings.log_level = log_level;
                        if let Err(error) = theseus::settings::patch(
                                serde_json::json!({ "log_level": settings.log_level }),
                        )
                        .await
                        {
                            tracing::warn!(
                                "Could not save the Beta log level: {error}"
                            );
                        }
                    }
                }
                Err(error) => {
                    tracing::warn!(
                        "Could not resolve the update channel: {error}"
                    );
                }
            }

            if std::env::var_os("RUST_LOG").is_none()
                && let Err(error) = theseus::set_log_level(&settings.log_level)
            {
                tracing::warn!("Keeping the default log level: {error}");
            }
        }
        Err(error) => {
            tracing::warn!("Could not read the stored log level: {error}");
        }
    }
    startup_phase("startup_log_level_resolved");

    let state = State::get().await?;
    // Do not start accepting group writes until the legacy import succeeds.
    // The JSON store becomes authoritative after the first write; swallowing
    // this error would let a fallback Favorites-only store overwrite groups
    // that still exist in SQLite.
    theseus::state::instance_groups::ensure_imported(&state).await?;
    startup_phase("instance_groups_initialized");

    app.asset_protocol_scope()
        .allow_directory(state.directories.caches_dir(), true)?;
    app.asset_protocol_scope()
        .allow_directory(state.directories.caches_dir().join("icons"), true)?;
    app.asset_protocol_scope()
        .allow_directory(state.directories.instances_dir(), true)?;
    app.asset_protocol_scope()
        .allow_directory(state.directories.servers_dir(), true)?;
    app.fs_scope()
        .allow_directory(state.directories.instances_dir(), true)?;
    app.asset_protocol_scope()
        .allow_directory(state.directories.servers_dir(), true)?;
    app.fs_scope()
        .allow_directory(state.directories.servers_dir(), true)?;

    startup_phase("initialize_completed");
    Ok(state.directory_move_warning().cloned())
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn get_update_channel(app: tauri::AppHandle) -> api::Result<String> {
    resolve_update_channel(&app).await
}

async fn resolve_update_channel<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
) -> api::Result<String> {
    let settings_dir = update_channel_settings_dir(app)?;
    let state = theseus::read_update_channel_state(&settings_dir).await?;
    let channel = state
        .active_channel
        .unwrap_or_else(|| theseus::default_update_channel().to_string());

    match channel.as_str() {
        "release" | "beta" => Ok(channel),
        _ => Err(theseus::Error::from(theseus::ErrorKind::FSError(
            "Update channel settings are invalid".to_string(),
        ))
        .into()),
    }
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn set_update_channel(
    app: tauri::AppHandle,
    channel: String,
) -> api::Result<()> {
    if !matches!(channel.as_str(), "release" | "beta") {
        return Err(theseus::Error::from(theseus::ErrorKind::FSError(
            "Invalid update channel".to_string(),
        ))
        .into());
    }

    let settings_dir = update_channel_settings_dir(&app)?;
    let mut state = theseus::read_update_channel_state(&settings_dir).await?;
    state.active_channel = Some(channel);
    write_update_channel_state(&app, &state)
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn get_update_preferences(
    app: tauri::AppHandle,
) -> api::Result<UpdatePreferences> {
    let settings_dir = update_channel_settings_dir(&app)?;
    let state = theseus::read_update_channel_state(&settings_dir).await?;
    let is_beta = match state.active_channel.as_deref() {
        Some("beta") => true,
        Some("release") => false,
        _ => theseus::default_update_channel() == "beta",
    };
    Ok(UpdatePreferences {
        immediate_update_fetch: is_beta
            || state.immediate_update_fetch.unwrap_or(false),
        updates_paused: state.updates_paused.unwrap_or(false),
    })
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn set_update_preferences(
    app: tauri::AppHandle,
    immediate_update_fetch: bool,
    updates_paused: bool,
) -> api::Result<()> {
    let settings_dir = update_channel_settings_dir(&app)?;
    let mut state = theseus::read_update_channel_state(&settings_dir).await?;
    state.immediate_update_fetch = Some(immediate_update_fetch);
    state.updates_paused = Some(updates_paused);
    write_update_channel_state(&app, &state)
}

fn update_channel_settings_dir<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
) -> api::Result<PathBuf> {
    theseus::DirectoryInfo::initial_settings_dir_path(&app.config().identifier)
        .ok_or_else(|| {
            theseus::Error::from(theseus::ErrorKind::FSError(
                "Could not find update channel settings directory".to_string(),
            ))
            .into()
        })
}

fn write_update_channel_state(
    app: &tauri::AppHandle,
    state: &theseus::UpdateChannelState,
) -> api::Result<()> {
    let settings_dir = update_channel_settings_dir(app)?;
    let path = theseus::update_channel_state_file_path(&settings_dir);
    std::fs::create_dir_all(&settings_dir)?;
    let temporary_path = settings_dir.join("update-channel.json.tmp");
    let contents = serde_json::to_vec(state).map_err(|error| {
        theseus::Error::from(theseus::ErrorKind::OtherError(error.to_string()))
    })?;
    std::fs::write(&temporary_path, contents)?;
    std::fs::rename(temporary_path, path)?;
    Ok(())
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn backup_app_db_for_update(
    app: tauri::AppHandle,
    version: String,
) -> api::Result<()> {
    theseus::backup_current_app_db_for_update(
        &app.config().identifier,
        &version,
    )
    .await?;
    Ok(())
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn set_discord_activity(activity: String) -> api::Result<()> {
    let state = State::get().await?;
    state
        .discord_rpc
        .set_launcher_activity(&activity, true)
        .await?;
    Ok(())
}

// Should be call once Vue has mounted the app
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
fn show_window(app: tauri::AppHandle) {
    let win = app.get_window("main").unwrap();
    if let Err(e) = window_frame::present_main_window(&win, true) {
        DialogBuilder::message()
            .set_level(MessageLevel::Error)
            .set_title("Initialization error")
            .set_text(format!(
                "Cannot display application window due to an error:\n{e}"
            ))
            .alert()
            .show()
            .unwrap();
        panic!("cannot display application window")
    }
}

/// Records that the launcher shell has rendered its first initialized frame.
/// Startup work that is not needed for first paint waits for this signal, so
/// it must not be sent while only the splash screen is mounted.
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
fn frontend_ready() {
    startup_phase("frontend_first_initialized_frame_reported");
    State::mark_frontend_ready();
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn set_transparent_window_frame(
    enabled: bool,
    window: tauri::Window,
) -> Result<window_frame::FrameResult, String> {
    window_frame::apply_frame(enabled, &window).await
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
fn is_dev() -> bool {
    cfg!(debug_assertions)
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
fn are_updates_enabled() -> bool {
    true
}

#[cfg(feature = "updater")]
pub use updater_impl::*;

#[cfg(not(feature = "updater"))]
pub use updater_impl_noop::*;

// Toggles decorations
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn toggle_decorations(b: bool, window: tauri::Window) -> api::Result<()> {
    window.set_decorations(b).map_err(|e| {
        theseus::Error::from(theseus::ErrorKind::OtherError(format!(
            "Failed to toggle decorations: {e}"
        )))
    })?;
    Ok(())
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn restart_app(app: tauri::AppHandle) -> api::Result<()> {
    if theseus::State::initialized()
        && theseus::instance::has_active_backup_operations().await?
    {
        return Err(theseus::Error::from(theseus::ErrorKind::InputError(
            "Backup operations are still running".to_string(),
        ))
        .into());
    }
    // `AppHandle::restart` skips `ExitRequested` and `Exit` on the main thread
    // and parks the calling thread otherwise. Requesting the restart always
    // runs the exit barrier, which closes the database before relaunching.
    exit_barrier::Restarter::request_restart(&app);
    Ok(())
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn exit_app(app: tauri::AppHandle, force: bool) -> api::Result<()> {
    if theseus::State::initialized()
        && theseus::instance::has_active_backup_operations().await?
    {
        if !force {
            return Err(theseus::Error::from(theseus::ErrorKind::InputError(
                "Backup operations are still running".to_string(),
            ))
            .into());
        }
        if theseus::instance::has_active_backup_repository_move().await? {
            return Err(theseus::Error::from(theseus::ErrorKind::InputError(
                "The launcher cannot force exit while the backup repository is being moved"
                    .to_string(),
            ))
            .into());
        }
        theseus::instance::interrupt_active_backup_operations().await?;
    }
    request_launcher_exit(&app, 0);
    Ok(())
}

fn request_launcher_exit(app: &tauri::AppHandle, code: i32) {
    if exit_barrier::prepared_exit_allowed() {
        return;
    }
    let update_pending = update_is_pending(app);
    let intent = if update_pending {
        exit_barrier::ExitIntent::Update
    } else {
        exit_barrier::ExitIntent::Exit
    };
    let Some(pass) = exit_barrier::begin_with(
        exit_barrier::now_millis(),
        exit_barrier::cap_for(intent),
    ) else {
        return;
    };
    exit_barrier::watch_hard_cap();
    let app = app.clone();
    std::thread::spawn(move || {
        run_exit_steps(&app);
        if !update_pending {
            exit_barrier::mark_pool_closed();
            finish_database_session();
        }
        exit_barrier::allow_prepared_exit();
        drop(pass);
        app.exit(code);
    });
}

fn finish_database_session() {
    if let Some(state) = State::get_if_initialized()
        && let Err(error) =
            tauri::async_runtime::block_on(state.finish_database_session())
    {
        tracing::warn!(%error, "Could not record a clean database shutdown");
    }
}

impl exit_barrier::Restarter for tauri::AppHandle {
    fn request_restart(&self) {
        tauri::AppHandle::request_restart(self);
    }
}

/// The loss list at exit. Install jobs whose runner is still alive are L3, so
/// the barrier never aborts them; the next start settles them as interrupted.
/// Whether one is mid-publish is not known in memory; its operation journal
/// holds the publish point for startup reconciliation. An L0 driver that has
/// not left after its quiesce is listed with its last safety point.
///
/// Today only install jobs (L3) and the L0 driver are enumerable here. The
/// scheduler's L1/L2 work is stopped through the background-services shutdown,
/// and no production writer exists for the other levels; the non-L3
/// `settle_leftovers` arms and their loss variants stay for the writers that
/// land with the supervisor path.
fn exit_losses() -> Vec<exit_barrier::Loss> {
    let jobs = State::get_if_initialized()
        .map(|state| state.running_install_jobs())
        .unwrap_or_default();
    let mut losses = exit_barrier::settle_leftovers(
        jobs.into_iter()
            .map(|job| exit_barrier::Leftover {
                level: theseus::scheduler::tag::Level::L3,
                label: format!("install job {job}"),
                publishing: false,
                abort: Box::new(|| {}),
            })
            .collect(),
    );
    if let Some(safety_point) =
        theseus::scheduler::l0::wait_exit(std::time::Instant::now())
    {
        let label = if safety_point == 0 {
            "L0 driver, no safety point recorded".to_string()
        } else {
            format!(
                "L0 driver, last safety point at {safety_point} ms since the epoch"
            )
        };
        losses.push(exit_barrier::Loss::Abandoned {
            level: theseus::scheduler::tag::Level::L0,
            label,
        });
    }
    losses
}

#[cfg(feature = "updater")]
fn update_is_pending(app: &tauri::AppHandle) -> bool {
    app.state::<PendingUpdateData>()
        .inner()
        .0
        .lock()
        .unwrap()
        .is_some()
}

#[cfg(not(feature = "updater"))]
fn update_is_pending(_app: &tauri::AppHandle) -> bool {
    false
}

/// Steps 2–5 of the exit barrier. Ordinary closes run them before native exit.
/// The event handlers cover a Tauri restart and a macOS Quit that reaches
/// `RunEvent::Exit` directly.
fn run_exit_steps(app: &tauri::AppHandle) {
    // Stop the debounced retry before the bounded exit flush: otherwise it
    // could wake during database shutdown or the installer and start an
    // untimed Mojang request.
    theseus::minecraft_skins::begin_shutdown_flush();
    let flush = exit_barrier::block_on_with_timeout(
        exit_barrier::SKIN_FLUSH_TIMEOUT,
        theseus::minecraft_skins::flush_pending_skin_change,
    );
    match flush {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(
            "Failed to flush pending Minecraft skin change before exit: {error}"
        ),
        Err(_) => tracing::warn!(
            "Pending Minecraft skin change did not flush within {} s",
            exit_barrier::SKIN_FLUSH_TIMEOUT.as_secs()
        ),
    }
    // L0 quiesces while the services and servers stop, so its exit window
    // overlaps steps 3 and 4.
    theseus::scheduler::l0::request_exit();
    let l0_exit_by = std::time::Instant::now()
        + theseus::scheduler::l0::executor::EXIT_WINDOW;
    tauri::async_runtime::block_on(async {
        let services = async {
            if let Err(error) = theseus::multiplayer::shutdown().await {
                tracing::warn!(
                    "Failed to stop multiplayer services before exit: {error}"
                );
            }
            api::mcp::shutdown(app).await;
            api::observability_mcp::shutdown(app).await;
        };
        if tokio::time::timeout(exit_barrier::SOFT_WINDOW, services)
            .await
            .is_err()
        {
            tracing::warn!("Services did not stop within the exit soft window");
        }
        let killed = theseus::servers::shutdown_all().await;
        if killed > 0 {
            tracing::info!(
                "Killed {killed} dedicated server process(es) after the shutdown budget"
            );
        }
        if let Some(state) = State::get_if_initialized() {
            state.shutdown().await;
        }
    });
    theseus::scheduler::l0::wait_exit(l0_exit_by);
    exit_barrier::record(&exit_losses());
    if theseus::observability::is_enabled()
        && !theseus::observability::flush(std::time::Duration::from_secs(3))
    {
        tracing::warn!("OTLP telemetry did not flush within the exit budget");
    }
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn check_symlink_capability() -> api::Result<String> {
    let capability = theseus::symlink::check_symlink_capability().await?;
    Ok(match capability {
        theseus::SymlinkCapability::Supported => "supported",
        theseus::SymlinkCapability::RequiresAdmin => "requires_admin",
        theseus::SymlinkCapability::Unsupported => "unsupported",
    }
    .to_string())
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
fn is_elevated() -> bool {
    theseus::is_process_elevated()
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
fn allow_symlink_target(app: tauri::AppHandle, path: String) {
    use tauri_plugin_fs::FsExt;
    let _ = app.fs_scope().allow_directory(&path, true);
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
async fn set_restart_after_pending_update(
    should_restart: bool,
) -> api::Result<()> {
    let state = State::get().await?;
    state
        .restart_after_pending_update
        .store(should_restart, Ordering::Relaxed);
    Ok(())
}

// macOS caps each process at 256 open file descriptors by default
// (RLIMIT_NOFILE soft limit). The launcher's high download concurrency
// (up to 128 concurrent downloads, each split into multiple segments)
// easily exhausts this, causing "Too many open files (os error 24)"
// failures while installing modpacks. Raise the soft limit up to macOS's
// per-process ceiling (kern.maxfilesperproc, ~10240) at startup.
#[cfg(target_os = "macos")]
fn raise_file_descriptor_limit() {
    // SAFETY: Called at the start of main() before any threads or tokio
    // runtime are spawned.
    unsafe {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) != 0 {
            eprintln!(
                "Failed to read RLIMIT_NOFILE: {}",
                std::io::Error::last_os_error()
            );
            return;
        }
        // The hard limit is usually unlimited (-1); cap the target so
        // setrlimit is accepted by the kernel.
        const TARGET: libc::rlim_t = 10240;
        let new_cur = if limit.rlim_max == libc::RLIM_INFINITY {
            TARGET
        } else {
            limit.rlim_max.min(TARGET)
        };
        if new_cur <= limit.rlim_cur {
            return;
        }
        limit.rlim_cur = new_cur;
        if libc::setrlimit(libc::RLIMIT_NOFILE, &limit) != 0 {
            eprintln!(
                "Failed to raise RLIMIT_NOFILE to {new_cur}: {}",
                std::io::Error::last_os_error()
            );
        }
    }
}

// if Tauri app is called with arguments, then those arguments will be treated as commands
// ie: deep links or filepaths for .mrpacks
fn main() {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().as_deref()
        == Some(std::ffi::OsStr::new(theseus::hongshi::KERNEL_ARGUMENT))
    {
        std::process::exit(theseus::hongshi::run_embedded_kernel(
            &arguments.collect::<Vec<_>>(),
        ));
    }
    let _ = PROCESS_STARTED.set(Instant::now());
    #[cfg(windows)]
    if let Err(error) = std::env::current_exe()
        .map_err(|error| error.to_string())
        .and_then(|executable| portable_update::recover(&executable))
    {
        let _ = DialogBuilder::message()
            .set_level(MessageLevel::Error)
            .set_title("Portable update")
            .set_text(error)
            .alert()
            .show();
        return;
    }
    // Initialize portable mode first (checks .Axolotl folder and sets THESEUS_CONFIG_DIR)
    // SAFETY: Called at the start of main() before any threads or tokio runtime are spawned
    let _portable = unsafe { portable::init_portable_mode() };

    // macOS limits the per-process file descriptor count to 256 by default,
    // which the launcher's download concurrency exhausts during installs.
    #[cfg(target_os = "macos")]
    raise_file_descriptor_limit();

    #[cfg(target_os = "windows")]
    if std::env::args_os().any(|argument| argument == "--memory-optimize") {
        std::process::exit(theseus::memory::optimize_current_process_context());
    }

    // Short-lived elevated helper entry: create a directory/file link with
    // administrator privileges, report the outcome through a result file, and
    // exit immediately. The main launcher process is never elevated.
    #[cfg(target_os = "windows")]
    {
        let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
        if let Some(index) = args
            .iter()
            .position(|argument| argument == "--elevated-create-link")
        {
            let payload = args
                .get(index + 1)
                .cloned()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            std::process::exit(theseus::symlink::create_link_elevated_helper(
                &payload,
            ));
        }
    }

    #[cfg(target_os = "linux")]
    appimage::prefer_host_tools();

    // Workaround: NVIDIA's proprietary EGL driver crashes WebKitGTK's DMA-BUF renderer
    #[cfg(target_os = "linux")]
    if env::var_os("__NV_DISABLE_EXPLICIT_SYNC").is_none()
        && std::path::Path::new("/proc/driver/nvidia/version").exists()
    {
        // SAFETY: This is called before any threads are spawned in main()
        unsafe { env::set_var("__NV_DISABLE_EXPLICIT_SYNC", "1") }
    }

    /*
        tracing is set based on the environment variable RUST_LOG=xxx, depending on the amount of logs to show
            ERROR > WARN > INFO > DEBUG > TRACE
        eg. RUST_LOG=info will show info, warn, and error logs
            RUST_LOG="theseus=trace" will show *all* messages but from theseus only (and not dependencies using similar crates)
            RUST_LOG="theseus=trace" will show *all* messages but from theseus only (and not dependencies using similar crates)

        Error messages returned to Tauri will display as traced error logs if they return an error.
        This will also include an attached span trace if the error is from a tracing error, and the level is set to info, debug, or trace

        on unix:
            RUST_LOG="theseus=trace" {run command}

    */

    // Configure the tokio runtime with a larger thread stack size to prevent
    // stack overflows on Windows during deep async call chains (e.g. pack
    // import). The /STACK linker flag in .cargo/config.toml only affects the
    // main thread, not tokio worker threads.
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(16 * 1024 * 1024)
        .build()
        .expect("failed to build tokio runtime");
    let handle = rt.handle().clone();
    // SAFETY: tauri::async_runtime::set() takes a Handle by value but does not
    // take ownership of the Runtime itself — Tauri expects the runtime to
    // outlive main(). Since the Handle borrows the Runtime internally, we must
    // leak the Runtime here so its worker threads and timer heap live for the
    // process lifetime. The OS will reclaim the leaked pages on exit. The
    // alternative (wrapping in an Arc and passing it to a permanent scope) is
    // not supported by the tauri::async_runtime API.
    std::mem::forget(rt);
    tauri::async_runtime::set(handle);

    #[cfg(dev)]
    let tauri_context = tauri::generate_context!();
    #[cfg(not(dev))]
    let tauri_context = tauri::tauri_build_context!();

    let _log_guard = theseus::start_logger(&tauri_context.config().identifier);
    theseus::scheduler::panic::install_panic_hook(
        &tauri_context.config().identifier,
    );

    tracing::info!("Initialized tracing subscriber. Loading Axolotl Launcher!");

    let mut builder = tauri::Builder::default()
        .register_uri_scheme_protocol(
            "axolotl-skin",
            move |context, request| {
                if !is_allowed_blockbench_skin_request(&request) {
                    return Response::builder()
                    .status(StatusCode::FORBIDDEN)
                    .body(Vec::new())
                    .expect(
                        "failed to build Blockbench skin forbidden response",
                    );
                }
                let resource_dir = context
                    .app_handle()
                    .path()
                    .resource_dir()
                    .expect("failed to resolve Tauri resource directory")
                    .join(BLOCKBENCH_SKIN_RESOURCE_DIR);
                blockbench_skin_response(request.uri().path(), &resource_dir)
            },
        )
        .register_uri_scheme_protocol(
            "axolotl-theme",
            move |context, request| {
                api::theme_pack::protocol_response(
                    context.app_handle(),
                    &request,
                )
            },
        );

    #[cfg(feature = "updater")]
    {
        use tauri_plugin_http::reqwest::header::{HeaderValue, USER_AGENT};
        use theseus::launcher_user_agent;
        builder = builder.plugin(
            tauri_plugin_updater::Builder::new()
                .header(
                    USER_AGENT,
                    HeaderValue::from_str(&launcher_user_agent()).unwrap(),
                )
                .unwrap()
                .build(),
        );
    }

    builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(payload) = args.get(1) {
                tracing::info!(
                    "Handling deep link from arg {}",
                    api::utils::command_log_label(payload)
                );
                let payload = payload.clone();
                tauri::async_runtime::spawn(api::utils::handle_command(
                    payload,
                ));
            }

            // A second launch must restore the launcher UI. The main window
            // may be hidden or destroyed when the app is in lightweight mode,
            // so focusing it is not enough (see #490).
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = app.state::<lightweight_mode::LightweightMode>()
                    .exit(&app)
                    .await;
            });
        }))
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin({
            let mut window_state_builder =
                tauri_plugin_window_state::Builder::default()
                    .with_filename("app-window-state.json")
                    // Use *only* POSITION and SIZE state flags, because saving VISIBLE causes the `visible: false` to not take effect
                    .with_state_flags(
                        tauri_plugin_window_state::StateFlags::POSITION
                            | tauri_plugin_window_state::StateFlags::SIZE
                            | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                    );

            #[cfg(windows)]
            {
                window_state_builder =
                    window_state_builder.skip_initial_state("main");
            }

            // Use THESEUS_CONFIG_DIR for window state if set (portable mode)
            if let Some(config_dir) = std::env::var_os("THESEUS_CONFIG_DIR") {
                window_state_builder =
                    window_state_builder.with_state_dir(config_dir);
            }

            window_state_builder.build()
        })
        .on_page_load(|webview, payload| {
            if webview.label() == "main" {
                startup_phase(match payload.event() {
                    tauri::webview::PageLoadEvent::Started => {
                        "webview_page_load_started"
                    }
                    tauri::webview::PageLoadEvent::Finished => {
                        "webview_page_load_finished"
                    }
                });
            }
        })
        .setup(|app| {
            // Tauri creates the configured windows before calling setup.
            startup_phase("configured_windows_created");
            lightweight_mode::init(app.handle());
            #[cfg(target_os = "macos")]
            if let Some(window) = app.get_webview_window("main") {
                macos::traffic_lights::install(&window)?;
            }

            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(4)).await;
                if let Some(window) = app_handle.get_window("main")
                    && let Err(error) =
                        window_frame::present_main_window(&window, false)
                {
                    tracing::warn!(%error, "Could not schedule the fallback main window presentation");
                }
            });

            #[cfg(target_os = "macos")]
            {
                let payload = macos::deep_link::get_or_init_payload(app);

                let mtx_copy = payload.payload;
                app.listen("deep-link://new-url", move |url| {
                    let mtx_copy_copy = mtx_copy.clone();
                    let request = url.payload().to_owned();

                    tauri::async_runtime::spawn(async move {
                        tracing::info!(
                            "Handling deep link {}",
                            api::utils::command_log_label(&request)
                        );

                        let mut payload = mtx_copy_copy.lock().await;
                        if payload.is_none() {
                            *payload =
                                api::utils::command_strings(request.clone())
                                    .into_iter()
                                    .next();
                        }

                        let _ = api::utils::handle_command(request).await;
                    });
                });
            };

            #[cfg(not(target_os = "macos"))]
            app.listen("deep-link://new-url", |url| {
                let payload = url.payload().to_owned();
                tracing::info!(
                    "Handling deep link {}",
                    api::utils::command_log_label(&payload)
                );
                tauri::async_runtime::spawn(api::utils::handle_command(
                    payload,
                ));
            });

            #[cfg(target_os = "macos")]
            if let Some(window) = app.get_window("main")
                && let Err(e) = window.set_shadow(true)
            {
                tracing::warn!("Failed to set window shadow: {e}");
            }

            Ok(())
        });

    builder = builder
        .plugin(api::ai::init())
        .plugin(api::third_party_accounts::init())
        .plugin(api::schematics::init())
        .plugin(api::auth::init())
        .plugin(api::import::init())
        .plugin(api::install::init())
        .plugin(api::instance::init())
        .plugin(api::logs::init())
        .plugin(api::jre::init())
        .plugin(api::metadata::init())
        .plugin(api::mcarchive::init())
        .plugin(api::minecraft_skins::init())
        .plugin(api::mod_translation::init())
        .plugin(api::observability::init())
        .plugin(api::process::init())
        .plugin(api::planet_minecraft::init())
        .plugin(api::settings::init())
        .plugin(api::mcp::init())
        .plugin(api::observability_mcp::init())
        .plugin(api::storage::init())
        .plugin(api::system_accent::init())
        .plugin(api::seed_map::init())
        .plugin(api::schematic_preview::init())
        .plugin(api::shortcuts::init())
        .plugin(api::tags::init())
        .plugin(api::telemetry::init())
        .plugin(api::translation::init())
        .plugin(api::utils::init())
        .plugin(api::cache::init())
        .plugin(api::content_search::init())
        .plugin(api::resources::init())
        .plugin(api::curseforge::init())
        .plugin(api::datapacks::init())
        .plugin(api::drop::init())
        .plugin(api::files::init())
        .plugin(api::fonts::init())
        .plugin(api::worlds::init())
        .plugin(api::terracotta::init())
        .plugin(api::multiplayer::init())
        .plugin(api::theme_pack::init())
        .manage(api::files::StudioWatchers::default())
        .plugin(api::servers::init())
        .manage(PendingUpdateData::default())
        .manage(UpdateMethod::detect())
        .invoke_handler(tauri::generate_handler![
            initialize_state,
            get_update_channel,
            set_update_channel,
            get_update_preferences,
            set_update_preferences,
            backup_app_db_for_update,
            set_discord_activity,
            is_dev,
            portable::is_portable_mode,
            are_updates_enabled,
            get_update_size,
            check_app_update,
            enqueue_update_for_installation,
            remove_enqueued_update,
            set_restart_after_pending_update,
            is_apt_linux,
            toggle_decorations,
            set_transparent_window_frame,
            show_window,
            frontend_ready,
            restart_app,
            exit_app,
            check_symlink_capability,
            is_elevated,
            allow_symlink_target,
            lightweight_mode::lightweight_mode_frontend_ready,
            lightweight_mode::lightweight_mode_set_route,
            lightweight_mode::lightweight_mode_enter,
            #[cfg(target_os = "macos")]
            macos::traffic_lights::update_traffic_lights_anchor,
        ]);

    tracing::info!("Initializing app...");
    startup_phase("tauri_build_started");
    let app = builder.build(tauri_context);

    match app {
        Ok(app) => {
            startup_phase("tauri_build_completed");
            app.run(|app, event| {
                if matches!(&event, tauri::RunEvent::Ready) {
                    startup_phase("tauri_event_loop_ready");
                }
                #[cfg(not(any(feature = "updater", target_os = "macos")))]
                let _ = app;

                // Set by an installed update that asked to relaunch; the
                // restart is requested only after the database is closed.
                #[cfg_attr(not(feature = "updater"), allow(unused_mut))]
                let mut restart_after_update = false;

                // Let the native event loop continue while ordinary shutdown
                // work runs. Tauri handles the final prepared request normally.
                if let tauri::RunEvent::ExitRequested { code, api, .. } = &event {
                    if lightweight_mode::prevent_implicit_tray_exit(app, *code) {
                        tracing::debug!("Keeping launcher alive after an implicit tray window exit request");
                        api.prevent_exit();
                        return;
                    }
                    tracing::debug!(?code, "Launcher process exit requested");
                    if exit_barrier::prepared_exit_allowed() {
                        return;
                    }
                    if *code != Some(tauri::RESTART_EXIT_CODE) {
                        api.prevent_exit();
                        request_launcher_exit(app, code.unwrap_or(0));
                        return;
                    }
                    // Tauri restart requests cannot be intercepted with
                    // prevent_exit(). A pending installer keeps its own budget.
                    let intent = if update_is_pending(app) {
                        exit_barrier::ExitIntent::Update
                    } else {
                        exit_barrier::ExitIntent::Restart
                    };
                    let pass = exit_barrier::begin_with(
                        exit_barrier::now_millis(),
                        exit_barrier::cap_for(intent),
                    );
                    if let Some(_pass) = pass {
                        exit_barrier::watch_hard_cap();
                        run_exit_steps(app);
                        // Steps 6–7 still get the ordinary cap after a
                        // restart's extended pass. An update is disarmed until
                        // its install returns, then rearmed.
                        if intent == exit_barrier::ExitIntent::Restart {
                            exit_barrier::rearm(exit_barrier::now_millis());
                        }
                    }
                }
                // macOS Cmd+Q/Dock Quit reaches Exit without ExitRequested.
                // Run the missing steps once; a normal exit already ran them.
                if matches!(&event, tauri::RunEvent::Exit)
                    && !exit_barrier::pass_ran()
                {
                    let intent = if update_is_pending(app) {
                        exit_barrier::ExitIntent::Update
                    } else {
                        exit_barrier::ExitIntent::Exit
                    };
                    let pass = exit_barrier::begin_with(
                        exit_barrier::now_millis(),
                        exit_barrier::cap_for(intent),
                    );
                    if let Some(_pass) = pass {
                        exit_barrier::watch_hard_cap();
                        run_exit_steps(app);
                    }
                }

                #[cfg(feature = "updater")]
                if matches!(&event, tauri::RunEvent::Exit) {
                    let update_data = app.state::<PendingUpdateData>().inner();
                    let should_restart = State::get_if_initialized()
                        .map(|s| {
                            s.restart_after_pending_update.load(Ordering::Relaxed)
                        })
                        .unwrap_or(false);
                    if let Some(update) = update_data.0.lock().unwrap().take()
                    {
                        // Installing waits on the user (an elevation prompt)
                        // by design, so the exit hard cap does not apply.
                        exit_barrier::disarm();

                        fn persist_update_notice(version: Option<String>, failure: Option<theseus::state::PendingUpdateFailure>) {
                            let toast_result =
                                exit_barrier::block_on_with_timeout(
                                    CHANGELOG_TOAST_TIMEOUT,
                                    || settings::patch(serde_json::json!({
                                        "pending_update_toast_for_version": version,
                                        "pending_update_failure": failure
                                    })),
                                );
                            match toast_result {
                                Ok(Ok(_)) => {}
                                Ok(Err(e)) => tracing::warn!(
                                    "Failed to persist pending update feedback: {e}"
                                ),
                                Err(_) => tracing::warn!(
                                    "Timed out persisting pending update feedback after {} s",
                                    CHANGELOG_TOAST_TIMEOUT.as_secs()
                                ),
                            }
                        }

                        let version = update.version().to_owned();
                        let portable_worker = update.is_portable();
                        // Windows installers exit inside the plugin; the portable
                        // worker instead waits for this process and closes itself.
                        #[cfg(target_os = "windows")]
                        {
                            exit_barrier::rearm(exit_barrier::now_millis());
                            persist_update_notice(Some(version.clone()), None);
                            exit_barrier::disarm();
                        }
                        let install_result = update.install(should_restart);

                        // The install is the designed wait; the remaining
                        // toast and database close are bounded again.
                        exit_barrier::rearm(exit_barrier::now_millis());

                        let outcome = exit_barrier::complete_pending_update(
                            version,
                            portable_worker,
                            should_restart,
                            install_result,
                            |outcome| persist_update_notice(outcome.toast_version(), outcome.failure_notice()),
                            |outcome| match &outcome.status {
                                exit_barrier::PendingUpdateStatus::PortableReady => {
                                    tracing::info!(
                                        "Portable update worker is ready (version {}); it will activate after process exit (restart: {})",
                                        outcome.version, outcome.restart_requested
                                    );
                                }
                                exit_barrier::PendingUpdateStatus::Installed => {
                                    tracing::info!(
                                        "Pending update installed successfully (version {}); exiting (restart requested: {})",
                                        outcome.version, outcome.restart_requested
                                    );
                                }
                                exit_barrier::PendingUpdateStatus::Failed(error) => {
                                    tracing::error!(
                                        "Pending update install failed (version {}): {error}",
                                        outcome.version
                                    );
                                }
                            },
                        );
                        restart_after_update = outcome.restart_after_exit();
                    }
                }
                // Steps 6–7 of the exit barrier.
                if matches!(&event, tauri::RunEvent::Exit) {
                    tracing::debug!("Finishing launcher database session on process exit");
                    let database_already_closed = exit_barrier::pool_closed();
                    exit_barrier::finish_exit(
                        || {
                            if !database_already_closed {
                                finish_database_session();
                            }
                        },
                        restart_after_update,
                        app,
                    );
                }
                #[cfg(target_os = "macos")]
                if let tauri::RunEvent::Opened { urls } = event {
                    tracing::info!("Handling webview open");

                    let file = urls
                        .into_iter()
                        .find_map(|url| url.to_file_path().ok());

                    if let Some(file) = file {
                        let payload =
                            macos::deep_link::get_or_init_payload(app);

                        let mtx_copy = payload.payload;
                        let request = file.to_string_lossy().to_string();
                        tauri::async_runtime::spawn(async move {
                            let mut payload = mtx_copy.lock().await;
                            if payload.is_none() {
                                *payload = Some(request.clone());
                            }

                            let _ = api::utils::handle_command(request).await;
                        });
                    }
                }
            });
        }
        Err(e) => {
            tracing::error!("Error while running tauri application: {:?}", e);

            #[cfg(target_os = "windows")]
            {
                // tauri doesn't expose runtime errors, so matching a string representation seems like the only solution
                if format!("{e:?}").contains(
                    "Runtime(CreateWebview(WebView2Error(WindowsError",
                ) {
                    DialogBuilder::message()
                        .set_level(MessageLevel::Error)
                        .set_title("Initialization error")
                        .set_text("Your Microsoft Edge WebView2 installation is corrupt.\n\nMicrosoft Edge WebView2 is required to run Axolotl Launcher.\n\nRepair or reinstall the Microsoft Edge WebView2 Runtime, then start Axolotl again.")
                        .alert()
                        .show()
                        .unwrap();

                    panic!("webview2 initialization failed")
                }
            }

            DialogBuilder::message()
                .set_level(MessageLevel::Error)
                .set_title("Initialization error")
                .set_text(format!(
                    "Cannot initialize application due to an error:\n{e:?}"
                ))
                .alert()
                .show()
                .unwrap();

            panic!("{1}: {:?}", e, "error while running tauri application")
        }
    }
}
