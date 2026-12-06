// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::model::{
    DownloadItemStatus, InstallCleanup, InstallInterruptReason,
    InstallJobEvent, InstallJobEventKind, InstallJobSnapshot, InstallJobState,
    InstallJobStatus, InstallPhaseDetails, InstallPhaseId, InstallProgress,
};
use super::store;
use crate::state::State;
use crate::state::store::Handle;
use regex::{Captures, Regex};
use std::fmt::Write as _;
use std::io::{Read, Seek, SeekFrom};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const INSTALL_SUPPORT_LOG_TAIL_BYTES: u64 = 128 * 1024;

pub async fn build_job_support_details(
    job: &store::InstallJobRecord,
    state: &State,
) -> crate::Result<String> {
    let snapshot = job.snapshot();
    let mut details = String::new();
    let title = snapshot
        .display
        .as_ref()
        .map(|display| display.title.as_str())
        .unwrap_or("Unknown");

    let _ = writeln!(details, "Install report: {title}");
    let _ =
        writeln!(details, "Result: {}", result_summary(&snapshot, &job.state));
    let _ = writeln!(details, "Job ID: {}", snapshot.job_id);
    let _ = writeln!(details, "Request: {}", json_string(&snapshot.kind));
    let _ = writeln!(details, "Status: {}", json_string(&snapshot.status));
    let _ = writeln!(details, "Current phase: {}", phase_label(snapshot.phase));
    if let Some(progress) = &snapshot.progress {
        let _ = writeln!(
            details,
            "Current progress: {}",
            progress_summary(progress)
        );
    }

    write_environment_details(&mut details);
    write_timeline(&mut details, &job.state.events);
    write_content_summary(&mut details, &snapshot);
    write_errors(&mut details, &snapshot);
    write_raw_snapshot(&mut details, &snapshot);
    write_latest_log(&mut details, state).await;

    censor_support_text(details, &state.data).await
}

fn result_summary(
    snapshot: &InstallJobSnapshot,
    state: &InstallJobState,
) -> String {
    match snapshot.status {
        InstallJobStatus::Queued => "queued".to_string(),
        InstallJobStatus::Running => {
            format!("running while {}", phase_label(snapshot.phase))
        }
        InstallJobStatus::Canceling => "canceling".to_string(),
        InstallJobStatus::WaitingForUser => "waiting for user".to_string(),
        InstallJobStatus::Succeeded => "succeeded".to_string(),
        InstallJobStatus::Canceled => snapshot
            .error
            .as_ref()
            .and_then(|error| error.phase)
            .map(|phase| format!("canceled while {}", phase_label(phase)))
            .unwrap_or_else(|| "canceled".to_string()),
        InstallJobStatus::Failed => snapshot
            .error
            .as_ref()
            .and_then(|error| {
                error.phase.map(|phase| {
                    format!(
                        "failed while {} ({})",
                        phase_label(phase),
                        error.code
                    )
                })
            })
            .unwrap_or_else(|| "failed".to_string()),
        InstallJobStatus::Interrupted => latest_interruption(&state.events)
            .map(|(reason, phase)| match reason {
                InstallInterruptReason::AppClosed => format!(
                    "interrupted because the app closed while {}",
                    phase_label(phase)
                ),
                InstallInterruptReason::Unknown => {
                    format!("interrupted while {}", phase_label(phase))
                }
            })
            .unwrap_or_else(|| "interrupted".to_string()),
    }
}

fn write_environment_details(details: &mut String) {
    let _ = writeln!(details);
    let _ = writeln!(details, "Environment");
    let _ = writeln!(details, "App version: {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(
        details,
        "OS: {}",
        sysinfo::System::long_os_version()
            .or_else(sysinfo::System::name)
            .unwrap_or_else(|| std::env::consts::OS.to_string())
    );
    let _ = writeln!(details, "OS kind: {}", std::env::consts::OS);
    let _ = writeln!(details, "OS family: {}", std::env::consts::FAMILY);
    let _ = writeln!(details, "Architecture: {}", std::env::consts::ARCH);
    if let Some(kernel_version) = sysinfo::System::kernel_version() {
        let _ = writeln!(details, "Kernel: {kernel_version}");
    }
}

