// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Logic for launching Minecraft
use crate::data::ModLoader;
use crate::event::emit::{emit_instance, emit_loading, init_loading};
use crate::event::{InstancePayloadType, LoadingBarType};
use crate::install::{
    InstallErrorContext, InstallJavaStep, InstallPhaseDetails, InstallPhaseId,
    InstallProgress, InstallProgressReporter,
};
use crate::instance::QuickPlayType;
pub use crate::launcher::direct_link::ExternalGameDirMode;
pub(crate) use crate::launcher::direct_link::{
    DirectLinkedLaunch, LinkedLauncherDialect, apply_hmcl_settings,
    conservative_launch_facts, extract_linked_natives, hmcl_java_candidates,
    hmcl_with_global_fallback, merged_to_version_info,
    normalize_merged_loader_libraries, pcl_available_memory_gb,
    pcl_ram_profile,
};
use crate::launcher::download::{LocalRuntimeSource, download_log_config};
use crate::launcher::instance_runtime::InstanceRuntimeAdapter;
use crate::launcher::quick_play_version::{
    QuickPlayServerVersion, QuickPlayVersion,
};
use crate::server_address::{ServerAddress, parse_server_address};
use crate::state::store::Collection as _;
use crate::state::user_state::joins::{JoinLog, JoinLogEntry, JoinLogKey};
use crate::state::{
    CacheBehaviour, Credentials, Instance, InstanceInstallStage,
    InstanceLaunchContext, InstanceLink, JavaVersion, MemorySettings,
    ProcessMetadata, WindowSize,
};
use crate::util::rpc::RpcServerBuilder;
use crate::util::{io, java_environment};
use crate::{State, get_resource_file, process};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use chrono::Utc;
use daedalus as d;
use daedalus::minecraft::{LoggingSide, RuleAction, VersionInfo};
use daedalus::modded::{LoaderVersion, Manifest};
use regex::Regex;
use serde::Deserialize;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

pub(crate) struct GameVersionMetadata {
    pub world_version: Option<u32>,
}

pub(crate) async fn read_game_version_metadata_from_jar(
    _path: &Path,
) -> crate::Result<Option<GameVersionMetadata>> {
    Ok(None)
}

#[cfg(target_os = "windows")]
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

mod args;
pub(crate) use args::get_processor_arguments;
mod direct_ensure;
mod direct_link;
pub(crate) mod external_version;
mod freetype;
mod freetype_manifest;
pub(crate) mod instance_runtime;
mod local_artifact;
mod natives;
mod version_json;

pub mod download;
pub mod jvm_args;
pub mod language;
pub mod local_version;
pub(crate) mod multimc;
pub mod optifine;
mod pcl_ce_arguments;
mod pcl_ce_command;
pub(crate) mod pcl_ce_json;
mod pcl_ce_libraries;
pub mod quick_play_version;

const UTF8_GAME_ARGUMENT_PREFIX: &str = "__THESEUS_UTF8__:";

fn encode_game_argument(argument: String) -> String {
    if argument.is_ascii() && !argument.starts_with(UTF8_GAME_ARGUMENT_PREFIX) {
        argument
    } else {
        format!(
            "{UTF8_GAME_ARGUMENT_PREFIX}{}",
            BASE64_STANDARD.encode(argument.as_bytes())
        )
    }
}

#[cfg(target_os = "windows")]
fn set_high_performance_gpu_preference(
    executable: impl AsRef<std::path::Path>,
) -> crate::Result<()> {
    const REGISTRY_PATH: &str =
        "Software\\Microsoft\\DirectX\\UserGpuPreferences";
    const REGISTRY_VALUE: &str = "GpuPreference=2;";

    let current_user = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = current_user.create_subkey(REGISTRY_PATH)?;
    let executable = executable.as_ref().to_string_lossy();

    if key
        .get_value::<String, _>(executable.as_ref())
        .ok()
        .as_deref()
        == Some(REGISTRY_VALUE)
    {
        return Ok(());
    }

    key.set_value(executable.as_ref(), &REGISTRY_VALUE)?;
    tracing::info!(%executable, "Set high-performance GPU preference");

    Ok(())
}

#[cfg(any(target_os = "linux", test))]
mod gpu_environment;

#[cfg(target_os = "linux")]
async fn high_performance_gpu_environment() -> Vec<(String, String)> {
    match tokio::time::timeout(
        std::time::Duration::from_secs(2),
        switcheroo_gpu_environment(),
    )
    .await
    {
        Ok(Ok(environment)) => environment,
        result => {
            tracing::debug!(
                ?result,
                "GPU topology unavailable; preserving the system GPU selection"
            );
            Vec::new()
        }
    }
}

#[cfg(target_os = "linux")]
async fn switcheroo_gpu_environment() -> crate::Result<Vec<(String, String)>> {
    use std::collections::HashMap;
    use zbus::zvariant::OwnedValue;
    use zbus::{Connection, Proxy};
    let x11_session = std::env::var("XDG_SESSION_TYPE")
        .is_ok_and(|value| value == "x11")
        || (std::env::var_os("DISPLAY").is_some()
            && std::env::var_os("WAYLAND_DISPLAY").is_none());
    if x11_session {
        let mut command = Command::new("glxinfo");
        java_environment::configure_child_environment(command.as_std_mut());
        let output = command.arg("-B").kill_on_drop(true).output().await;
        let renderer_is_nvidia = output
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| {
                gpu_environment::glx_renderer_is_nvidia(
                    &String::from_utf8_lossy(&output.stdout),
                )
            });
        if renderer_is_nvidia != Some(false) {
            tracing::debug!(
                ?renderer_is_nvidia,
                "Preserving the current X11 renderer without PRIME injection"
            );
            return Ok(Vec::new());
        }
    }

    let connection = Connection::system().await?;
    let proxy = Proxy::new(
        &connection,
        "net.hadess.SwitcherooControl",
        "/net/hadess/SwitcherooControl",
        "net.hadess.SwitcherooControl",
    )
    .await?;
    let gpus: Vec<HashMap<String, OwnedValue>> =
        proxy.get_property("GPUs").await?;
    let gpus = gpus
        .into_iter()
        .map(|mut gpu| gpu_environment::GpuEnvironment {
            is_default: gpu
                .get("Default")
                .and_then(|value| bool::try_from(value).ok()),
            name: gpu
                .remove("Name")
                .and_then(|value| String::try_from(value).ok())
                .unwrap_or_default(),
            environment: gpu
                .remove("Environment")
                .and_then(|value| Vec::<String>::try_from(value).ok())
                .unwrap_or_default(),
        })
        .collect();
    Ok(gpu_environment::select_offload_environment(gpus))
}

/// Mojang/HMCL ordered rule semantics: an empty list allows, a non-empty list
/// starts disallowed, and each matching rule replaces the previous decision.
#[tracing::instrument(skip_all, level = "info")]
pub fn parse_rules(
    rules: &[d::minecraft::Rule],
    java_version: &str,
    quick_play_type: &QuickPlayType,
    minecraft_updated: bool,
) -> bool {
    if rules.is_empty() {
        return true;
    }

    rules.iter().fold(false, |allowed, rule| {
        parse_rule(rule, java_version, quick_play_type, minecraft_updated)
            .unwrap_or(allowed)
    })
}

/// Returns this rule's action only when every declared OS and feature
/// restriction matches. OS and features on the same rule are conjunctive.
#[tracing::instrument(skip_all, level = "info")]
pub fn parse_rule(
    rule: &d::minecraft::Rule,
    java_version: &str,
    quick_play_type: &QuickPlayType,
    minecraft_updated: bool,
) -> Option<bool> {
    let os_matches = rule.os.as_ref().is_none_or(|os| {
        crate::util::platform::os_rule(os, java_version, minecraft_updated)
    });
    let features_match = rule.features.as_ref().is_none_or(|features| {
        let facts = [
            (features.is_demo_user, false),
            (features.has_custom_resolution, true),
            (features.has_quick_plays_support, true),
            (
                features.is_quick_play_singleplayer,
                matches!(quick_play_type, QuickPlayType::Singleplayer(_)),
            ),
            (
                features.is_quick_play_multiplayer,
                matches!(quick_play_type, QuickPlayType::Server(..)),
            ),
            (features.is_quick_play_realms, false),
        ];
        facts.into_iter().all(|(expected, actual)| {
            expected.is_none_or(|expected| expected == actual)
        })
    });

    (os_matches && features_match)
        .then_some(matches!(rule.action, RuleAction::Allow))
}

macro_rules! processor_rules {
    ($dest:expr; $($name:literal : client => $client:expr, server => $server:expr;)+) => {
        $(std::collections::HashMap::insert(
            $dest,
            String::from($name),
            daedalus::modded::SidedDataEntry {
                client: String::from($client),
                server: String::from($server),
            },
        );)+
    }
}

fn processor_output_sha1(value: &str) -> Option<&str> {
    let value = value.trim().trim_matches(['\'', '"']);
    let value = value
        .strip_prefix("sha1:")
        .or_else(|| value.strip_prefix("SHA1:"))
        .unwrap_or(value);
    (value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then_some(value)
}

async fn processor_outputs_are_current(
    processor: &d::modded::Processor,
    libraries_dir: &Path,
    data: &std::collections::HashMap<String, d::modded::SidedDataEntry>,
    allowed_roots: &[&Path],
) -> bool {
    let inferred_outputs: std::collections::HashMap<String, String>;
    let outputs = if let Some(outputs) = processor
        .outputs
        .as_ref()
        .filter(|outputs| !outputs.is_empty())
    {
        outputs
    } else {
        let is_binary_patcher =
            processor.jar.split(':').nth(1).is_some_and(|artifact| {
                artifact.eq_ignore_ascii_case("binarypatcher")
            });
        if !is_binary_patcher {
            return false;
        }
        let mut inferred = std::collections::HashMap::new();
        for (index, argument) in processor.args.iter().enumerate() {
            if argument != "--output" {
                continue;
            }
            let Some(path_template) = processor.args.get(index + 1) else {
                return false;
            };
            let Some(key) = path_template
                .strip_prefix('{')
                .and_then(|key| key.strip_suffix('}'))
            else {
                return false;
            };
            let hash_key = format!("{key}_SHA");
            if !data.contains_key(&hash_key) {
                return false;
            }
            inferred.insert(path_template.clone(), format!("{{{hash_key}}}"));
        }
        if inferred.is_empty() {
            return false;
        }
        inferred_outputs = inferred;
        &inferred_outputs
    };
    let mut canonical_roots = Vec::with_capacity(allowed_roots.len());
    for root in allowed_roots {
        if let Ok(root) = tokio::fs::canonicalize(root).await {
            canonical_roots.push(root);
        }
    }
    if canonical_roots.is_empty() {
        return false;
    }

    for (path_template, hash_template) in outputs {
        let resolved = match args::get_processor_arguments(
            libraries_dir,
            &[path_template, hash_template],
            data,
        ) {
            Ok(resolved) => resolved,
            Err(error) => {
                tracing::debug!(
                    processor = %processor.jar,
                    %error,
                    "Could not resolve processor output"
                );
                return false;
            }
        };
        let [resolved_path, resolved_hash] = resolved.as_slice() else {
            return false;
        };
        let Some(expected_sha1) = processor_output_sha1(resolved_hash) else {
            return false;
        };
        let path = PathBuf::from(resolved_path);
        if !path.is_absolute() {
            return false;
        }
        let Ok(path) = tokio::fs::canonicalize(path).await else {
            return false;
        };
        if !canonical_roots.iter().any(|root| path.starts_with(root)) {
            return false;
        }
        let Ok((_, actual_sha1)) =
            crate::util::fetch::sha1_file_async(&path).await
        else {
            return false;
        };
        if !actual_sha1.eq_ignore_ascii_case(expected_sha1) {
            return false;
        }
    }

    true
}

fn is_download_mojmaps_processor(processor: &d::modded::Processor) -> bool {
    processor
        .args
        .windows(2)
        .any(|args| args[0] == "--task" && args[1] == "DOWNLOAD_MOJMAPS")
}

async fn download_mojmaps_for_processor(
    state: &State,
    processor: &d::modded::Processor,
    client_mappings: Option<&(String, String, u32)>,
    libraries_dir: &Path,
    data: &std::collections::HashMap<String, d::modded::SidedDataEntry>,
) -> crate::Result<bool> {
    if !is_download_mojmaps_processor(processor) {
        return Ok(false);
    }

    let Some((download_url, download_sha1, download_size)) = client_mappings
    else {
        return Ok(false);
    };
    let arguments =
        args::get_processor_arguments(libraries_dir, &processor.args, data)?;
    let output = arguments
        .windows(2)
        .find(|args| args[0] == "--output")
        .map(|args| PathBuf::from(&args[1]))
        .ok_or_else(|| {
            crate::ErrorKind::LauncherError(
                "Forge DOWNLOAD_MOJMAPS processor did not declare an output path"
                    .to_string(),
            )
        })?;
    if !output.is_absolute() || !output.starts_with(libraries_dir) {
        return Err(crate::ErrorKind::LauncherError(format!(
            "Forge DOWNLOAD_MOJMAPS output is outside the libraries directory: {}",
            output.display()
        ))
        .as_error());
    }

    if output.exists()
        && let Ok((size, sha1)) =
            crate::util::fetch::sha1_file_async(&output).await
        && size == u64::from(*download_size)
        && sha1.eq_ignore_ascii_case(download_sha1)
    {
        return Ok(true);
    }

    let bytes = crate::util::fetch::fetch_official(
        download_url,
        Some(download_sha1),
        None,
        None,
        &state.download_semaphore,
    )
    .await?;
    if bytes.len() as u64 != u64::from(*download_size) {
        return Err(crate::ErrorKind::LauncherError(format!(
            "Minecraft client mappings size mismatch: expected {}, got {}",
            download_size,
            bytes.len()
        ))
        .as_error());
    }
    if let Some(parent) = output.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    io::write(&output, bytes).await?;
    tracing::info!(
        processor = %processor.jar,
        output = %output.display(),
        "Downloaded Mojang mappings through the launcher HTTP client"
    );
    Ok(true)
}

pub async fn get_java_version_from_launch_context(
    context: &InstanceLaunchContext,
    version_info: &VersionInfo,
) -> crate::Result<Option<JavaVersion>> {
    if let Some(java) = context.launch_overrides.java_path.as_ref() {
        let java =
            crate::api::jre::check_jre(std::path::PathBuf::from(java)).await?;
        crate::api::jre::ensure_java_storage_approved(&java).await?;
        validate_loader_java_version(version_info, &java)?;
        return Ok(Some(java));
    }

    let key = required_java_major(version_info);

    let java_version = crate::api::jre::find_java_for_version(key).await?;

    if let Some(java_version) = &java_version {
        validate_loader_java_version(version_info, java_version)?;
    }

    Ok(java_version)
}

fn required_java_major(version_info: &VersionInfo) -> u32 {
    if version_uses_liteloader(version_info) {
        8
    } else {
        version_info
            .java_version
            .as_ref()
            .map_or(8, |java| java.major_version)
    }
}

fn version_uses_liteloader(version_info: &VersionInfo) -> bool {
    version_info
        .libraries
        .iter()
        .any(|library| is_liteloader_library(&library.name))
}

fn has_client_processors(processors: Option<&[d::modded::Processor]>) -> bool {
    processors.is_some_and(|processors| {
        processors.iter().any(|processor| {
            processor
                .sides
                .as_ref()
                .is_none_or(|sides| sides.iter().any(|side| side == "client"))
        })
    })
}

/// Processor output is decoded as UTF-8. Java otherwise writes piped output
/// in the system code page (GBK on Chinese Windows). Java 18+ reads the
/// first pair of properties, older runtimes the `sun.` pair.
const PROCESSOR_OUTPUT_ENCODING_ARGS: [&str; 4] = [
    "-Dstdout.encoding=UTF-8",
    "-Dstderr.encoding=UTF-8",
    "-Dsun.stdout.encoding=UTF-8",
    "-Dsun.stderr.encoding=UTF-8",
];

/// Lines kept from each end of a failed processor's output stream.
const PROCESSOR_OUTPUT_EDGE_LINES: usize = 20;

/// Characters kept from each line of a failed processor's output.
const PROCESSOR_OUTPUT_LINE_CHARS: usize = 500;

/// Bytes kept from each end of a failed processor's stream in the log.
const PROCESSOR_OUTPUT_LOG_EDGE_BYTES: usize = 32 * 1024;

/// javaw.exe shows JVM startup errors in a modal dialog instead of writing
/// them to stderr, so processors run on the runtime's console executable.
/// A runtime without one, or a bare command that may not have a console
/// sibling on `PATH`, keeps the selected executable.
fn processor_java_executable(java: &str) -> PathBuf {
    match java_environment::console_java_executable(java) {
        Ok(console) if console.is_file() => console,
        _ => PathBuf::from(java),
    }
}

/// One failed processor stream for the launcher log, without its middle
/// when it is too large to keep whole.
fn processor_output_for_log(bytes: &[u8]) -> String {
    if bytes.len() <= PROCESSOR_OUTPUT_LOG_EDGE_BYTES * 2 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let omitted = bytes.len() - PROCESSOR_OUTPUT_LOG_EDGE_BYTES * 2;
    format!(
        "{}\n... {omitted} bytes omitted\n{}",
        String::from_utf8_lossy(&bytes[..PROCESSOR_OUTPUT_LOG_EDGE_BYTES]),
        String::from_utf8_lossy(
            &bytes[bytes.len() - PROCESSOR_OUTPUT_LOG_EDGE_BYTES..]
        ),
    )
}

/// Processors print their own errors to stderr, but a JVM that dies while
/// starting (a fatal error report, or no memory for the heap) prints to
/// stdout. The message keeps the exit status and both streams.
fn processor_failure_message(
    processor: &d::modded::Processor,
    status: impl std::fmt::Display,
    stdout: &[u8],
    stderr: &[u8],
) -> String {
    let task = processor
        .args
        .windows(2)
        .find(|args| args[0] == "--task")
        .map(|args| format!(" {}", args[1]))
        .unwrap_or_default();
    let mut message = format!(
        "Processor error: {}{task} exited with {status}",
        processor.jar
    );
    let mut printed = false;
    for (stream, bytes) in [("stderr", stderr), ("stdout", stdout)] {
        let text = String::from_utf8_lossy(bytes);
        let lines = text.trim().lines().collect::<Vec<_>>();
        if lines.is_empty() {
            continue;
        }
        printed = true;
        let _ = write!(message, "\n{stream}:");
        let omitted =
            lines.len().saturating_sub(PROCESSOR_OUTPUT_EDGE_LINES * 2);
        for (index, line) in lines.iter().enumerate() {
            if omitted > 0
                && (PROCESSOR_OUTPUT_EDGE_LINES
                    ..PROCESSOR_OUTPUT_EDGE_LINES + omitted)
                    .contains(&index)
            {
                if index == PROCESSOR_OUTPUT_EDGE_LINES {
                    let _ = write!(message, "\n... {omitted} lines omitted");
                }
                continue;
            }
            let line = line.trim_end();
            match line.char_indices().nth(PROCESSOR_OUTPUT_LINE_CHARS) {
                Some((end, _)) => {
                    let _ = write!(message, "\n{}...", &line[..end]);
                }
                None => {
                    let _ = write!(message, "\n{line}");
                }
            }
        }
    }
    if !printed {
        message.push_str(" without printing any output");
    }
    message
}

fn is_liteloader_library(name: &str) -> bool {
    let mut coordinates = name.split(':');
    coordinates.next() == Some("com.mumfrey")
        && coordinates.next() == Some("liteloader")
        && coordinates.next().is_some()
}

fn validate_loader_java_version(
    version_info: &VersionInfo,
    java_version: &JavaVersion,
) -> crate::Result<()> {
    if version_uses_liteloader(version_info) && java_version.parsed_version != 8
    {
        return Err(crate::ErrorKind::LauncherError(format!(
            "LiteLoader requires Java 8, but Java {} is selected",
            java_version.parsed_version
        ))
        .into());
    }

    Ok(())
}

pub async fn get_loader_version_from_profile(
    game_version: &str,
    loader: ModLoader,
    loader_version: Option<&str>,
) -> crate::Result<Option<LoaderVersion>> {
    get_loader_version_from_profile_with_cache(
        game_version,
        loader,
        loader_version,
        None,
    )
    .await
}

pub async fn get_loader_version_from_profile_with_cache(
    game_version: &str,
    loader: ModLoader,
    loader_version: Option<&str>,
    cache_behaviour: Option<CacheBehaviour>,
) -> crate::Result<Option<LoaderVersion>> {
    if loader == ModLoader::Vanilla {
        return Ok(None);
    }

    if loader == ModLoader::OptiFine {
        return optifine::resolve_loader_version(game_version, loader_version)
            .await;
    }

    let result = resolve_loader_version_with_refresh(
        game_version,
        loader_version,
        cache_behaviour,
        |behaviour| {
            crate::api::metadata::get_loader_versions_for_game_with_cache(
                loader.as_meta_str(),
                game_version,
                behaviour,
            )
        },
    )
    .await;
    if loader == ModLoader::Forge
        && cache_behaviour != Some(CacheBehaviour::CacheOnly)
        && let Some(requested) = explicit_loader_version(loader_version)
        && !matches!(&result, Ok(Some(_)))
    {
        return resolve_exact_loader_fallback(result, || {
            crate::api::loader_metadata::find_forge_version_in_fallback(
                game_version,
                requested,
            )
        })
        .await;
    }
    result
}

async fn resolve_exact_loader_fallback<F, Fut>(
    primary: crate::Result<Option<LoaderVersion>>,
    fallback: F,
) -> crate::Result<Option<LoaderVersion>>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = crate::Result<Option<LoaderVersion>>>,
{
    if matches!(&primary, Ok(Some(_))) {
        return primary;
    }
    match fallback().await {
        Ok(Some(version)) => Ok(Some(version)),
        Ok(None) => primary,
        Err(error) => {
            tracing::warn!(%error, "Independent loader catalog lookup failed");
            match primary {
                Err(primary_error) => Err(primary_error),
                Ok(_) => Err(error),
            }
        }
    }
}

async fn resolve_loader_version_with_refresh<F, Fut>(
    game_version: &str,
    requested: Option<&str>,
    cache_behaviour: Option<CacheBehaviour>,
    mut fetch: F,
) -> crate::Result<Option<LoaderVersion>>
where
    F: FnMut(Option<CacheBehaviour>) -> Fut,
    Fut: std::future::Future<Output = crate::Result<Manifest>>,
{
    let select = |manifest: &Manifest| {
        loader_versions_for_game_version(manifest, game_version)
            .and_then(|loaders| select_loader_version(loaders, requested))
            .cloned()
    };
    let manifest = fetch(cache_behaviour).await?;
    if let Some(version) = select(&manifest) {
        return Ok(Some(version));
    }
    if matches!(
        cache_behaviour,
        Some(CacheBehaviour::CacheOnly | CacheBehaviour::Bypass)
    ) {
        return Ok(None);
    }

    tracing::info!(
        game_version,
        requested,
        "Loader version missing from catalog; forcing metadata refresh"
    );
    let refreshed = fetch(Some(CacheBehaviour::Bypass)).await?;
    Ok(select(&refreshed))
}

fn select_loader_version<'a>(
    loaders: &'a [LoaderVersion],
    requested: Option<&str>,
) -> Option<&'a LoaderVersion> {
    let requested = requested.unwrap_or("latest");
    loaders
        .iter()
        .find(|version| match requested {
            "latest" => true,
            "stable" => version.stable,
            id => version.id == id,
        })
        .or_else(|| (requested == "stable").then(|| loaders.first()).flatten())
}

fn explicit_loader_version(requested: Option<&str>) -> Option<&str> {
    requested.filter(|version| {
        !version.is_empty() && !matches!(*version, "latest" | "stable")
    })
}

fn missing_loader_version_fallback(
    loader: ModLoader,
    game_version: &str,
    requested: Option<&str>,
) -> Result<&'static str, String> {
    if let Some(requested) = explicit_loader_version(requested) {
        Err(format!(
            "Loader version {requested} is not available for {} {game_version}",
            loader.as_str()
        ))
    } else {
        Ok("stable")
    }
}

fn installed_offline_loader_version(
    loader: ModLoader,
    requested: Option<&str>,
) -> Option<LoaderVersion> {
    if !matches!(
        loader,
        ModLoader::Fabric
            | ModLoader::Forge
            | ModLoader::NeoForge
            | ModLoader::Quilt
            | ModLoader::Cleanroom
            | ModLoader::LiteLoader
            | ModLoader::LegacyFabric
            | ModLoader::Babric
    ) {
        return None;
    }
    let id = explicit_loader_version(requested)?;
    Some(LoaderVersion {
        id: id.to_string(),
        url: String::new(),
        stable: false,
        profile_source: Default::default(),
        fallback_url: None,
    })
}

async fn load_managed_launch_profile(
    state: &State,
    version: &d::minecraft::Version,
    loader: ModLoader,
    requested: Option<&str>,
    offline: bool,
) -> crate::Result<(Option<LoaderVersion>, d::minecraft::VersionInfo)> {
    let local_loader = if loader == ModLoader::OptiFine
        && explicit_loader_version(requested).is_some()
    {
        optifine::resolve_loader_version(&version.id, requested).await?
    } else {
        installed_offline_loader_version(loader, requested)
    };
    if offline {
        let loader_version =
            if loader == ModLoader::Vanilla || local_loader.is_some() {
                local_loader
            } else {
                get_loader_version_from_profile_with_cache(
                    &version.id,
                    loader,
                    requested,
                    Some(CacheBehaviour::CacheOnly),
                )
                .await?
            };
        ensure_launch_loader_selected(
            loader,
            &version.id,
            requested,
            loader_version.as_ref(),
        )?;
        let info = download::load_local_version_info(
            state,
            version,
            loader,
            loader_version.as_ref(),
        )
        .await?;
        return Ok((loader_version, info));
    }

    let local = if loader == ModLoader::Vanilla || local_loader.is_some() {
        download::try_load_launch_version_info(
            state,
            version,
            loader,
            local_loader.as_ref(),
        )
        .await
    } else {
        None
    };
    prefer_local_launch_profile(
        local.map(|info| (local_loader, info)),
        || async {
            let loader_version =
                get_loader_version_from_profile(&version.id, loader, requested)
                    .await?;
            ensure_launch_loader_selected(
                loader,
                &version.id,
                requested,
                loader_version.as_ref(),
            )?;
            // The local profile was absent, invalid or obsolete; do not read it again
            // through the download cache when recovering it.
            let info = download::download_version_info(
                state,
                version,
                loader,
                loader_version.as_ref(),
                Some(true),
                None,
                None,
            )
            .await?;
            Ok((loader_version, info))
        },
    )
    .await
}