fn latest_interruption(
    events: &[InstallJobEvent],
) -> Option<(InstallInterruptReason, InstallPhaseId)> {
    events.iter().rev().find_map(|event| match &event.kind {
        InstallJobEventKind::Interrupted { reason, phase } => {
            Some((*reason, *phase))
        }
        _ => None,
    })
}

fn write_timeline(details: &mut String, events: &[InstallJobEvent]) {
    let _ = writeln!(details);
    let _ = writeln!(details, "Timeline");

    let mut index = 1;
    for event in events {
        let Some(description) = timeline_event_description(event) else {
            continue;
        };
        let _ = writeln!(
            details,
            "{index}. {} {description}",
            event.at.to_rfc3339()
        );
        index += 1;
    }

    if index == 1 {
        let _ = writeln!(details, "No install events were recorded.");
    }
}

fn timeline_event_description(event: &InstallJobEvent) -> Option<String> {
    match &event.kind {
        InstallJobEventKind::JobQueued { kind } => {
            Some(format!("Queued {} install", json_string(kind)))
        }
        InstallJobEventKind::JobStarted => {
            Some("Started install job".to_string())
        }
        InstallJobEventKind::JobSucceeded { instance_id } => {
            Some(match instance_id {
                Some(instance_id) => {
                    format!("Finished install for instance {instance_id}")
                }
                None => "Finished install".to_string(),
            })
        }
        InstallJobEventKind::JobCanceled { phase } => {
            Some(format!("Canceled while {}", phase_label(*phase)))
        }
        InstallJobEventKind::WaitingForUser { reason } => {
            Some(format!("Waiting for user: {reason:?}"))
        }
        InstallJobEventKind::PhaseStarted { phase, details } => Some(format!(
            "Started {}{}",
            phase_label(*phase),
            phase_details_suffix(details)
        )),
        InstallJobEventKind::Interrupted { reason, phase } => {
            Some(match reason {
                InstallInterruptReason::AppClosed => {
                    format!("App closed while {}", phase_label(*phase))
                }
                InstallInterruptReason::Unknown => {
                    format!("Interrupted while {}", phase_label(*phase))
                }
            })
        }
        InstallJobEventKind::Failed {
            phase,
            code,
            message,
        } => Some(format!(
            "Failed while {} ({code}): {message}",
            phase_label(*phase)
        )),
        InstallJobEventKind::RollbackStarted { cleanup } => {
            Some(format!("Started rollback ({})", cleanup_summary(cleanup)))
        }
        InstallJobEventKind::RollbackCompleted => {
            Some("Rollback completed".to_string())
        }
        InstallJobEventKind::RollbackFailed { message } => {
            Some(format!("Rollback failed: {message}"))
        }
        InstallJobEventKind::ContentDownloadStarted { .. }
        | InstallJobEventKind::ContentFileQueued { .. }
        | InstallJobEventKind::ContentFileBrowserOptions { .. }
        | InstallJobEventKind::ContentFileVerificationStarted { .. }
        | InstallJobEventKind::ContentFileWritingStarted { .. }
        | InstallJobEventKind::ContentFileRecovered { .. }
        | InstallJobEventKind::ContentFileDownloadAttempt { .. }
        | InstallJobEventKind::ContentFileSkipped { .. }
        | InstallJobEventKind::ContentFileFailed { .. }
        | InstallJobEventKind::ContentFileCompleted { .. }
        | InstallJobEventKind::TargetInstanceDeleted { .. } => None,
        InstallJobEventKind::UpgradeExternalChange {
            relative_path,
            kind,
        } => Some(format!(
            "Detected external upgrade change at {relative_path} ({kind:?})"
        )),
        InstallJobEventKind::UpgradeItemSkipped {
            relative_path,
            reason,
        } => Some(format!("Skipped upgrade item {relative_path}: {reason}")),
        InstallJobEventKind::DownloadRequestStarted {
            url,
            source,
            attempt,
            max_attempts,
            ..
        } => Some(format!(
            "Requesting {url} from {source} (attempt {attempt}/{max_attempts})"
        )),
        InstallJobEventKind::DownloadRequestFinished { .. }
        | InstallJobEventKind::DownloadRequestFailed { .. } => None,
        InstallJobEventKind::DownloadMetrics {
            source,
            fallback_count,
        } => Some(format!(
            "Downloaded from {source} ({fallback_count} fallbacks)"
        )),
    }
}