async fn prefer_local_launch_profile<T, F, Fut>(
    local: Option<T>,
    fetch: F,
) -> crate::Result<T>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = crate::Result<T>>,
{
    match local {
        Some(profile) => Ok(profile),
        None => fetch().await,
    }
}

fn ensure_launch_loader_selected(
    loader: ModLoader,
    game_version: &str,
    requested: Option<&str>,
    selected: Option<&LoaderVersion>,
) -> crate::Result<()> {
    if loader != ModLoader::Vanilla && selected.is_none() {
        missing_loader_version_fallback(loader, game_version, requested)
            .map_err(crate::ErrorKind::LauncherError)?;
        return Err(crate::ErrorKind::LauncherError(format!(
            "No loader version selected for {}",
            loader.as_str()
        ))
        .into());
    }
    Ok(())
}

fn loader_versions_for_game_version<'a>(
    manifest: &'a Manifest,
    game_version: &str,
) -> Option<&'a [LoaderVersion]> {
    let version = manifest
        .game_versions
        .iter()
        .find(|version| version.id == game_version)
        .or_else(|| {
            manifest.game_versions.iter().find(|version| {
                version.id.replace(
                    daedalus::modded::DUMMY_REPLACE_STRING,
                    game_version,
                ) == game_version
            })
        })?;

    if let Some(version_group) = &version.version_group {
        manifest
            .version_groups
            .iter()
            .find(|group| group.id == *version_group)
            .map(|group| group.loaders.as_slice())
    } else {
        Some(version.loaders.as_slice())
    }
}

/// Resolves the Minecraft version manifest and finds the index for the given
/// game version. If the version isn't found in the cache, forces a manifest
/// refresh to pick up newly-released versions.
pub async fn resolve_minecraft_manifest(
    game_version: &str,
    state: &State,
) -> crate::Result<(d::minecraft::VersionManifest, usize)> {
    resolve_minecraft_manifest_with_cache(game_version, state, None).await
}

pub async fn resolve_minecraft_manifest_with_cache(
    game_version: &str,
    state: &State,
    cache_behaviour: Option<CacheBehaviour>,
) -> crate::Result<(d::minecraft::VersionManifest, usize)> {
    let minecraft = crate::api::metadata::get_minecraft_versions_with_cache(
        cache_behaviour,
    )
    .await?;

    if let Some(idx) = minecraft
        .versions
        .iter()
        .position(|it| it.id == game_version)
    {
        return Ok((minecraft, idx));
    }

    // Version not found in the first manifest lookup. Online launches force a
    // refresh for newly released versions; offline launches repeat a cache-only
    // lookup so they never reach the network.
    let refreshed = crate::state::CachedEntry::get_minecraft_manifest(
        if cache_behaviour == Some(CacheBehaviour::CacheOnly) {
            Some(CacheBehaviour::CacheOnly)
        } else {
            Some(CacheBehaviour::MustRevalidate)
        },
        state.cache_pool(),
        &state.api_semaphore,
    )
    .await?
    .ok_or_else(|| {
        crate::ErrorKind::NoValueFor("minecraft versions".to_string())
    })?;

    let idx = refreshed
        .versions
        .iter()
        .position(|it| it.id == game_version)
        .ok_or(crate::ErrorKind::LauncherError(format!(
            "Invalid game version: {game_version}"
        )))?;

    Ok((refreshed, idx))
}

async fn get_instance_full_path(
    instance_path: &str,
    game_dir_override: Option<&str>,
) -> crate::Result<PathBuf> {
    let state = State::get().await?;
    let full_path = io::canonicalize(
        state
            .directories
            .resolve_game_dir(instance_path, game_dir_override),
    )?;
    Ok(full_path)
}

async fn promote_external_instance_link(
    instance: &Instance,
    state: &State,
) -> crate::Result<()> {
    // A symlink import can also carry a version-isolated game-dir override,
    // but it still owns a managed profile entry. Promoting it would make the
    // direct-link reconciler treat the external root as authoritative and
    // eventually delete the imported instance when that root is not listed in
    // Settings.
    if !external_link_promotion_allowed(
        instance.is_direct_linked(),
        instance.symlink_target.as_deref(),
    ) {
        return Ok(());
    }
    let Some(direct) = DirectLinkedLaunch::from_game_dir_override(instance)?
    else {
        return Ok(());
    };
    let game_dir_mode = direct.game_dir_mode.ok_or_else(|| {
        crate::ErrorKind::LauncherError(
            "External instance link has no game-directory mode".to_string(),
        )
    })?;
    let root = direct.dot_minecraft.to_string_lossy().to_string();
    let launcher = if direct.dialect == LinkedLauncherDialect::PclCe {
        "pcl2_ce"
    } else {
        "generic"
    };
    let launcher_root = direct.launcher_root.as_deref().map_or_else(
        || root.clone(),
        |path| path.to_string_lossy().into_owned(),
    );
    let version_json = direct
        .version_json
        .as_deref()
        .map(io::canonicalize)
        .transpose()?
        .map(|path| path.to_string_lossy().to_string());
    let (mut tx, tx_diagnostics) =
        crate::state::store::lock_diagnostics::begin(
            &state.pool,
            "BEGIN IMMEDIATE",
        )
        .await?;
    crate::state::instances::adapters::sqlite::instance_rows::set_direct_link_fields(
        &instance.id,
        &crate::state::instances::adapters::sqlite::instance_rows::DirectLinkFields {
            launcher: Some(launcher.into()),
            launcher_root: Some(launcher_root),
            dot_minecraft: Some(root.clone()),
            version_id: Some(direct.version_id.clone()),
            version_json_path: version_json,
            game_dir_mode: Some(game_dir_mode.key().to_string()),
        },
        &mut tx,
    )
    .await?;
    tx_diagnostics.observe("commit_wait", tx.commit()).await?;
    tx_diagnostics.complete("committed");
    emit_instance(&instance.id, InstancePayloadType::Edited).await?;
    Ok(())
}

fn external_link_promotion_allowed(
    is_direct_linked: bool,
    symlink_target: Option<&str>,
) -> bool {
    !is_direct_linked && symlink_target.is_none()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstanceCompletionPolicy {
    FinalizeHere,
    DeferToInstallJob,
}

/// Serializes the small SQLite mutations performed by Minecraft core setup
/// with modpack content registration. Network transfers and loader
/// processors stay outside this guard. Cancellation can stop the semaphore
/// wait, but an operation that has started is driven to a definitive result
/// so callers never have to guess whether its transaction committed.
async fn run_install_database_write<T>(
    semaphore: &tokio::sync::Semaphore,
    cancellation: &CancellationToken,
    operation: impl std::future::Future<Output = crate::Result<T>>,
) -> crate::Result<T> {
    let _permit = tokio::select! {
        biased;
        _ = cancellation.cancelled() => {
            return Err(crate::ErrorKind::OtherError(
                "Minecraft install database write canceled".to_string(),
            ).into());
        }
        permit = semaphore.acquire() => permit.map_err(|_| {
            crate::ErrorKind::OtherError(
                "install database semaphore closed".to_string(),
            )
        })?,
    };
    let result = operation.await;
    if result.is_ok() && cancellation.is_cancelled() {
        return Err(crate::ErrorKind::OtherError(
            "Minecraft install database write canceled".to_string(),
        )
        .into());
    }
    result
}

#[cfg(test)]
#[path = "install_database_write_tests.rs"]
mod install_database_write_tests;

pub(crate) async fn run_instance_install_command(
    instance_id: String,
    cancellation: CancellationToken,
    mut command: Command,
) -> crate::Result<Output> {
    let state = State::get().await?;
    let instance_lock =
        state.lock_instance_content_exclusive(&instance_id).await;
    let task = tokio::spawn(async move {
        let _instance_lock = instance_lock;
        if cancellation.is_cancelled() {
            return Err(crate::ErrorKind::OtherError(
                "Install was canceled".to_string(),
            )
            .into());
        }
        command
            .kill_on_drop(true)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn()?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let stdout_task = tokio::spawn(async move {
            let mut output = Vec::new();
            if let Some(mut stdout) = stdout {
                stdout.read_to_end(&mut output).await?;
            }
            Ok::<_, std::io::Error>(output)
        });
        let stderr_task = tokio::spawn(async move {
            let mut output = Vec::new();
            if let Some(mut stderr) = stderr {
                stderr.read_to_end(&mut output).await?;
            }
            Ok::<_, std::io::Error>(output)
        });

        let (status, canceled) = tokio::select! {
            biased;
            _ = cancellation.cancelled() => {
                let _ = child.start_kill();
                (child.wait().await?, true)
            }
            status = child.wait() => (status?, false),
        };
        let stdout = stdout_task.await.map_err(std::io::Error::other)??;
        let stderr = stderr_task.await.map_err(std::io::Error::other)??;
        if canceled {
            return Err(crate::ErrorKind::OtherError(
                "Install was canceled".to_string(),
            )
            .into());
        }
        Ok(Output {
            status,
            stdout,
            stderr,
        })
    });

    task.await?
}

pub async fn install_minecraft_with_reporter(
    context: &InstanceLaunchContext,
    repairing: bool,
    reporter: Option<InstallProgressReporter>,
    completion_policy: InstanceCompletionPolicy,
) -> crate::Result<()> {
    install_minecraft_with_local_source(
        context,
        repairing,
        reporter,
        None,
        Some(completion_policy),
    )
    .await
    .map(|_| ())
}

pub(crate) struct PreparedMinecraftRuntime {
    pub(crate) fallback_loader_version: Option<String>,
    pub(crate) protocol_version: Option<u32>,
}

/// Installs the shared runtime before an existing managed instance publishes
/// its new game and loader target.
pub(crate) async fn prepare_minecraft_runtime(
    context: &InstanceLaunchContext,
    reporter: Option<InstallProgressReporter>,
) -> crate::Result<PreparedMinecraftRuntime> {
    install_minecraft_with_local_source(context, false, reporter, None, None)
        .await
}

async fn install_minecraft_with_local_source(
    context: &InstanceLaunchContext,
    repairing: bool,
    reporter: Option<InstallProgressReporter>,
    local_source: Option<&LocalRuntimeSource>,
    completion_policy: Option<InstanceCompletionPolicy>,
) -> crate::Result<PreparedMinecraftRuntime> {
    let _metadata_usage = crate::storage::usage::lease().await?;
    let instance = &context.instance;
    let content_set = &context.applied_content_set;
    let phase_details = InstallPhaseDetails::Minecraft {
        game_version: content_set.game_version.clone(),
        loader: content_set.loader,
    };
    let loading_bar = if reporter.is_none() {
        Some(
            init_loading(
                LoadingBarType::MinecraftDownload {
                    // If we are downloading minecraft for a profile, provide its name and uuid
                    instance_name: instance.name.clone(),
                    instance_id: instance.id.clone(),
                },
                100.0,
                "Downloading Minecraft",
            )
            .await?,
        )
    } else {
        None
    };

    let state = State::get().await?;
    let database_cancellation = reporter
        .as_ref()
        .map(InstallProgressReporter::cancellation_token)
        .unwrap_or_default();

    if completion_policy.is_some() {
        run_install_database_write(
            &state.install_db_semaphore,
            &database_cancellation,
            crate::state::instances::commands::set_instance_install_stage(
                &instance.id,
                InstanceInstallStage::MinecraftInstalling,
                &state.pool,
            ),
        )
        .await?;
        emit_instance(&instance.id, InstancePayloadType::Edited).await?;
    }

    let instance_runtime =
        InstanceRuntimeAdapter::for_instance(instance, &state.directories)?;
    if completion_policy.is_none() && instance_runtime.direct_link().is_some() {
        return Err(crate::ErrorKind::InputError(
            "Cannot replace the runtime target of a directly linked instance"
                .to_string(),
        )
        .into());
    }
    let instance_path = io::canonicalize(instance_runtime.game_dir())?;
    if let Some(reporter) = &reporter {
        reporter
            .update(
                InstallPhaseId::ResolvingMinecraft,
                None,
                phase_details.clone(),
            )
            .await?;
    }
    let (minecraft, version_index) =
        resolve_minecraft_manifest(&content_set.game_version, &state).await?;
    let version = &minecraft.versions[version_index];
    let minecraft_updated = version_index
        <= minecraft
            .versions
            .iter()
            .position(|x| x.id == "22w16a")
            .unwrap_or(0);

    if content_set.loader != ModLoader::Vanilla
        && let Some(reporter) = &reporter
    {
        reporter
            .update(
                InstallPhaseId::ResolvingLoader,
                None,
                phase_details.clone(),
            )
            .await?;
    }

    let mmc_profile = multimc::MultiMcProfile::load(
        &instance_path,
        &content_set.game_version,
        content_set.loader,
        content_set.loader_version.as_deref(),
    )
    .await?;
    let metadata_loader =
        mmc_profile.as_ref().map_or(content_set.loader, |profile| {
            profile.metadata_loader(content_set.loader)
        });
    let mut loader_version = get_loader_version_from_profile(
        &content_set.game_version,
        metadata_loader,
        content_set.loader_version.as_deref(),
    )
    .await?;
    let mut fallback_loader_version = None;

    // If no loader version is selected, try to select the stable version!
    if metadata_loader != ModLoader::Vanilla && loader_version.is_none() {
        let fallback = missing_loader_version_fallback(
            content_set.loader,
            &content_set.game_version,
            content_set.loader_version.as_deref(),
        )
        .map_err(crate::ErrorKind::LauncherError)?;
        loader_version = get_loader_version_from_profile(
            &content_set.game_version,
            content_set.loader,
            Some(fallback),
        )
        .await?;

        fallback_loader_version =
            loader_version.as_ref().map(|version| version.id.clone());
        if completion_policy.is_some() {
            run_install_database_write(
                &state.install_db_semaphore,
                &database_cancellation,
                crate::state::instances::commands::set_applied_content_set_loader_version(
                    &instance.id,
                    fallback_loader_version.as_deref(),
                    &state.pool,
                ),
            )
            .await?;
        }
    }

    let version_jar =
        loader_version.as_ref().map_or(version.id.clone(), |it| {
            format!("{}-{}", version.id.clone(), it.id.clone())
        });

    // Download version info (5)
    let mut version_info = download::download_version_info(
        &state,
        version,
        metadata_loader,
        loader_version.as_ref(),
        Some(repairing),
        loading_bar.as_ref(),
        reporter.as_ref(),
    )
    .await?;

    if let Some(profile) = &mmc_profile {
        let vanilla = if profile.replaces_minecraft()
            && metadata_loader != ModLoader::Vanilla
        {
            Some(
                download::download_version_info(
                    &state,
                    version,
                    ModLoader::Vanilla,
                    None,
                    None,
                    None,
                    None,
                )
                .await?,
            )
        } else {
            None
        };
        profile
            .apply(
                &mut version_info,
                vanilla.as_ref(),
                &state.directories.libraries_dir(),
            )
            .await?;
    }
    let version_jar =
        mmc_profile.as_ref().map_or(version_jar.clone(), |profile| {
            profile.cache_key(&version_jar)
        });

    let key = required_java_major(&version_info);
    if let Some(reporter) = &reporter {
        reporter
            .update(
                InstallPhaseId::PreparingJava,
                Some(InstallProgress {
                    current: 0,
                    total: 4,
                    secondary: None,
                }),
                InstallPhaseDetails::Java {
                    major_version: key,
                    step: InstallJavaStep::Resolving,
                },
            )
            .await?;
    }
    let java_installation = if let Some(java_version) =
        get_java_version_from_launch_context(context, &version_info).await?
    {
        (std::path::PathBuf::from(java_version.path), false)
    } else if let Some(discovered) =
        crate::api::jre::find_java_for_install(key, &database_cancellation)
            .await?
    {
        tracing::info!(
            "Reusing discovered Java {} at {}",
            discovered.version,
            discovered.path
        );
        (std::path::PathBuf::from(discovered.path), true)
    } else {
        // Cancel the job itself so parallel modpack downloads stop as well.
        let reason = crate::api::jre::unavailable_java_reason(key).await?;
        let warning = crate::event::emit::emit_missing_java_warning(
            &instance.id,
            &instance.name,
            key,
            reason,
        )
        .await;
        if let Some(reporter) = &reporter {
            reporter.cancel_job();
        }
        warning?;
        return Err(crate::ErrorKind::LauncherError(format!(
            "Installation canceled: Java {key} is required. Install or configure Java {key} and try again."
        ))
        .into());
    };

    let (java_path, set_java) = java_installation;
    let java_version = {
        if let Some(reporter) = &reporter {
            reporter
                .update(
                    InstallPhaseId::PreparingJava,
                    Some(InstallProgress {
                        current: 4,
                        total: 4,
                        secondary: None,
                    }),
                    InstallPhaseDetails::Java {
                        major_version: key,
                        step: InstallJavaStep::Validating,
                    },
                )
                .await?;
        }
        let java_version = crate::api::jre::check_jre(java_path).await?;
        crate::util::jre::verify_java_executable(&java_version).await?;
        validate_loader_java_version(&version_info, &java_version)?;

        if set_java {
            let documents = crate::state::documents::Documents::new(&state);
            run_install_database_write(
                &state.install_db_semaphore,
                &database_cancellation,
                java_version.upsert(&documents),
            )
            .await?;
        }

        java_version
    };

    // Download minecraft (5-90)
    if let Some(reporter) = &reporter {
        reporter
            .update(
                InstallPhaseId::DownloadingMinecraft,
                None,
                phase_details.clone(),
            )
            .await?;
    }
    let minecraft_progress = download::download_minecraft(
        &state,
        local_source,
        &content_set.game_version,
        &version_info,
        loading_bar.as_ref(),
        &java_version.architecture,
        repairing,
        minecraft_updated,
        reporter.clone(),
        phase_details.clone(),
    )
    .await?;

    let mut client_path = state
        .directories
        .version_dir(&version_jar)
        .join(format!("{version_jar}.jar"));

    if let Some(profile) = &mmc_profile {
        client_path = profile
            .prepare_runtime(
                &state,
                &client_path,
                &java_version.architecture,
                minecraft_updated,
                false,
            )
            .await?
            .assemble(&client_path, &instance_path)
            .await?;
    }

    // Loader processors are separate JVMs. Pass the launcher's configured
    // custom proxy explicitly because child Java processes do not inherit
    // reqwest's proxy configuration.
    let java_proxy_args = state.proxy_config().await?.java_args();

    if content_set.loader == ModLoader::OptiFine
        && let Some(loader_version) = &loader_version
    {
        if let Some(reporter) = &reporter {
            reporter
                .update(
                    InstallPhaseId::RunningLoaderProcessors,
                    None,
                    phase_details.clone(),
                )
                .await?;
        }
        optifine::install_optifine_libraries(
            &state,
            std::path::Path::new(&java_version.path),
            &content_set.game_version,
            &loader_version.id,
            &client_path,
            repairing,
            &database_cancellation,
        )
        .await?;
    }

    if has_client_processors(version_info.processors.as_deref())
        && version_info.data.is_none()
    {
        version_info.data = Some(Default::default());
    }
    if let Some(processors) = &version_info.processors {
        let libraries_dir = state.directories.libraries_dir();
        let processor_java = processor_java_executable(&java_version.path);
        let client_mappings = version_info
            .downloads
            .get(&d::minecraft::DownloadType::ClientMappings)
            .map(|download| {
                (download.url.clone(), download.sha1.clone(), download.size)
            });

        if let Some(ref mut data) = version_info.data {
            processor_rules! {
                data;
                "SIDE":
                    client => "client",
                    server => "";
                "MINECRAFT_JAR" :
                    client => client_path.to_string_lossy(),
                    server => "";
                "MINECRAFT_VERSION":
                    client => content_set.game_version.clone(),
                    server => "";
                "ROOT":
                    client => instance_path.to_string_lossy(),
                    server => "";
                "LIBRARY_DIR":
                    client => libraries_dir.to_string_lossy(),
                    server => "";
            }

            if let Some(loading_bar) = &loading_bar {
                emit_loading(
                    loading_bar,
                    0.0,
                    Some("Running forge processors"),
                )?;
            }
            let total_length = processors.len();
            if let Some(reporter) = &reporter {
                reporter
                    .update(
                        InstallPhaseId::RunningLoaderProcessors,
                        Some(InstallProgress {
                            current: 0,
                            total: total_length as u64,
                            secondary: None,
                        }),
                        phase_details.clone(),
                    )
                    .await?;
            }

            // Forge processors (90-100)
            for (index, processor) in processors.iter().enumerate() {
                let processor_started = Instant::now();
                if let Some(sides) = &processor.sides
                    && !sides.contains(&String::from("client"))
                {
                    if let Some(reporter) = &reporter {
                        reporter
                            .update(
                                InstallPhaseId::RunningLoaderProcessors,
                                Some(InstallProgress {
                                    current: (index + 1) as u64,
                                    total: total_length as u64,
                                    secondary: None,
                                }),
                                phase_details.clone(),
                            )
                            .await?;
                    }
                    continue;
                }
                if download_mojmaps_for_processor(
                    &state,
                    processor,
                    client_mappings.as_ref(),
                    &libraries_dir,
                    data,
                )
                .await?
                {
                    if let Some(loading_bar) = &loading_bar {
                        emit_loading(
                            loading_bar,
                            30.0 / total_length as f64,
                            Some(&format!(
                                "Running forge processor {index}/{total_length}"
                            )),
                        )?;
                    }
                    if let Some(reporter) = &reporter {
                        reporter
                            .update(
                                InstallPhaseId::RunningLoaderProcessors,
                                Some(InstallProgress {
                                    current: (index + 1) as u64,
                                    total: total_length as u64,
                                    secondary: None,
                                }),
                                phase_details.clone(),
                            )
                            .await?;
                    }
                    continue;
                }
                if processor_outputs_are_current(
                    processor,
                    &libraries_dir,
                    data,
                    &[&instance_path, &libraries_dir],
                )
                .await
                {
                    tracing::info!(
                        processor = %processor.jar,
                        index,
                        duration_ms = processor_started.elapsed().as_millis(),
                        "Skipped Forge processor because all declared outputs are valid"
                    );
                    if let Some(loading_bar) = &loading_bar {
                        emit_loading(
                            loading_bar,
                            30.0 / total_length as f64,
                            Some(&format!(
                                "Running forge processor {index}/{total_length}"
                            )),
                        )?;
                    }
                    if let Some(reporter) = &reporter {
                        reporter
                            .update(
                                InstallPhaseId::RunningLoaderProcessors,
                                Some(InstallProgress {
                                    current: (index + 1) as u64,
                                    total: total_length as u64,
                                    secondary: None,
                                }),
                                phase_details.clone(),
                            )
                            .await?;
                    }
                    continue;
                }

                // Downloads leave their own context behind; a processor
                // failure must not be reported as the last library download.
                if let Some(reporter) = &reporter {
                    reporter
                        .set_transient_context(
                            InstallErrorContext::new("run loader processor")
                                .minecraft_version(
                                    content_set.game_version.clone(),
                                )
                                .loader(content_set.loader.as_str())
                                .file_path(processor.jar.clone())
                                .java_version(java_version.parsed_version)
                                .build(),
                        )
                        .await?;
                }

                let cp = {
                    let mut cp = processor.classpath.clone();
                    cp.push(processor.jar.clone());
                    cp
                };

                let mut command =
                    java_environment::tokio_command(&processor_java);
                #[cfg(windows)]
                command.creation_flags(0x0800_0000);
                command
                    .args(&java_proxy_args)
                    .args(PROCESSOR_OUTPUT_ENCODING_ARGS)
                    .arg("-cp")
                    .arg(args::get_class_paths_jar(
                        &libraries_dir,
                        &cp,
                        &java_version.architecture,
                    )?)
                    .arg(
                        args::get_processor_main_class(args::get_lib_path(
                            &libraries_dir,
                            &processor.jar,
                            false,
                        )?)
                        .await?
                        .ok_or_else(|| {
                            crate::ErrorKind::LauncherError(format!(
                                "Could not find processor main class for {}",
                                processor.jar
                            ))
                        })?,
                    )
                    .args(args::get_processor_arguments(
                        &libraries_dir,
                        &processor.args,
                        data,
                    )?)
                    // Forge's installer processors resolve a few auxiliary
                    // paths relative to the game root. Running them from the
                    // launcher process directory can therefore exit
                    // successfully while leaving the client output jars in
                    // the wrong place (or not producing them at all).
                    .current_dir(&instance_path);
                let child = run_instance_install_command(
                    instance.id.clone(),
                    reporter
                        .as_ref()
                        .map(InstallProgressReporter::cancellation_token)
                        .unwrap_or_default(),
                    command,
                )
                .await
                .map_err(|err| {
                    crate::ErrorKind::LauncherError(format!(
                        "Error running processor: {err}",
                    ))
                })?;

                if !child.status.success() {
                    tracing::warn!(
                        processor = %processor.jar,
                        index,
                        status = %child.status,
                        stdout = %processor_output_for_log(&child.stdout),
                        stderr = %processor_output_for_log(&child.stderr),
                        "Forge processor failed"
                    );
                    return Err(crate::ErrorKind::LauncherError(
                        processor_failure_message(
                            processor,
                            child.status,
                            &child.stdout,
                            &child.stderr,
                        ),
                    )
                    .as_error());
                }
                tracing::info!(
                    processor = %processor.jar,
                    index,
                    duration_ms = processor_started.elapsed().as_millis(),
                    "Completed Forge processor"
                );

                if let Some(loading_bar) = &loading_bar {
                    emit_loading(
                        loading_bar,
                        30.0 / total_length as f64,
                        Some(&format!(
                            "Running forge processor {index}/{total_length}"
                        )),
                    )?;
                }
                if let Some(reporter) = &reporter {
                    reporter
                        .update(
                            InstallPhaseId::RunningLoaderProcessors,
                            Some(InstallProgress {
                                current: (index + 1) as u64,
                                total: total_length as u64,
                                secondary: None,
                            }),
                            phase_details.clone(),
                        )
                        .await?;
                }
            }
            // Later steps set no context of their own and must not be
            // reported as the last processor or download.
            if let Some(reporter) = &reporter {
                reporter.clear_context().await?;
            }
        }
    }

    external_version::finalize_external_version(
        instance,
        &version_jar,
        &content_set.game_version,
        &version_info,
        &state,
        &java_version.architecture,
        minecraft_updated,
        minecraft_progress.as_ref(),
        &database_cancellation,
    )
    .await?;
    if let Some(progress) = minecraft_progress {
        progress.finish().await?;
    }
    let protocol_version = read_protocol_version_from_jar(client_path).await?;

    if let Some(completion_policy) = completion_policy {
        run_install_database_write(
            &state.install_db_semaphore,
            &database_cancellation,
            crate::state::instances::commands::set_applied_content_set_protocol_version(
                &instance.id,
                protocol_version,
                &state.pool,
            ),
        )
        .await?;
        run_install_database_write(
            &state.install_db_semaphore,
            &database_cancellation,
            promote_external_instance_link(instance, &state),
        )
        .await?;
        if completion_policy == InstanceCompletionPolicy::FinalizeHere {
            run_install_database_write(
                &state.install_db_semaphore,
                &database_cancellation,
                crate::state::instances::commands::set_instance_install_stage(
                    &instance.id,
                    InstanceInstallStage::Installed,
                    &state.pool,
                ),
            )
            .await?;
            emit_instance(&instance.id, InstancePayloadType::Edited).await?;
        }
    }
    if let Some(loading_bar) = &loading_bar {
        emit_loading(loading_bar, 1.0, Some("Finished installing"))?;
    }

    Ok(PreparedMinecraftRuntime {
        fallback_loader_version,
        protocol_version,
    })
}

pub async fn install_minecraft_for_instance_id_with_reporter(
    instance_id: &str,
    repairing: bool,
    reporter: Option<InstallProgressReporter>,
    completion_policy: InstanceCompletionPolicy,
) -> crate::Result<()> {
    let state = State::get().await?;
    let context =
        crate::state::instances::commands::get_instance_launch_context(
            instance_id,
            &state.pool,
        )
        .await?
        .ok_or_else(|| {
            crate::ErrorKind::OtherError(format!(
                "Tried to install a nonexistent or unloaded instance {instance_id}!"
            ))
        })?;

    install_minecraft_with_reporter(
        &context,
        repairing,
        reporter,
        completion_policy,
    )
    .await
}

pub async fn install_minecraft_for_instance_id_with_local_source(
    instance_id: &str,
    local_source: Option<LocalRuntimeSource>,
    repairing: bool,
    reporter: Option<InstallProgressReporter>,
    completion_policy: InstanceCompletionPolicy,
) -> crate::Result<()> {
    let state = State::get().await?;
    let context =
        crate::state::instances::commands::get_instance_launch_context(
            instance_id,
            &state.pool,
        )
        .await?
        .ok_or_else(|| {
            crate::ErrorKind::OtherError(format!(
                "Tried to install a nonexistent or unloaded instance {instance_id}!"
            ))
        })?;

    install_minecraft_with_local_source(
        &context,
        repairing,
        reporter,
        local_source.as_ref(),
        Some(completion_policy),
    )
    .await
    .map(|_| ())
}

pub async fn read_protocol_version_from_jar(
    path: PathBuf,
) -> crate::Result<Option<u32>> {
    let zip = async_zip::tokio::read::fs::ZipFileReader::new(path).await?;
    let Some(entry_index) = zip
        .file()
        .entries()
        .iter()
        .position(|x| matches!(x.filename().as_str(), Ok("version.json")))
    else {
        return Ok(None);
    };

    #[derive(Deserialize, Debug)]
    struct VersionData {
        protocol_version: Option<u32>,
    }

    let mut data = vec![];
    zip.reader_with_entry(entry_index)
        .await?
        .read_to_end_checked(&mut data)
        .await?;
    let data: VersionData = serde_json::from_slice(&data)?;

    Ok(data.protocol_version)
}

/// Selects a Java runtime from the HMCL private settings of a directly
/// associated instance, if one is configured and usable.
async fn select_hmcl_java(
    direct: &DirectLinkedLaunch,
    settings: &crate::launcher::local_version::HmclVersionSettings,
) -> Option<JavaVersion> {
    select_linked_java(hmcl_java_candidates(settings, &direct.dot_minecraft))
        .await
}

/// Selects a Java runtime from the PCL/PCL-CE per-instance Java preference of
/// a directly associated instance (see
/// `PclLaunchSettings::java_candidates`).
async fn select_pcl_java(
    direct: &DirectLinkedLaunch,
    settings: &direct_link::PclLaunchSettings,
) -> Option<JavaVersion> {
    select_linked_java(settings.java_candidates(
        &direct.version_dir(),
        direct.launcher_root.as_deref(),
    ))
    .await
}

/// Verifies linked-launcher Java candidates in order and returns the first
/// usable one.
async fn select_linked_java(candidates: Vec<PathBuf>) -> Option<JavaVersion> {
    for candidate in candidates {
        match crate::api::jre::check_jre(candidate).await {
            Ok(java) => {
                tracing::info!(
                    java = %java.path,
                    "Using the Java runtime configured by the linked launcher"
                );
                return Some(java);
            }
            Err(error) => {
                tracing::debug!(
                    %error,
                    "Skipping unusable linked-launcher Java candidate"
                );
            }
        }
    }

    None
}

/// Resolves the game directory a directly associated instance actually plays
/// from. The selected runtime adapter preserves each external launcher's
/// shared or version-isolated path semantics. `None` when the instance is not
/// directly associated or its linked metadata is incomplete.
///
/// Content browsing (mods/worlds listing) uses this so it reads the same
/// folders the launch does. If a version chain cannot be resolved, the
/// selected runtime adapter supplies a mode-appropriate external fallback.
pub(crate) fn linked_game_dir(instance: &Instance) -> Option<PathBuf> {
    let adapter =
        InstanceRuntimeAdapter::external_for_instance(instance).ok()??;
    Some(adapter.game_dir())
}

fn link_project_and_version(
    link: &InstanceLink,
) -> (Option<&String>, Option<&String>) {
    match link {
        InstanceLink::ModrinthModpack {
            project_id,
            version_id,
        }
        | InstanceLink::CurseForgeModpack {
            project_id,
            version_id,
        } => (Some(project_id), Some(version_id)),
        InstanceLink::ServerProject { project_id } => (Some(project_id), None),
        InstanceLink::ServerProjectModpack {
            server_project_id,
            content_version_id,
            ..
        } => (Some(server_project_id), Some(content_version_id)),
        InstanceLink::ImportedModpack {
            project_id,
            version_id,
            ..
        } => (project_id.as_ref(), version_id.as_ref()),
        InstanceLink::Unmanaged | InstanceLink::SharedInstance { .. } => {
            (None, None)
        }
    }
}

const FREETYPE_REPAIR_BUDGET: Duration = Duration::from_secs(5);

pub(crate) fn freetype_repair_budget(
    game_version: &str,
    local_runtime_only: bool,
) -> Duration {
    if !local_runtime_only && freetype::affected_game_version(game_version) {
        FREETYPE_REPAIR_BUDGET
    } else {
        Duration::ZERO
    }
}

fn freetype_repair_deadline(
    launch_deadline: tokio::time::Instant,
    repair_budget: Duration,
) -> Option<tokio::time::Instant> {
    if repair_budget.is_zero() {
        return None;
    }
    // Leave time for normal dependency preparation and process startup.
    let now = tokio::time::Instant::now();
    let latest = launch_deadline.checked_sub(Duration::from_secs(10))?;
    (latest > now).then(|| latest.min(now + repair_budget))
}

async fn run_optional_freetype_step<T>(
    deadline: tokio::time::Instant,
    step: &str,
    work: impl Future<Output = crate::Result<T>>,
) -> Option<T> {
    if deadline <= tokio::time::Instant::now() {
        return None;
    }
    match tokio::time::timeout_at(deadline, work).await {
        Ok(Ok(value)) => Some(value),
        Ok(Err(error)) => {
            tracing::warn!(step, %error, "FreeType repair could not finish; continuing launch");
            None
        }
        Err(_) => {
            tracing::warn!(
                step,
                "FreeType repair timed out; continuing launch"
            );
            None
        }
    }
}

#[tracing::instrument(skip_all, level = "info")]
#[allow(clippy::too_many_arguments)]
pub async fn launch_minecraft(
    java_args: &[String],
    env_args: &[(String, String)],
    mc_set_options: &[(String, String)],
    wrapper: &Option<String>,
    memory: &MemorySettings,
    resolution: &WindowSize,
    maximize_window: bool,
    window_title: Option<String>,
    launch_preparation_timeout: u64,
    launch_deadline: tokio::time::Instant,
    credentials: &Credentials,
    post_exit_hook: Option<String>,
    context: &InstanceLaunchContext,
    gc_intent: Option<crate::launcher::jvm_args::GcLaunchIntent>,
    gc_report: &mut Option<crate::launcher::jvm_args::GcLaunchReport>,
    mut quick_play_type: QuickPlayType,
    offline_mode: bool,
) -> crate::Result<ProcessMetadata> {
    let _metadata_usage = crate::storage::usage::lease().await?;
    let instance = &context.instance;
    let content_set = &context.applied_content_set;

    if !crate::state::recovery::coordinator::fail_ok(&instance.id)
        && (instance.install_stage == InstanceInstallStage::PackInstalling
            || instance.install_stage
                == InstanceInstallStage::MinecraftInstalling)
    {
        return Err(crate::ErrorKind::LauncherError(
            "Instance is still installing".to_string(),
        )
        .into());
    }

    if instance.install_stage != InstanceInstallStage::Installed
        && !crate::state::recovery::coordinator::fail_ok(&instance.id)
    {
        return Err(crate::ErrorKind::LauncherError(
            "Instance is not installed; start an install job first".to_string(),
        )
        .into());
    }

    let state = State::get().await?;
    let recovery_mode =
        crate::state::store::recovery_mode::root(&state.pool).is_some();
    // Storage recovery restricts repair/downloads; authentication keeps the
    // caller's chosen online/offline mode.
    let local_runtime_only = offline_mode || recovery_mode;

    let runtime =
        InstanceRuntimeAdapter::for_instance(instance, &state.directories)?;
    let direct_launch = runtime.direct_link().cloned();
    if !recovery_mode && direct_launch.is_some() && !instance.is_direct_linked()
    {
        // Instances created before direct-link metadata was introduced retain
        // their external `game_dir_override`. Their adapter above already
        // launches them in place; persist the resolved identity now so future
        // launches, content scans, and settings all use the same external
        // runtime. A persistence failure must not make an otherwise valid
        // existing instance unlaunchable.
        if let Err(error) =
            promote_external_instance_link(instance, &state).await
        {
            tracing::warn!(
                %error,
                instance = %instance.id,
                "Could not persist the migrated external instance link"
            );
        }
    }
    let mut resolved_linked = direct_launch
        .as_ref()
        .map(DirectLinkedLaunch::resolve)
        .transpose()?;
    // PCL/PCL-CE may isolate a version under versions/<id>; HMCL and generic
    // linked installations launch from the shared .minecraft root.
    let instance_path = if let Some(resolved) = &resolved_linked {
        io::canonicalize(&resolved.game_dir)?
    } else {
        get_instance_full_path(
            &instance.path,
            instance.game_dir_override.as_deref(),
        )
        .await?
    };

    let cache_behaviour =
        local_runtime_only.then_some(CacheBehaviour::CacheOnly);
    let mut linked_libraries = None;
    let manifest_paths;
    let mut pcl_ce_client = None;
    let mut mmc_profile = None;

    // PCL/PCL-CE expose per-instance launch preferences (Java, memory, custom
    // arguments) in their own config files; load them once for this launch.
    let pcl_launch = direct_launch
        .as_ref()
        .filter(|direct| {
            matches!(
                direct.dialect,
                LinkedLauncherDialect::Pcl | LinkedLauncherDialect::PclCe
            )
        })
        .map(DirectLinkedLaunch::pcl_launch_settings);
    let pcl_ce = direct_launch
        .as_ref()
        .zip(pcl_launch.as_ref())
        .filter(|(direct, _)| direct.dialect == LinkedLauncherDialect::PclCe);
    if matches!(quick_play_type, QuickPlayType::None)
        && let Some((_, settings)) = pcl_ce
        && let Some(server) =
            settings.pcl_ce_instance_value("VersionServerEnter")
        && !server.trim().is_empty()
    {
        quick_play_type = QuickPlayType::Server(ServerAddress::Unresolved(
            server.trim().to_owned(),
        ));
    }

    let (
        mut version_info,
        minecraft_updated,
        version_jar,
        launch_version_id,
        launch_version_type,
        quick_play_version,
        hmcl_settings,
        launch_release_time,
    ) = if let Some(direct) = &direct_launch {
        // The dialect-specific resolver has already folded the external
        // version JSONs into the manifest used for this launch.
        let mut merged = resolved_linked
            .take()
            .expect("direct launch resolution accompanies direct metadata")
            .merged;
        manifest_paths = std::mem::take(&mut merged.manifest_paths);
        pcl_ce_client = direct.pcl_ce_client_jar(
            &mut merged,
            content_set.loader,
            &content_set.game_version,
        )?;
        // Same loader normalization the managed install path applies. The
        // merged list drives the ensure pass, native extraction, the launch
        // classpath, and the VersionInfo projection below, so dropping the
        // Cleanroom conflicts here — the whole vanilla LWJGL 2 family
        // (`org.lwjgl.lwjgl:lwjgl` binding, `lwjgl_util` at
        // 2.9.4-nightly-20150209, and the natives-only `lwjgl-platform`
        // carrier whose root-level `lwjgl.dll` would otherwise be what
        // `System.loadLibrary("lwjgl")` resolves first), plus the vanilla JNA
        // platform and Mojang ICU (pre-existing Axolotl Cleanroom rule) —
        // covers direct ensure, classpath, and launch at once; the Cleanroom
        // LWJGL 3 line, lwjglxx, and the vanilla JNA core are never affected.
        for removed_library in
            normalize_merged_loader_libraries(content_set.loader, &mut merged)
        {
            tracing::info!(
                loader = content_set.loader.as_str(),
                version = %merged.id,
                removed_library,
                "Removed loader-incompatible library from linked version profile"
            );
        }
        linked_libraries = Some(merged.libraries.clone());

        // Best-effort reuse of the shared metadata manifest for behaviors
        // keyed on the vanilla release order (Quick Play support, pre-1.13
        // library rules); unknown base versions fall back conservatively.
        let (minecraft_updated, quick_play_version) =
            match resolve_minecraft_manifest_with_cache(
                &content_set.game_version,
                &state,
                cache_behaviour,
            )
            .await
            {
                Ok((minecraft, version_index)) => (
                    version_index
                        <= minecraft
                            .versions
                            .iter()
                            .position(|x| x.id == "22w16a")
                            .unwrap_or(0),
                    QuickPlayVersion::find_version(
                        version_index,
                        &minecraft.versions,
                    ),
                ),
                Err(error) => {
                    tracing::warn!(
                        %error,
                        version = %content_set.game_version,
                        "Linked version not found in Minecraft metadata; \
                         using conservative launch defaults"
                    );
                    conservative_launch_facts(&merged)
                }
            };

        let version_jar = merged
            .jar
            .clone()
            .unwrap_or_else(|| content_set.game_version.clone());
        let hmcl_settings = std::mem::take(&mut merged.hmcl_settings);
        let version_info = merged_to_version_info(merged)?;
        let launch_version_type = version_info.type_.clone();

        (
            version_info,
            minecraft_updated,
            version_jar,
            direct.version_id.clone(),
            launch_version_type,
            quick_play_version,
            hmcl_settings,
            // Unused: the options.txt language pass never runs for directly
            // associated instances.
            chrono::DateTime::<Utc>::MIN_UTC,
        )
    } else {
        let cached_minecraft = resolve_minecraft_manifest_with_cache(
            &content_set.game_version,
            &state,
            Some(CacheBehaviour::CacheOnly),
        )
        .await;
        let (minecraft, version_index) = match cached_minecraft {
            Ok(value) => value,
            Err(error) if local_runtime_only => return Err(error),
            Err(_) => {
                resolve_minecraft_manifest_with_cache(
                    &content_set.game_version,
                    &state,
                    cache_behaviour,
                )
                .await?
            }
        };
        let version = &minecraft.versions[version_index];
        let minecraft_updated = version_index
            <= minecraft
                .versions
                .iter()
                .position(|x| x.id == "22w16a")
                .unwrap_or(0);

        mmc_profile = multimc::MultiMcProfile::load(
            &instance_path,
            &content_set.game_version,
            content_set.loader,
            content_set.loader_version.as_deref(),
        )
        .await?;
        let metadata_loader =
            mmc_profile.as_ref().map_or(content_set.loader, |profile| {
                profile.metadata_loader(content_set.loader)
            });
        let (loader_version, mut version_info) = load_managed_launch_profile(
            &state,
            version,
            metadata_loader,
            content_set.loader_version.as_deref(),
            local_runtime_only,
        )
        .await?;
        let version_jar =
            loader_version.as_ref().map_or(version.id.clone(), |it| {
                format!("{}-{}", version.id.clone(), it.id.clone())
            });
        manifest_paths = vec![
            state
                .directories
                .version_dir(&version_jar)
                .join(format!("{version_jar}.json")),
        ];

        if version_info.logging.is_none() {
            let requires_logging_info = version_index
                <= minecraft
                    .versions
                    .iter()
                    .position(|x| x.id == "13w39a")
                    .unwrap_or(0);
            if requires_logging_info && !local_runtime_only {
                // Logging belongs to the base game; recovering it must not
                // reintroduce an online loader catalog dependency.
                let (_, vanilla) = load_managed_launch_profile(
                    &state,
                    version,
                    ModLoader::Vanilla,
                    None,
                    false,
                )
                .await?;
                version_info.logging = vanilla.logging;
            }
        }

        if let Some(profile) = &mmc_profile {
            let vanilla = if profile.replaces_minecraft()
                && metadata_loader != ModLoader::Vanilla
            {
                Some(if local_runtime_only {
                    download::load_local_version_info(
                        &state,
                        version,
                        ModLoader::Vanilla,
                        None,
                    )
                    .await?
                } else {
                    download::download_version_info(
                        &state,
                        version,
                        ModLoader::Vanilla,
                        None,
                        None,
                        None,
                        None,
                    )
                    .await?
                })
            } else {
                None
            };
            profile
                .apply(
                    &mut version_info,
                    vanilla.as_ref(),
                    &state.directories.libraries_dir(),
                )
                .await?;
        }
        let version_jar =
            mmc_profile.as_ref().map_or(version_jar.clone(), |profile| {
                profile.cache_key(&version_jar)
            });

        let quick_play_version =
            QuickPlayVersion::find_version(version_index, &minecraft.versions);
        let launch_version_id = version.id.clone();
        let launch_release_time = version.release_time;

        (
            version_info,
            minecraft_updated,
            version_jar,
            launch_version_id,
            version.type_.clone(),
            quick_play_version,
            crate::launcher::local_version::HmclVersionSettings::default(),
            launch_release_time,
        )
    };

    if direct_launch.is_none() {
        if local_runtime_only {
            download::ensure_local_log_config(&state, &version_info)?;
        } else {
            let _ = download_log_config(
                &state,
                None,
                &version_info,
                None,
                false,
                None,
            )
            .await?;
        }
    }

    let java_version = if let Some(java) =
        context.launch_overrides.java_path.as_ref()
    {
        crate::api::jre::check_jre(std::path::PathBuf::from(java)).await?
    } else if direct_launch
        .as_ref()
        .is_some_and(|direct| direct.dialect == LinkedLauncherDialect::Hmcl)
        && let Some(java) = select_hmcl_java(
            direct_launch.as_ref().expect("checked above"),
            &hmcl_settings,
        )
        .await
    {
        // The linked launcher configured its own Java runtime for this
        // version; prefer it over Axolotl's discovery.
        java
    } else if let (Some(direct), Some(pcl)) =
        (direct_launch.as_ref(), pcl_launch.as_ref())
        && matches!(
            direct.dialect,
            LinkedLauncherDialect::Pcl | LinkedLauncherDialect::PclCe
        )
        && let Some(java) = select_pcl_java(direct, pcl).await
    {
        // The linked PCL/PCL-CE instance selected its own Java runtime;
        // prefer it over Axolotl's discovery.
        java
    } else {
        let key = required_java_major(&version_info);

        if let Some(java) = crate::api::jre::find_java_for_version(key).await? {
            java
        } else if let Some(java) =
            crate::api::jre::find_compatible_java_for_version(key).await?
        {
            tracing::info!(
                version = java.version,
                java = java.path,
                "Using a compatible Java runtime instead of the recommended version"
            );
            java
        } else {
            return Err(crate::ErrorKind::LauncherError(
                "Missing correct java installation".to_string(),
            )
            .into());
        }
    };

    // Test jre version
    let java_version =
        crate::api::jre::check_jre(java_version.path.clone().into()).await?;
    crate::api::jre::ensure_java_storage_approved(&java_version).await?;
    validate_loader_java_version(&version_info, &java_version)?;

    // Runtime-verify and fall back for GC arguments against the *actual* JVM
    // that will run Minecraft. The frontend supplies an ordered candidate
    // chain; we keep the preferred strategy only if this JVM understands it,
    // pruning unsupported tuning flags and falling back down the chain as
    // needed. Without an intent, keep the user's arguments but do not pass
    // the launcher's automatic-preset marker to Java.
    let mut resolved_java_args = java_args.to_vec();
    // Custom JVM arguments from the linked launcher enter the same GC
    // compatibility pipeline below: unsupported tuning flags are pruned
    // against the actual JVM instead of reaching it unvalidated.
    if let Some((_, pcl_ce_settings)) = pcl_ce {
        if let Some(custom) = pcl_ce_settings.extra_jvm_arguments_text() {
            resolved_java_args
                .extend(pcl_ce_command::split_windows_arguments(custom));
        }
    } else if let Some(pcl) = &pcl_launch {
        resolved_java_args.extend(pcl.extra_jvm_args());
    }
    if let Some(gc_intent) = gc_intent {
        tracing::info!(
            java = %java_version.path,
            "Verifying GC arguments against the selected JVM",
        );
        let report = crate::launcher::jvm_args::resolve_gc_block(
            Path::new(java_version.path.as_str()),
            &mut resolved_java_args,
            &gc_intent,
        )
        .await;
        if report.fell_back() {
            tracing::info!(?report, "GC arguments adjusted for this JVM");
        }
        *gc_report = Some(report);
    }

    // Apply the mappable linked-launcher private settings for directly
    // associated instances on top of the resolved launch configuration.
    let mut effective_memory = *memory;
    let mut effective_resolution = *resolution;
    // Extra game arguments appended after the vanilla game arguments.
    let mut extra_game_args: Vec<String> = Vec::new();
    if let Some(direct) = direct_launch.as_ref()
        && direct.dialect == LinkedLauncherDialect::Hmcl
    {
        let hmcl_effective = hmcl_with_global_fallback(
            &hmcl_settings,
            direct.launcher_root.as_deref(),
        );
        extra_game_args.extend(apply_hmcl_settings(
            &hmcl_effective,
            &mut effective_memory,
            &mut effective_resolution,
            &mut resolved_java_args,
            Some(java_version.parsed_version),
        ));
    } else if let (Some(direct), Some(pcl)) =
        (direct_launch.as_ref(), pcl_launch.as_ref())
        && matches!(
            direct.dialect,
            LinkedLauncherDialect::Pcl | LinkedLauncherDialect::PclCe
        )
    {
        // PCL's RAM estimate needs the mod presence of the resolved game
        // directory and the bitness of the JVM chosen above.
        let (modable, opti_fine) =
            pcl_ram_profile(version_info.libraries.as_slice());
        let is_32_bit_java =
            crate::launcher::direct_link::linked_architecture_width(
                &java_version.architecture,
            ) == "32";
        if let Some(maximum) = pcl.resolve_ram_mb(
            &instance_path,
            modable,
            opti_fine,
            pcl_available_memory_gb(),
            is_32_bit_java,
        ) {
            tracing::info!(
                maximum,
                "Using the memory allocation configured by the linked PCL \
                 instance"
            );
            effective_memory.maximum = maximum;
        }
        if pcl_ce.is_none() {
            extra_game_args.extend(pcl.extra_game_args());
        }
    }
    if let Some((_, settings)) = pcl_ce
        && let Some(window_mode) =
            settings.pcl_ce_global_value("LaunchArgumentWindowType")
    {
        if window_mode == "3" || window_mode.eq_ignore_ascii_case("custom") {
            let dimension = |key, default| {
                settings
                    .pcl_ce_global_value(key)
                    .and_then(|value| value.parse::<u16>().ok())
                    .unwrap_or(default)
                    .max(100)
            };
            effective_resolution = WindowSize(
                dimension("LaunchArgumentWindowWidth", 854),
                dimension("LaunchArgumentWindowHeight", 480),
            );
        } else if matches!(window_mode, "0" | "1" | "4")
            || ["fullscreen", "default", "maximized"]
                .iter()
                .any(|mode| window_mode.eq_ignore_ascii_case(mode))
        {
            effective_resolution = WindowSize(854, 480);
        }
    }
    jvm_args::remove_unresolved_auto_gc_marker(&mut resolved_java_args);

    let settings = crate::state::Settings::get(&state.data).await?;
    let minecraft_java = java_environment::minecraft_java_executable(
        &java_version.path,
        settings.minecraft_use_console_java,
    )?;

    #[cfg(target_os = "windows")]
    if settings.auto_set_java_high_performance_mode {
        if let Err(error) = set_high_performance_gpu_preference(&minecraft_java)
        {
            tracing::warn!(%error, java = %java_version.path, "Failed to set Java high-performance GPU preference");
        }

        match std::env::current_exe() {
            Ok(launcher_path) => {
                if let Err(error) =
                    set_high_performance_gpu_preference(&launcher_path)
                {
                    tracing::warn!(%error, launcher = %launcher_path.display(), "Failed to set launcher high-performance GPU preference");
                }
            }
            Err(error) => {
                tracing::warn!(%error, "Failed to determine launcher executable for high-performance GPU preference");
            }
        }
    }

    #[cfg(target_os = "linux")]
    let high_performance_gpu_environment =
        if settings.auto_set_java_high_performance_mode {
            high_performance_gpu_environment().await
        } else {
            Vec::new()
        };

    let client_path = if let Some(direct) = &direct_launch {
        // The game jar lives inside the linked installation.
        pcl_ce_client.as_ref().map_or_else(
            || direct.client_jar(&version_jar),
            |client| client.path.clone(),
        )
    } else {
        let mut vanilla_client_path = state
            .directories
            .version_dir(&version_jar)
            .join(format!("{version_jar}.jar"));
        if let Some(profile) = &mmc_profile {
            vanilla_client_path = profile
                .prepare_runtime(
                    &state,
                    &vanilla_client_path,
                    &java_version.architecture,
                    minecraft_updated,
                    local_runtime_only,
                )
                .await?
                .assemble(&vanilla_client_path, &instance_path)
                .await?;
        }
        match crate::api::instance::assemble_for_launch(
            &instance_path,
            &content_set.game_version,
            &vanilla_client_path,
        )
        .await?
        {
            Some(assembled) => assembled,
            None => vanilla_client_path,
        }
    };

    let args = version_info.arguments.clone().unwrap_or_default();
    let mut command = match wrapper {
        Some(hook) => {
            let mut cmd = shlex::split(hook)
                .ok_or_else(|| {
                    crate::ErrorKind::LauncherError(format!(
                        "Invalid wrapper command: {hook}",
                    ))
                })?
                .into_iter();
            let mut command = Command::new(cmd.next().ok_or(
                crate::ErrorKind::LauncherError(
                    "Empty wrapper command".to_owned(),
                ),
            )?);
            command.args(cmd);
            command.arg(&minecraft_java);
            command
        }
        None => Command::new(&minecraft_java),
    };

    let env_args = Vec::from(env_args);

    // Check if instance has a running process, and reject running the command if it does
    // Done late so a quick double call doesn't launch two instances
    let existing_processes = process::get_by_instance_id(&instance.id).await?;
    if let Some(process) = existing_processes.first() {
        return Err(crate::ErrorKind::LauncherError(format!(
            "Instance {} is already running as process {}",
            instance.id, process.uuid
        ))
        .as_error());
    }

    let game_version = &content_set.game_version;
    if !recovery_mode && freetype::affected_game_version(game_version) {
        let java_arch = &java_version.architecture;
        if pcl_ce.is_some()
            && let Some(libraries) = &mut linked_libraries
        {
            // PCL-CE normalizes for the host and then discards library rules.
            libraries.retain(|linked| {
                freetype::matches_fixed_native_target(
                    &linked.library,
                    java_arch,
                )
            });
            version_info.libraries = libraries
                .iter()
                .map(|linked| linked.library.clone())
                .collect();
        }
        if let Some(repair_deadline) = freetype_repair_deadline(
            launch_deadline,
            freetype_repair_budget(game_version, local_runtime_only),
        ) {
            let mut candidate_linked = linked_libraries.clone();
            let candidate = if let Some(libraries) = &mut candidate_linked {
                freetype::patch_linked_libraries(
                    game_version,
                    libraries,
                    java_arch,
                )
                .then(|| {
                    if pcl_ce.is_some() {
                        libraries.retain(|linked| {
                            freetype::matches_fixed_native_target(
                                &linked.library,
                                java_arch,
                            )
                        });
                    }
                    libraries
                        .iter()
                        .map(|linked| linked.library.clone())
                        .collect()
                })
            } else {
                let mut libraries = version_info.libraries.clone();
                freetype::patch_libraries(
                    game_version,
                    &mut libraries,
                    java_arch,
                )
                .then_some(libraries)
            };
            if let Some(candidate) = candidate {
                let libraries_dir = runtime.libraries_dir(&state.directories);
                let repair = download::ensure_launch_freetype(
                    &state,
                    &libraries_dir,
                    &candidate,
                    game_version,
                    java_arch,
                    minecraft_updated,
                );
                if run_optional_freetype_step(
                    repair_deadline,
                    "prepare libraries",
                    repair,
                )
                .await
                .is_some()
                {
                    version_info.libraries = candidate;
                    linked_libraries = candidate_linked;

                    let versions_dir = direct_launch.as_ref().map_or_else(
                        || state.directories.versions_dir(),
                        |direct| direct.dot_minecraft.join("versions"),
                    );
                    let persist = async {
                        let repair = freetype_manifest::prepare(
                            &manifest_paths,
                            &versions_dir,
                            direct_launch.as_ref().map(|direct| direct.dialect),
                        )
                        .await?;
                        download::ensure_freetype_artifacts(
                            &state,
                            &libraries_dir,
                            repair.downloads(),
                            game_version,
                        )
                        .await?;
                        repair.persist().await
                    };
                    run_optional_freetype_step(
                        repair_deadline,
                        "save manifests",
                        persist,
                    )
                    .await;
                }
            }
        }
    }

    // Ensure phase (HMCL/PCL parity): before anything reads from the linked
    // installation, complete its missing libraries, assets, and logging
    // config in the standard shared locations. Offline mode forbids fetching
    // any of these dependencies.
    if !local_runtime_only
        && let (Some(direct), Some(libraries)) =
            (&direct_launch, linked_libraries.as_deref())
    {
        if let Some(client) = &pcl_ce_client {
            direct_ensure::ensure_pcl_ce_launch_dependencies(
                &state,
                direct,
                libraries,
                &version_info,
                &java_version.architecture,
                minecraft_updated,
                client,
            )
            .await?;
        } else {
            direct_ensure::ensure_direct_launch_dependencies(
                &state,
                direct,
                libraries,
                &version_info,
                &java_version.architecture,
                minecraft_updated,
            )
            .await?;
        }
    }

    let natives_dir = if let Some(direct) = &direct_launch {
        state
            .directories
            .version_natives_dir(&direct.natives_cache_key())
    } else {
        state.directories.version_natives_dir(&version_jar)
    };
    // Linked native archives can change outside Axolotl, so rebuild only the
    // Axolotl-owned linked cache on every launch. Never mutate linked folders.
    if direct_launch.is_some() && natives_dir.exists() {
        io::remove_dir_all(&natives_dir).await?;
    }
    if !natives_dir.exists() {
        io::create_dir_all(&natives_dir).await?;
    }
    if let (Some(direct), Some(libraries)) =
        (direct_launch.clone(), linked_libraries.clone())
    {
        // Linked instances rebuild the Axolotl-owned natives cache on every
        // launch; the managed restore path below must never touch them.
        let target = natives_dir.clone();
        let java_arch = java_version.architecture.clone();
        tokio::task::spawn_blocking(move || {
            extract_linked_natives(
                &direct,
                &libraries,
                &target,
                &java_arch,
                minecraft_updated,
            )
        })
        .await??;
    } else if direct_launch.is_none() {
        if local_runtime_only {
            natives::prepare_native_libraries(
                &state.directories.natives_dir(),
                &state.directories.libraries_dir(),
                &state.directories.caches_dir(),
                version_info.libraries.as_slice(),
                &version_jar,
                &java_version.architecture,
                minecraft_updated,
            )
            .await?;
        } else {
            download::download_libraries(
                &state,
                None,
                version_info.libraries.as_slice(),
                &version_jar,
                None,
                0.0,
                &java_version.architecture,
                false,
                minecraft_updated,
                None,
            )
            .await?;
        }
    }

    tracing::debug!(
        "Found QuickPlayVersion for {}: {quick_play_version:?}",
        content_set.game_version
    );
    if let QuickPlayType::Server(address) = &mut quick_play_type
        && (pcl_ce.is_some()
            || quick_play_version.server
                >= QuickPlayServerVersion::BuiltinLegacy)
    {
        // Record last-played for the original server address immediately so
        // recent-worlds can match without DNS/SRV resolution.
        let original = match address {
            ServerAddress::Unresolved(address) => parse_server_address(address)
                .ok()
                .map(|(h, p)| (h.to_owned(), p)),
            ServerAddress::Resolved {
                original_host,
                original_port,
                ..
            } => Some((original_host.clone(), *original_port)),
        };
        if let Some((host, port)) = original
            && let Err(e) = JoinLog::set(
                &state.data,
                &JoinLogKey {
                    instance_id: instance.id.clone(),
                    host,
                    port,
                },
                Some(&JoinLogEntry {
                    join_time: Utc::now(),
                }),
            )
            .await
        {
            tracing::warn!("Failed to write server join log entry: {e}");
        }

        if pcl_ce.is_none() {
            address.resolve().await?;
        }
    }

    let (main_class_keep_alive, main_class_path) =
        get_resource_file!(env "JAVA_JARS_DIR" / "theseus.jar")?;
    let yggdrasil_agent = if credentials.is_yggdrasil() {
        let account = credentials.yggdrasil.as_ref().ok_or_else(|| {
            crate::ErrorKind::LauncherError(
                "Yggdrasil account metadata is missing".to_string(),
            )
            .as_error()
        })?;
        let metadata =
            crate::state::fetch_yggdrasil_metadata(&account.api_root).await?;
        let agent_path =
            main_class_keep_alive.path().join("authlib-injector.jar");
        io::write(
            &agent_path,
            include_bytes!(concat!(
                env!("JAVA_JARS_DIR"),
                "/authlib-injector.jar"
            )),
        )
        .await?;
        Some((
            io::canonicalize(agent_path)?,
            metadata.api_root,
            BASE64_STANDARD.encode(metadata.raw),
        ))
    } else {
        None
    };

    let rpc_server = RpcServerBuilder::new().launch().await?;

    let launch_libraries_dir = runtime.libraries_dir(&state.directories);
    let launch_log_configs_dir = runtime.log_configs_dir(&state.directories);
    let class_paths = if let (Some(direct), Some(libraries)) =
        (&direct_launch, linked_libraries.as_deref())
    {
        if let Some((_, settings)) = pcl_ce {
            args::get_pcl_ce_class_paths(
                direct,
                libraries,
                &main_class_path,
                &client_path,
                &instance_path,
                settings.pcl_ce_classpath_head(),
                &java_version.architecture,
            )?
        } else {
            args::get_linked_class_paths(
                direct,
                libraries,
                &[&main_class_path, &client_path],
                &java_version.architecture,
                minecraft_updated,
            )?
        }
    } else {
        args::get_class_paths(
            &launch_libraries_dir,
            version_info.libraries.as_slice(),
            &[&main_class_path, &client_path],
            &java_version.architecture,
            minecraft_updated,
        )?
    };

    let launch_assets_dir = runtime.assets_dir(&state.directories);
    let game_assets_dir = runtime.game_assets_dir(
        &state.directories,
        pcl_ce.is_some() || version_info.assets == "legacy",
    );
    let pcl_ce_values = if let Some((direct, pcl_ce_settings)) = pcl_ce {
        let version_dir = direct.version_dir();
        let context = args::PclCeArgumentContext {
            version_name: version_dir
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&direct.version_id),
            version_type: pcl_ce_settings.pcl_ce_version_type(),
            natives: &natives_dir,
            libraries: &launch_libraries_dir,
            classpath: &class_paths,
            game_directory: &instance_path,
            assets: &launch_assets_dir,
            game_assets: &game_assets_dir,
            asset_index: &version_info.asset_index.id,
            resolution: effective_resolution,
            java_arch: &java_version.architecture,
        };
        Some(context.replacements(credentials).await)
    } else {
        None
    };
    let pcl_ce_replacements = pcl_ce_values.as_ref().map(|values| {
        values
            .iter()
            .map(|(key, value)| (*key, value.as_str()))
            .collect::<Vec<_>>()
    });

    let pcl_ce_jvm = pcl_ce.zip(pcl_ce_replacements.as_deref()).map(
        |((_, settings), replacements)| args::PclCeJvmOptions {
            replacements,
            initial_heap_mb: pcl_ce_command::initial_heap_mb(
                effective_memory.maximum,
                settings
                    .pcl_ce_global_value("LaunchAdvanceLockMemory")
                    .is_some_and(|value| {
                        value.eq_ignore_ascii_case("true") || value == "1"
                    }),
                settings.pcl_ce_instance_value("VersionRamType"),
                settings.pcl_ce_global_value("LaunchRamType"),
                settings.pcl_ce_instance_value("VersionRamCustomInitial"),
                settings.pcl_ce_global_value("LaunchRamCustomInitial"),
            ),
            java_major: java_version.parsed_version,
        },
    );

    command.args(
        args::get_jvm_arguments(
            args.get(&d::minecraft::ArgumentType::Jvm)
                .map(|x| x.as_slice()),
            &natives_dir,
            &launch_libraries_dir,
            &launch_log_configs_dir,
            &class_paths,
            &main_class_path,
            &version_jar,
            effective_memory,
            resolved_java_args.clone(),
            &java_version.architecture,
            &quick_play_type,
            if pcl_ce.is_some() {
                QuickPlayVersion {
                    server: QuickPlayServerVersion::Unsupported,
                    ..quick_play_version
                }
            } else {
                quick_play_version
            },
            version_info
                .logging
                .as_ref()
                .and_then(|x| x.get(&LoggingSide::Client)),
            rpc_server.address(),
            pcl_ce_jvm,
        )?
        .into_iter(),
    );
    // Identify the launcher to Minecraft and mods consistently across every
    // loader. Append these after profile-provided JVM arguments so custom
    // arguments cannot accidentally replace the launcher's identity.
    command
        .arg("-Dminecraft.launcher.brand=Axolotl Launcher")
        .arg(format!(
            "-Dminecraft.launcher.version={}",
            env!("CARGO_PKG_VERSION")
        ));

    // PCL-style custom window title. Vanilla ignores this property, but
    // loader/mod bridges that read it get the same value as the Win32
    // rename pass applied after the window appears.
    if let Some(title) = window_title
        .as_ref()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
    {
        command.arg(format!("-Dminecraft.window.title={title}"));
    }

    // The java launcher requires access to java.lang.reflect in order to force access in to
    // whatever module the main class is in
    if java_version.parsed_version >= 9 {
        command.arg("--add-opens=java.base/java.lang.reflect=ALL-UNNAMED");
    }

    // The java launcher code requires internal JDK code in Java 25+ in order to support JEP 512
    if java_version.parsed_version >= 25 {
        command.arg("--add-opens=java.base/jdk.internal.misc=ALL-UNNAMED");
    }

    if let Some((agent_path, api_root, prefetched_metadata)) = yggdrasil_agent {
        command
            .arg(format!(
                "-javaagent:{}={api_root}",
                agent_path.to_string_lossy()
            ))
            .arg("-Dauthlibinjector.side=client")
            .arg(format!(
                "-Dauthlibinjector.yggdrasil.prefetched={prefetched_metadata}"
            ));
    }

    let manifest_game_arguments = args
        .get(&d::minecraft::ArgumentType::Game)
        .map(Vec::as_slice);
    let legacy_game_arguments = version_info.minecraft_arguments.as_deref();
    let game_arguments =
        if let (Some((_, pcl_ce_settings)), Some(replacements)) =
            (pcl_ce, pcl_ce_replacements.as_deref())
        {
            let has_library = |prefix: &str| {
                version_info.libraries.iter().any(|library| {
                    library.name.to_ascii_lowercase().starts_with(prefix)
                })
            };
            let game_options = pcl_ce_command::GameOptions {
                legacy_window_size: version_info.release_time.date_naive()
                    >= chrono::NaiveDate::from_ymd_opt(2013, 6, 17).unwrap(),
                optifine_with_forge_or_liteloader: (content_set.loader
                    == ModLoader::OptiFine
                    || has_library("optifine:optifine:"))
                    && (matches!(
                        content_set.loader,
                        ModLoader::Forge | ModLoader::LiteLoader
                    ) || has_library("net.minecraftforge:forge:")
                        || has_library("com.mumfrey:liteloader:")),
                fullscreen: pcl_ce_settings
                    .pcl_ce_global_value("LaunchArgumentWindowType")
                    .is_some_and(|value| {
                        value == "0" || value.eq_ignore_ascii_case("fullscreen")
                    }),
            };
            let mut arguments = pcl_ce_command::game_arguments_with_options(
                legacy_game_arguments,
                manifest_game_arguments,
                pcl_ce_settings.extra_game_arguments_text(),
                replacements,
                &game_options,
            );
            args::append_pcl_ce_quick_play(
                &mut arguments,
                &quick_play_type,
                version_info.release_time,
            )?;
            arguments
        } else {
            args::get_minecraft_arguments(
                manifest_game_arguments,
                legacy_game_arguments,
                credentials,
                &launch_version_id,
                &version_info.asset_index.id,
                &instance_path,
                &launch_assets_dir,
                &game_assets_dir,
                &launch_version_type,
                effective_resolution,
                &java_version.architecture,
                &quick_play_type,
                quick_play_version,
            )
            .await?
        };
    command
        .arg("com.modrinth.theseus.MinecraftLaunch")
        .arg(version_info.main_class.clone())
        .args(game_arguments.into_iter().map(encode_game_argument))
        // Linked-launcher game arguments (PCL VersionAdvanceGame, HMCL
        // auto-connect server) ride at the tail of the vanilla arguments.
        .args(extra_game_args)
        .current_dir(instance_path.clone());

    java_environment::configure_java_environment(command.as_std_mut());

    #[cfg(target_os = "linux")]
    command.envs(high_performance_gpu_environment);

    // Explicit instance choices override automatic GPU selection.
    command.envs(env_args);

    // Overwrites the minecraft options.txt file with the settings from the profile
    // Uses 'a:b' syntax which is not quite yaml
    // Directly associated instances never write into the linked folder.
    let offline_skin_pack = if direct_launch.is_some() {
        // Writing the offline skin pack would modify the linked folder.
        crate::minecraft_skins::OfflineSkinPackOptions {
            enabled_pack_id: None,
        }
    } else {
        crate::minecraft_skins::prepare_offline_skin_resource_pack(
            credentials,
            &instance_path,
            &content_set.game_version,
            &client_path,
        )
        .await?
    };

    let options_path = instance_path.join("options.txt");
    let options_existed = options_path.exists();

    if direct_launch.is_none()
        && (!mc_set_options.is_empty()
            || offline_skin_pack.enabled_pack_id.is_some()
            || options_existed
            || !settings.locale.is_empty()
            || !settings.default_game_language.is_empty())
    {
        let (mut options_string, input_encoding) = if options_existed {
            io::read_any_encoding_to_string(&options_path).await?
        } else {
            (String::new(), encoding_rs::UTF_8)
        };

        // UTF-16 encodings may be successfully detected and read, but we cannot encode
        // them back, and it's technically possible that the game client strongly expects
        // such encoding
        if input_encoding != input_encoding.output_encoding() {
            return Err(crate::ErrorKind::LauncherError(format!(
                "The instance options.txt file uses an unsupported encoding: {}. \
                Please either turn off instance options that need to modify this file, \
                or convert the file to an encoding that both the game and this app support, \
                such as UTF-8.",
                input_encoding.name()
            ))
            .into());
        }

        let language_options = language::game_language_options(
            &settings.default_game_language,
            &settings.locale,
            launch_release_time,
            &options_string,
            instance_path.join("saves").exists(),
        );

        if !mc_set_options.is_empty()
            || !language_options.is_empty()
            || offline_skin_pack.enabled_pack_id.is_some()
            || options_existed
        {
            for (key, value) in
                mc_set_options.iter().chain(language_options.iter())
            {
                let re =
                    Regex::new(&format!(r"(?m)^{}:.*$", regex::escape(key)))?;
                // check if the regex exists in the file
                if !re.is_match(&options_string) {
                    // The key was not found in the file, so append it
                    write!(&mut options_string, "\n{key}:{value}").unwrap();
                } else {
                    let replaced_string = re
                        .replace_all(&options_string, &format!("{key}:{value}"))
                        .to_string();
                    options_string = replaced_string;
                }
            }

            update_offline_skin_resource_pack_option(
                &mut options_string,
                offline_skin_pack,
            )?;

            io::write(&options_path, input_encoding.encode(&options_string).0)
                .await?;
        }
    }

    crate::state::instances::commands::set_instance_last_played(
        &instance.id,
        Utc::now(),
        &state.pool,
    )
    .await?;

    let _ = state
        .discord_rpc
        .set_activity(&format!("Playing {}", instance.name), true)
        .await;

    // The launcher log must land where the game and log browser read it. The
    // resolved directory is PCL's PathIndie equivalent for direct links.
    let logs_folder = state.directories.game_logs_dir(&instance_path);
    // Create Minecraft child by inserting it into the state
    // This also spawns the process and prepares the subsequent processes
    state
        .process_manager
        .insert_new_process(
            &instance.id,
            &instance.path,
            &instance.name,
            command,
            post_exit_hook,
            maximize_window,
            window_title,
            launch_preparation_timeout,
            instance_path.clone(),
            logs_folder,
            version_info.logging.is_some(),
            main_class_keep_alive,
            rpc_server,
            credentials.is_offline(),
            async |process: &ProcessMetadata, rpc_server| {
                let process_start_time = process.start_time.to_rfc3339();
                let instance_created_time = instance.created.to_rfc3339();
                let instance_modified_time = instance.modified.to_rfc3339();
                let (link_project_id, link_version_id) =
                    link_project_and_version(&context.link);
                let system_properties = [
                    ("modrinth.process.startTime", Some(&process_start_time)),
                    ("modrinth.profile.created", Some(&instance_created_time)),
                    ("modrinth.profile.icon", instance.icon_path.as_ref()),
                    ("modrinth.profile.link.project", link_project_id),
                    ("modrinth.profile.link.version", link_version_id),
                    (
                        "modrinth.profile.modified",
                        Some(&instance_modified_time),
                    ),
                    ("modrinth.profile.name", Some(&instance.name)),
                ];
                for (key, value) in system_properties {
                    let Some(value) = value else {
                        continue;
                    };
                    rpc_server
                        .call_method_2::<()>("set_system_property", key, value)
                        .await?;
                }
                rpc_server.call_method::<()>("launch").await?;
                Ok(())
            },
        )
        .await
}