fn write_content_summary(details: &mut String, snapshot: &InstallJobSnapshot) {
    let completed = snapshot
        .items
        .iter()
        .filter(|item| item.status == DownloadItemStatus::Completed)
        .map(|item| (item.name.as_str(), item.bytes_downloaded))
        .collect::<Vec<_>>();
    let skipped = snapshot
        .items
        .iter()
        .filter(|item| item.status == DownloadItemStatus::Skipped)
        .map(|item| {
            (
                item.name.as_str(),
                item.error.as_deref().unwrap_or_default(),
            )
        })
        .collect::<Vec<_>>();
    let failed = snapshot
        .items
        .iter()
        .filter(|item| item.status == DownloadItemStatus::Failed)
        .map(|item| {
            (
                item.name.as_str(),
                item.error.as_deref().unwrap_or_default(),
            )
        })
        .collect::<Vec<_>>();

    if snapshot.summary.files_total.is_none()
        && completed.is_empty()
        && skipped.is_empty()
        && failed.is_empty()
    {
        return;
    }

    let _ = writeln!(details);
    let _ = writeln!(details, "Content activity");
    if let Some(files) = snapshot.summary.files_total {
        let _ = writeln!(
            details,
            "Completed files: {} / {files}, skipped files: {}, failed files: {}",
            completed.len(),
            skipped.len(),
            failed.len()
        );
        if let Some(bytes) = snapshot.summary.bytes_total {
            let _ = writeln!(
                details,
                "Expected content size: {}",
                format_bytes(bytes)
            );
        }
    } else {
        let _ = writeln!(
            details,
            "Completed files: {}, skipped files: {}, failed files: {}",
            completed.len(),
            skipped.len(),
            failed.len()
        );
    }

    if !completed.is_empty() {
        let _ = writeln!(details);
        let _ = writeln!(details, "Recently completed files");
        for (path, bytes) in completed.iter().rev().take(20) {
            let _ = writeln!(details, "- {path} ({})", format_bytes(*bytes));
        }
        if completed.len() > 20 {
            let _ = writeln!(details, "- ... {} more", completed.len() - 20);
        }
    }

    if !skipped.is_empty() {
        let _ = writeln!(details);
        let _ = writeln!(details, "Skipped files");
        for (path, reason) in skipped.iter().rev().take(20) {
            let _ = writeln!(details, "- {path} ({reason})");
        }
        if skipped.len() > 20 {
            let _ = writeln!(details, "- ... {} more", skipped.len() - 20);
        }
    }

    if !failed.is_empty() {
        let _ = writeln!(details);
        let _ = writeln!(details, "Failed files");
        for (path, reason) in failed.iter().rev().take(20) {
            let _ = writeln!(details, "- {path} ({reason})");
        }
        if failed.len() > 20 {
            let _ = writeln!(details, "- ... {} more", failed.len() - 20);
        }
    }
}

fn write_errors(details: &mut String, snapshot: &InstallJobSnapshot) {
    if let Some(error) = &snapshot.error {
        let _ = writeln!(details);
        let _ = writeln!(details, "Failure");
        let _ = writeln!(details, "Code: {}", error.code);
        if let Some(phase) = error.phase {
            let _ = writeln!(details, "Phase: {}", phase_label(phase));
        }
        let _ = writeln!(details, "Message: {}", error.message);
        write_api_error_details(details, error);
        write_error_context(details, error);
    }

    if let Some(error) = &snapshot.rollback_error {
        let _ = writeln!(details);
        let _ = writeln!(details, "Rollback error");
        let _ = writeln!(details, "Code: {}", error.code);
        if let Some(phase) = error.phase {
            let _ = writeln!(details, "Phase: {}", phase_label(phase));
        }
        let _ = writeln!(details, "Message: {}", error.message);
        write_api_error_details(details, error);
        write_error_context(details, error);
    }
}