#[cfg(test)]
mod freetype_launch_tests {
    use super::{
        freetype_repair_budget, freetype_repair_deadline,
        run_optional_freetype_step,
    };
    use std::time::Duration;
    use tokio::time::Instant;

    #[tokio::test(start_paused = true)]
    async fn optional_repair_leaves_time_for_normal_launch() {
        let now = Instant::now();
        let launch_deadline = now + Duration::from_secs(12);
        let budget = freetype_repair_budget("26.3", false);
        let repair_deadline =
            freetype_repair_deadline(launch_deadline, budget).unwrap();
        let result = run_optional_freetype_step::<()>(
            repair_deadline,
            "prepare libraries",
            std::future::pending(),
        )
        .await;

        assert!(result.is_none());
        assert_eq!(Instant::now() - now, Duration::from_secs(2));
        assert!(freetype_repair_deadline(launch_deadline, budget).is_none());
    }

    #[test]
    fn offline_launch_does_not_schedule_freetype_repair() {
        let budget = freetype_repair_budget("26.3", true);
        assert!(budget.is_zero());
        let launch_deadline = Instant::now() + Duration::from_secs(60);
        assert!(freetype_repair_deadline(launch_deadline, budget).is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn failed_optional_repair_returns_no_replacement() {
        let now = Instant::now();
        let repair_deadline = freetype_repair_deadline(
            now + Duration::from_secs(60),
            freetype_repair_budget("26.3", false),
        )
        .unwrap();
        assert_eq!(repair_deadline - now, Duration::from_secs(5));

        let result = run_optional_freetype_step::<()>(
            repair_deadline,
            "prepare libraries",
            async {
                Err(crate::ErrorKind::LauncherError("offline".into()).into())
            },
        )
        .await;

        assert!(result.is_none());
        assert_eq!(Instant::now(), now);
    }
}

#[cfg(test)]
#[path = "processor_failure_tests.rs"]
mod processor_failure_tests;

#[cfg(test)]
#[path = "game_argument_encoding_tests.rs"]
mod game_argument_encoding_tests;

fn update_offline_skin_resource_pack_option(
    options_string: &mut String,
    offline_skin_pack: crate::minecraft_skins::OfflineSkinPackOptions,
) -> crate::Result<()> {
    use crate::minecraft_skins::{
        OFFLINE_SKIN_PACK_LEGACY_ID, OFFLINE_SKIN_PACK_MODERN_ID,
    };

    let resource_packs = Regex::new(r"(?m)^resourcePacks:(.*)$")?;
    let existing_value = resource_packs
        .captures(options_string)
        .and_then(|captures| captures.get(1))
        .map_or("[]", |value| value.as_str().trim());
    if offline_skin_pack.enabled_pack_id.is_none()
        && !existing_value.contains(OFFLINE_SKIN_PACK_LEGACY_ID)
        && !existing_value.contains(OFFLINE_SKIN_PACK_MODERN_ID)
    {
        return Ok(());
    }
    let Ok(mut packs) = serde_json::from_str::<Vec<String>>(existing_value)
    else {
        tracing::warn!(
            "Skipping offline skin resource-pack option update because resourcePacks in options.txt is malformed"
        );
        return Ok(());
    };

    packs.retain(|pack| {
        pack != OFFLINE_SKIN_PACK_LEGACY_ID
            && pack != OFFLINE_SKIN_PACK_MODERN_ID
    });
    if let Some(pack_id) = offline_skin_pack.enabled_pack_id
        && !packs.iter().any(|pack| pack == pack_id)
    {
        if pack_id == OFFLINE_SKIN_PACK_MODERN_ID
            && !packs.iter().any(|pack| pack == "vanilla")
        {
            packs.insert(0, "vanilla".to_string());
        }
        packs.push(pack_id.to_string());
    }

    let value = serde_json::to_string(&packs)?;
    if resource_packs.is_match(options_string) {
        *options_string = resource_packs
            .replace_all(options_string, format!("resourcePacks:{value}"))
            .to_string();
    } else if options_string.is_empty() {
        write!(options_string, "resourcePacks:{value}").unwrap();
    } else {
        write!(options_string, "\nresourcePacks:{value}").unwrap();
    }

    Ok(())
}

#[cfg(test)]
#[path = "loader_resolution_tests.rs"]
mod loader_resolution_tests;

#[cfg(test)]
#[path = "processor_output_tests.rs"]
mod processor_output_tests;

#[cfg(test)]
#[path = "offline_skin_resource_pack_tests.rs"]
mod offline_skin_resource_pack_tests;

#[cfg(test)]
#[path = "linked_rule_tests.rs"]
mod linked_rule_tests;