fn write_api_error_details(
    details: &mut String,
    error: &super::model::InstallErrorView,
) {
    let Some(api) = &error.api else {
        return;
    };

    let _ = writeln!(details, "API error: {}", api.error);
    if let Some(status) = api.status {
        let _ = writeln!(details, "HTTP status: {status}");
    }
    if api.method.is_some() || api.url.is_some() {
        let method = api.method.as_deref().unwrap_or("unknown method");
        let url = api.url.as_deref().unwrap_or("unknown URL");
        let _ = writeln!(details, "Request: {method} {url}");
    }
    if let Some(route) = &api.route {
        let _ = writeln!(details, "Route: {route}");
    }
}

fn write_error_context(
    details: &mut String,
    error: &super::model::InstallErrorView,
) {
    let Some(context) = &error.context else {
        return;
    };

    let _ = writeln!(details, "Operation: {}", context.operation);
    if let Some(source_path) = &context.source_path {
        let _ = writeln!(details, "Source path: {source_path}");
    }
    if let Some(target_path) = &context.target_path {
        let _ = writeln!(details, "Target path: {target_path}");
    }
    if let Some(file_path) = &context.file_path {
        let _ = writeln!(details, "File path: {file_path}");
    }
    if let Some(entry_path) = &context.entry_path {
        let _ = writeln!(details, "Archive entry: {entry_path}");
    }
    if !context.urls.is_empty() {
        let _ = writeln!(details, "URLs:");
        for url in &context.urls {
            let _ = writeln!(details, "- {url}");
        }
    }
    if !context.cache_types.is_empty() {
        let _ = writeln!(
            details,
            "Cache types: {}",
            context.cache_types.join(", ")
        );
    }
    if let Some(sqlite_code) = &context.sqlite_code {
        let _ = writeln!(details, "SQLite code: {sqlite_code}");
    }
    if let Some(expected_hash) = &context.expected_hash {
        let _ = writeln!(details, "Expected hash: {expected_hash}");
    }
    if let Some(expected_size) = context.expected_size {
        let _ =
            writeln!(details, "Expected size: {}", format_bytes(expected_size));
    }
    if let Some(project_id) = &context.project_id {
        let _ = writeln!(details, "Project ID: {project_id}");
    }
    if let Some(version_id) = &context.version_id {
        let _ = writeln!(details, "Version ID: {version_id}");
    }
    if let Some(minecraft_version) = &context.minecraft_version {
        let _ = writeln!(details, "Minecraft version: {minecraft_version}");
    }
    if let Some(loader) = &context.loader {
        let _ = writeln!(details, "Loader: {loader}");
    }
    if let Some(java_version) = context.java_version {
        let _ = writeln!(details, "Java version: {java_version}");
    }
    if let Some(os) = &context.os {
        let _ = writeln!(details, "OS: {os}");
    }
    if let Some(arch) = &context.arch {
        let _ = writeln!(details, "Architecture: {arch}");
    }
}

fn write_raw_snapshot(details: &mut String, snapshot: &InstallJobSnapshot) {
    let _ = writeln!(details);
    let _ = writeln!(details, "Raw snapshot");
    match serde_json::to_string_pretty(snapshot) {
        Ok(snapshot_json) => {
            let _ = writeln!(details, "{snapshot_json}");
        }
        Err(error) => {
            let _ = writeln!(details, "Unable to serialize snapshot: {error}");
        }
    }
}

async fn write_latest_log(details: &mut String, state: &State) {
    let _ = writeln!(details);
    let _ = writeln!(details, "Latest launcher log excerpt");
    match latest_launcher_log_tail(state).await {
        Ok(Some((path, output))) => {
            let _ = writeln!(details, "File: {}", path.display());
            details.push_str(&output);
        }
        Ok(None) => {
            let _ = writeln!(details, "No launcher log found.");
        }
        Err(error) => {
            let _ = writeln!(details, "Unable to read launcher log: {error}");
        }
    }
}

fn phase_label(phase: InstallPhaseId) -> &'static str {
    match phase {
        InstallPhaseId::Exporting => "exporting selected files",
        InstallPhaseId::PreparingInstance => "preparing instance",
        InstallPhaseId::CreatingBackup => "creating backup",
        InstallPhaseId::StagingContent => "staging content",
        InstallPhaseId::ResolvingPack => "resolving pack",
        InstallPhaseId::DownloadingPackFile => "downloading pack file",
        InstallPhaseId::ReadingPackManifest => "reading pack manifest",
        InstallPhaseId::DownloadingContent => "downloading content",
        InstallPhaseId::ExtractingOverrides => "extracting overrides",
        InstallPhaseId::ResolvingMinecraft => "resolving Minecraft",
        InstallPhaseId::ResolvingLoader => "resolving loader",
        InstallPhaseId::PreparingJava => "preparing Java",
        InstallPhaseId::DownloadingMinecraft => "downloading Minecraft",
        InstallPhaseId::RunningLoaderProcessors => "running loader processors",
        InstallPhaseId::ApplyingContent => "applying content",
        InstallPhaseId::UpdatingLoader => "updating loader",
        InstallPhaseId::Verifying => "verifying",
        InstallPhaseId::Finalizing => "finalizing",
        InstallPhaseId::Completed => "completed",
        InstallPhaseId::RollingBack => "rolling back",
    }
}

fn phase_details_suffix(details: &InstallPhaseDetails) -> String {
    match details {
        InstallPhaseDetails::Empty => String::new(),
        InstallPhaseDetails::Instance { name } => format!(" for {name}"),
        InstallPhaseDetails::Minecraft {
            game_version,
            loader,
        } => format!(
            " for Minecraft {game_version} with {}",
            json_string(loader)
        ),
        InstallPhaseDetails::Java {
            major_version,
            step,
        } => format!(": {} Java {major_version}", json_string(step)),
        InstallPhaseDetails::Modpack {
            project_id,
            version_id,
            title,
        } => {
            let mut value = title
                .as_ref()
                .map(|title| format!(" for {title}"))
                .unwrap_or_default();
            if let Some(project_id) = project_id {
                let _ = write!(value, " project={project_id}");
            }
            if let Some(version_id) = version_id {
                let _ = write!(value, " version={version_id}");
            }
            value
        }
        InstallPhaseDetails::Import {
            launcher_type,
            instance_folder,
        } => format!(" from {launcher_type} instance {instance_folder}"),
    }
}

fn cleanup_summary(cleanup: &InstallCleanup) -> String {
    match cleanup {
        InstallCleanup::DeleteNewInstance { instance_id } => {
            match instance_id {
                Some(instance_id) => {
                    format!("delete partially-created instance {instance_id}")
                }
                None => "delete partially-created instance".to_string(),
            }
        }
        InstallCleanup::RestoreExistingInstance { instance_id } => {
            format!("restore existing instance {instance_id}")
        }
        InstallCleanup::None => "no cleanup required".to_string(),
    }
}

fn progress_summary(progress: &InstallProgress) -> String {
    let mut value = format!("{} / {}", progress.current, progress.total);
    if let Some(secondary) = &progress.secondary {
        let _ = write!(
            value,
            " ({} / {})",
            format_bytes(secondary.current),
            format_bytes(secondary.total)
        );
    }
    value
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = UNITS[0];
    for next_unit in UNITS.iter().skip(1) {
        if value < 1024.0 {
            break;
        }
        value /= 1024.0;
        unit = next_unit;
    }

    if unit == "B" {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {unit}")
    }
}

fn json_string<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value)
        .map(|value| value.trim_matches('"').to_string())
        .unwrap_or_else(|_| "unknown".to_string())
}

async fn latest_launcher_log_tail(
    state: &State,
) -> crate::Result<Option<(PathBuf, String)>> {
    let Some(logs_dir) = state.directories.launcher_logs_dir() else {
        return Ok(None);
    };

    let entries = match std::fs::read_dir(&logs_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => return Err(error.into()),
    };

    let mut latest: Option<(PathBuf, SystemTime)> = None;
    for entry in entries {
        let entry = entry?;
        let metadata = match entry.metadata() {
            Ok(metadata) if metadata.is_file() => metadata,
            _ => continue,
        };
        let modified = metadata
            .modified()
            .or_else(|_| metadata.created())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let path = entry.path();

        match latest.as_ref() {
            Some((_, latest_modified)) if modified <= *latest_modified => {}
            _ => latest = Some((path, modified)),
        }
    }

    let Some((path, _)) = latest else {
        return Ok(None);
    };

    let output = read_file_tail(&path, INSTALL_SUPPORT_LOG_TAIL_BYTES)?;
    Ok(Some((path, output)))
}

fn read_file_tail(path: &Path, max_bytes: u64) -> crate::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))?;

    let mut buffer = Vec::with_capacity((len - start) as usize);
    file.read_to_end(&mut buffer)?;

    let mut output = String::from_utf8_lossy(&buffer).into_owned();
    if start > 0 {
        output = format!("[first {start} bytes omitted]\n{output}");
    }

    Ok(output)
}

pub(crate) async fn censor_support_text(
    text: String,
    handle: &Handle,
) -> crate::Result<String> {
    Ok(censor_ip_addresses(censor_credentials(text, handle).await?))
}

pub(crate) async fn censor_credentials(
    mut text: String,
    handle: &Handle,
) -> crate::Result<String> {
    for token in handle.accounts().tokens_for_redaction().await? {
        replace_nonempty(&mut text, &token, "{MINECRAFT_TOKEN}");
    }

    Ok(text)
}

fn replace_nonempty(text: &mut String, value: &str, replacement: &str) {
    if !value.is_empty() {
        *text = text.replace(value, replacement);
    }
}

fn censor_ip_addresses(text: String) -> String {
    let text = Regex::new(
        r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b",
    )
    .expect("valid IPv4 regex")
    .replace_all(&text, |captures: &Captures<'_>| {
        let value = &captures[0];
        match value.parse::<Ipv4Addr>() {
            Ok(_) => "...".to_string(),
            _ => value.to_string(),
        }
    })
    .into_owned();

    Regex::new(r"(?i)\b[0-9a-f:.%]{3,}\b")
        .expect("valid IPv6 candidate regex")
        .replace_all(&text, |captures: &Captures<'_>| {
            let value = &captures[0];
            if value.matches(':').count() < 2 {
                return value.to_string();
            }

            let candidate = value.split('%').next().unwrap_or(value);
            match candidate.parse::<Ipv6Addr>() {
                Ok(_) => ":::::::".to_string(),
                _ => value.to_string(),
            }
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Credentials;
    use crate::state::store::minecraft_users::{
        AccountType as StoredAccountType, MinecraftUserRecord,
    };

    #[test]
    fn repeated_completions_count_each_content_path_once() {
        let mut state = InstallJobState::new(
            super::super::model::InstallRequest::DownloadJava {
                vendor: "test".into(),
                version: 21,
            },
        );
        for _ in 0..2 {
            state.record_event(InstallJobEventKind::ContentDownloadStarted {
                files: 178,
                bytes: Some(178),
            });
            for index in 0..178 {
                state.record_event(InstallJobEventKind::ContentFileCompleted {
                    path: format!("mods/{index}.jar"),
                    bytes: 1,
                });
            }
        }
        let job = store::InstallJobRecord {
            id: uuid::Uuid::new_v4(),
            instance_id: None,
            kind: state.request.kind(),
            status: InstallJobStatus::Failed,
            state,
            created: chrono::Utc::now(),
            modified: chrono::Utc::now(),
            finished: Some(chrono::Utc::now()),
            dismissed: false,
        };
        let mut details = String::new();
        write_content_summary(&mut details, &job.snapshot());
        assert!(details.contains("Completed files: 178 / 178"), "{details}");
    }

    async fn test_pool() -> sqlx::SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!().run(&pool).await.unwrap();
        pool
    }

    fn handle_of(pool: &sqlx::SqlitePool) -> Handle {
        Handle::new(pool.clone())
    }

    async fn add_online_account(
        handle: &Handle,
        account_type: StoredAccountType,
        access_token: &str,
        refresh_token: &str,
    ) {
        handle
            .accounts()
            .set(
                &format!("{}:test", account_type.as_str()),
                &MinecraftUserRecord {
                    uuid: uuid::Uuid::new_v4().to_string(),
                    active: false,
                    username: "OnlineUser".to_string(),
                    account_type,
                    access_token: access_token.to_string(),
                    refresh_token: refresh_token.to_string(),
                    expires: 0,
                    yggdrasil_api_root: String::new(),
                    yggdrasil_server_name: String::new(),
                    yggdrasil_login: String::new(),
                    yggdrasil_client_token: String::new(),
                },
            )
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn offline_account_preserves_log_numbers() {
        let pool = test_pool().await;
        let handle = handle_of(&pool);
        Credentials::offline("OfflineUser")
            .unwrap()
            .upsert(&handle)
            .await
            .unwrap();
        let log = "2026-10-19 10:00:00 INFO Minecraft 1.20.1 loaded 100 mods; exit code 0";

        let censored =
            censor_support_text(log.to_string(), &handle).await.unwrap();

        assert_eq!(censored, log);
    }

    #[tokio::test]
    async fn mixed_accounts_censor_online_tokens_and_preserve_numbers() {
        let _host = crate::state::store::secrets::testing::without_store();
        let pool = test_pool().await;
        let handle = handle_of(&pool);
        Credentials::offline("OfflineUser")
            .unwrap()
            .upsert(&handle)
            .await
            .unwrap();
        add_online_account(
            &handle,
            StoredAccountType::Microsoft,
            "ms-access",
            "ms-refresh",
        )
        .await;
        add_online_account(
            &handle,
            StoredAccountType::Yggdrasil,
            "ygg-access",
            "ygg-refresh",
        )
        .await;
        let log = "Minecraft 1.20.1; exit code 0; ms-access ms-refresh ygg-access ygg-refresh";

        let censored =
            censor_support_text(log.to_string(), &handle).await.unwrap();

        assert_eq!(
            censored,
            "Minecraft 1.20.1; exit code 0; {MINECRAFT_TOKEN} {MINECRAFT_TOKEN} {MINECRAFT_TOKEN} {MINECRAFT_TOKEN}"
        );
    }

    #[tokio::test]
    async fn empty_online_tokens_preserve_log_text() {
        let pool = test_pool().await;
        let handle = handle_of(&pool);
        add_online_account(&handle, StoredAccountType::Microsoft, "", "").await;
        let log = "Minecraft 1.20.1; exit code 0";

        let censored =
            censor_support_text(log.to_string(), &handle).await.unwrap();

        assert_eq!(censored, log);
    }

    #[tokio::test]
    async fn externalized_online_tokens_are_censored() {
        let host = crate::state::store::secrets::testing::with_store();
        let pool = test_pool().await;
        let handle = handle_of(&pool);
        add_online_account(
            &handle,
            StoredAccountType::Microsoft,
            "ms-access",
            "ms-refresh",
        )
        .await;
        add_online_account(
            &handle,
            StoredAccountType::Yggdrasil,
            "ygg-access",
            "ygg-refresh",
        )
        .await;
        assert_eq!(host.store().unwrap().keys().len(), 4);

        let censored = censor_support_text(
            "ms-access ms-refresh ygg-access ygg-refresh".to_string(),
            &handle,
        )
        .await
        .unwrap();

        assert_eq!(
            censored,
            "{MINECRAFT_TOKEN} {MINECRAFT_TOKEN} {MINECRAFT_TOKEN} {MINECRAFT_TOKEN}"
        );
    }

    #[tokio::test]
    async fn yggdrasil_client_tokens_are_censored_in_logs_and_reports() {
        for externalized in [false, true] {
            let host = if externalized {
                crate::state::store::secrets::testing::with_store()
            } else {
                crate::state::store::secrets::testing::without_store()
            };
            let pool = test_pool().await;
            let handle = handle_of(&pool);
            handle
                .accounts()
                .set(
                    &"yggdrasil:test".to_string(),
                    &MinecraftUserRecord {
                        uuid: uuid::Uuid::new_v4().to_string(),
                        active: false,
                        username: "OnlineUser".to_string(),
                        account_type: StoredAccountType::Yggdrasil,
                        access_token: "ygg-access".to_string(),
                        refresh_token: "ygg-refresh".to_string(),
                        expires: 0,
                        yggdrasil_api_root: String::new(),
                        yggdrasil_server_name: String::new(),
                        yggdrasil_login: String::new(),
                        yggdrasil_client_token: "ygg-client-secret".to_string(),
                    },
                )
                .await
                .unwrap();
            if let Some(store) = host.store() {
                assert_eq!(store.keys().len(), 3);
            }
            let report = serde_json::json!({
                "accessToken": "ygg-access",
                "refreshToken": "ygg-refresh",
                "clientToken": "ygg-client-secret",
                "ip": "192.0.2.1",
            });
            let censored = censor_credentials(report.to_string(), &handle)
                .await
                .unwrap();
            let censored: serde_json::Value =
                serde_json::from_str(&censored).unwrap();
            for key in ["accessToken", "refreshToken", "clientToken"] {
                assert_eq!(censored[key], "{MINECRAFT_TOKEN}");
            }
            assert_eq!(censored["ip"], "192.0.2.1");

            let log = censor_support_text(
                "ygg-access ygg-refresh ygg-client-secret 192.0.2.1"
                    .to_string(),
                &handle,
            )
            .await
            .unwrap();
            assert_eq!(
                log,
                "{MINECRAFT_TOKEN} {MINECRAFT_TOKEN} {MINECRAFT_TOKEN} ..."
            );
        }
    }

    /// A credential store that stops answering fails the report instead of
    /// letting its secrets through: an emptied secret is one this code no longer
    /// knows how to hide.
    #[tokio::test]
    async fn an_unreadable_credential_store_fails_the_report() {
        let pool = test_pool().await;
        let handle = handle_of(&pool);
        {
            let _host = crate::state::store::secrets::testing::with_store();
            add_online_account(
                &handle,
                StoredAccountType::Microsoft,
                "ms-access",
                "ms-refresh",
            )
            .await;
        }
        let _locked = crate::state::store::secrets::testing::without_store();

        let error =
            censor_support_text("ms-access ms-refresh".to_string(), &handle)
                .await
                .unwrap_err();

        assert!(matches!(
            error.raw.as_ref(),
            crate::ErrorKind::OtherError(message)
                if message == "The credential store is not answering; the account cannot be read right now"
        ));
    }

    #[tokio::test]
    async fn network_report_preserves_ips_while_censoring_credentials() {
        let pool = test_pool().await;
        let handle = handle_of(&pool);
        add_online_account(
            &handle,
            StoredAccountType::Microsoft,
            "ms-access",
            "ms-refresh",
        )
        .await;
        add_online_account(
            &handle,
            StoredAccountType::Yggdrasil,
            "ygg-access",
            "ygg-refresh",
        )
        .await;
        let report = serde_json::json!({
            "resolved_ips": ["192.0.2.1", "2001:db8::1"],
            "peer_ip": "2001:db8::2",
            "details": "ms-access ms-refresh ygg-access ygg-refresh",
        });

        let censored = censor_credentials(report.to_string(), &handle)
            .await
            .unwrap();
        let censored: serde_json::Value =
            serde_json::from_str(&censored).unwrap();

        assert_eq!(censored["resolved_ips"], report["resolved_ips"]);
        assert_eq!(censored["peer_ip"], report["peer_ip"]);
        assert_eq!(
            censored["details"],
            "{MINECRAFT_TOKEN} {MINECRAFT_TOKEN} {MINECRAFT_TOKEN} {MINECRAFT_TOKEN}"
        );

        let log = censor_support_text(report.to_string(), &handle)
            .await
            .unwrap();
        assert!(!log.contains("192.0.2.1"));
        assert!(!log.contains("2001:db8::1"));
        assert!(!log.contains("2001:db8::2"));
        assert!(!log.contains("ms-access"));
        assert!(!log.contains("modrinth-session"));
    }
}
