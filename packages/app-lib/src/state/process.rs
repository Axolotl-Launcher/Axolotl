// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use crate::event::emit::{emit_instance, emit_process};
use crate::event::{InstancePayloadType, ProcessPayloadType};
#[cfg(feature = "tauri")]
use crate::event::{LogEvent, LogPayload};
use crate::scheduler::l0::queue::{Delivery, L0Queue, L0QueueReceiver, Posted};
use crate::scheduler::l0::quiesce::QuiesceToken;
use crate::state::store::Collection as _;
use crate::state::user_state::joins::{JoinLog, JoinLogEntry, JoinLogKey};
use crate::util::io::IOError;
use crate::util::rpc::RpcServer;
use chrono::{DateTime, Duration, NaiveDateTime, TimeZone, Utc};
use dashmap::DashMap;
use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};
use serde::Deserialize;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt::Debug;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::ExitStatus;
use std::sync::{
    Arc, LazyLock,
    atomic::{AtomicU64, Ordering},
};
use std::task::{Context, Poll};
use std::time::Instant;
#[cfg(feature = "tauri")]
use tauri::Emitter;
use tempfile::TempDir;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, BufReader, ReadBuf};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};
use uuid::Uuid;

const LAUNCHER_LOG_PATH: &str = "launcher_log.txt";
const LOG_BUFFER_CAPACITY: usize = 10_000;
const LOG_BUFFER_BYTE_CAPACITY: usize = 4 * 1024 * 1024;
const MAX_LIVE_LOG_LINE_BYTES: usize = 64 * 1024;
const MAX_PERSISTED_LOG_LINE_BYTES: usize = 256 * 1024;
const LOG_TRUNCATION_MARKER: &str = " … [log output truncated by Axolotl] … ";
const PROCESS_INITIALIZATION_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(15);

enum ProcessOutputReader {
    Stdout(ChildStdout),
    Stderr(ChildStderr),
}

impl AsyncRead for ProcessOutputReader {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Stdout(reader) => Pin::new(reader).poll_read(cx, buffer),
            Self::Stderr(reader) => Pin::new(reader).poll_read(cx, buffer),
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct CrashReportSnapshot {
    readable: bool,
    files: BTreeMap<String, (u64, Option<std::time::SystemTime>)>,
}

async fn snapshot_crash_reports(path: &Path) -> CrashReportSnapshot {
    let mut snapshot = CrashReportSnapshot {
        readable: true,
        files: BTreeMap::new(),
    };
    let mut entries = match tokio::fs::read_dir(path).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return snapshot;
        }
        Err(error) => {
            tracing::warn!(
                "Failed to read crash reports directory {}: {error}",
                path.display()
            );
            snapshot.readable = false;
            return snapshot;
        }
    };
    loop {
        let entry = match entries.next_entry().await {
            Ok(Some(entry)) => entry,
            Ok(None) => break,
            Err(error) => {
                tracing::warn!(
                    "Failed to scan crash reports directory {}: {error}",
                    path.display()
                );
                snapshot.readable = false;
                break;
            }
        };
        let metadata = match entry.metadata().await {
            Ok(metadata) if metadata.is_file() => metadata,
            Ok(_) => continue,
            Err(_) => {
                snapshot.readable = false;
                continue;
            }
        };
        snapshot.files.insert(
            entry.file_name().to_string_lossy().to_string(),
            (metadata.len(), metadata.modified().ok()),
        );
    }
    snapshot
}

fn crash_reports_changed(
    before: &CrashReportSnapshot,
    after: &CrashReportSnapshot,
) -> bool {
    !before.readable || !after.readable || before.files != after.files
}

async fn record_post_upgrade_launch_best_effort(
    instance_id: &str,
    clean: bool,
) {
    let Ok(state) = crate::State::get().await else {
        return;
    };
    if let Err(error) =
        crate::state::instances::commands::record_instance_post_upgrade_launch(
            instance_id,
            clean,
            &state.pool,
        )
        .await
    {
        tracing::warn!(
            "Failed to update post-upgrade launch state for {instance_id}: {error}"
        );
    }
}

struct LogRingBuffer {
    lines: VecDeque<Arc<str>>,
    occurrences: HashMap<Arc<str>, usize>,
    byte_len: usize,
    epoch: u64,
    sequence: u64,
}

static NEXT_LOG_EPOCH: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct LogCursor {
    pub epoch: u64,
    pub sequence: u64,
}

#[derive(Debug, Serialize)]
pub struct LogDelta {
    pub cursor: LogCursor,
    pub reset: bool,
    pub lines: Vec<String>,
}

impl LogRingBuffer {
    fn new() -> Self {
        Self {
            lines: VecDeque::new(),
            occurrences: HashMap::new(),
            byte_len: 0,
            epoch: NEXT_LOG_EPOCH.fetch_add(1, Ordering::Relaxed),
            sequence: 0,
        }
    }

    fn push(&mut self, line: String) {
        let line_len = line.len();
        while self.lines.len() >= LOG_BUFFER_CAPACITY
            || self.byte_len.saturating_add(line_len) > LOG_BUFFER_BYTE_CAPACITY
        {
            let Some(removed) = self.lines.pop_front() else {
                break;
            };
            self.byte_len = self.byte_len.saturating_sub(removed.len());
            if let Some(count) = self.occurrences.get_mut(&removed) {
                *count -= 1;
                if *count == 0 {
                    self.occurrences.remove(&removed);
                }
            }
        }
        self.byte_len += line_len;
        let line: Arc<str> = line.into();
        *self.occurrences.entry(line.clone()).or_default() += 1;
        self.lines.push_back(line);
        self.sequence += 1;
    }

    fn get_all(&self) -> Vec<String> {
        self.lines.iter().map(|line| line.to_string()).collect()
    }

    fn delta(&self, cursor: Option<LogCursor>) -> LogDelta {
        let first_sequence = self.sequence - self.lines.len() as u64;
        let reset = cursor.is_none_or(|cursor| {
            cursor.epoch != self.epoch
                || cursor.sequence < first_sequence
                || cursor.sequence > self.sequence
        });
        let skip = if reset {
            0
        } else {
            (cursor.unwrap().sequence - first_sequence) as usize
        };
        LogDelta {
            cursor: LogCursor {
                epoch: self.epoch,
                sequence: self.sequence,
            },
            reset,
            lines: self
                .lines
                .iter()
                .skip(skip)
                .map(|line| line.to_string())
                .collect(),
        }
    }

    fn clear(&mut self) {
        self.lines.clear();
        self.occurrences.clear();
        self.byte_len = 0;
        self.epoch = NEXT_LOG_EPOCH.fetch_add(1, Ordering::Relaxed);
        self.sequence = 0;
    }
}

static LOG_BUFFERS: LazyLock<DashMap<String, LogRingBuffer>> =
    LazyLock::new(DashMap::new);

pub fn push_log_line(instance_id: &str, line: String) {
    let line = truncate_live_log_text(&line);
    LOG_BUFFERS
        .entry(instance_id.to_string())
        .or_insert_with(LogRingBuffer::new)
        .push(line);
}

fn truncate_live_log_text(value: &str) -> String {
    if value.len() <= MAX_LIVE_LOG_LINE_BYTES {
        return value.to_string();
    }

    let retained_bytes =
        MAX_LIVE_LOG_LINE_BYTES.saturating_sub(LOG_TRUNCATION_MARKER.len());
    let prefix_end = char_boundary_before(value, retained_bytes / 2);
    let suffix_start = char_boundary_after(
        value,
        value.len().saturating_sub(retained_bytes - prefix_end),
    );
    format!(
        "{}{}{}",
        &value[..prefix_end],
        LOG_TRUNCATION_MARKER,
        &value[suffix_start..]
    )
}

fn char_boundary_before(value: &str, mut index: usize) -> usize {
    index = index.min(value.len());
    while index > 0 && !value.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn char_boundary_after(value: &str, mut index: usize) -> usize {
    index = index.min(value.len());
    while index < value.len() && !value.is_char_boundary(index) {
        index += 1;
    }
    index
}

fn append_bounded_log4j_content(buffer: &mut String, text: &str) {
    let retained_bytes = MAX_PERSISTED_LOG_LINE_BYTES
        .saturating_sub(LOG_TRUNCATION_MARKER.len());
    if buffer.len() >= retained_bytes {
        if !buffer.ends_with(LOG_TRUNCATION_MARKER) {
            buffer.push_str(LOG_TRUNCATION_MARKER);
        }
        return;
    }

    let available = retained_bytes.saturating_sub(buffer.len());
    if text.len() <= available {
        buffer.push_str(text);
        return;
    }

    let end = char_boundary_before(text, available);
    buffer.push_str(&text[..end]);
    buffer.push_str(LOG_TRUNCATION_MARKER);
}

pub fn get_log_buffer(instance_id: &str) -> Vec<String> {
    LOG_BUFFERS
        .get(instance_id)
        .map(|buf| buf.get_all())
        .unwrap_or_default()
}

pub fn clear_log_buffer(instance_id: &str) {
    if let Some(mut buf) = LOG_BUFFERS.get_mut(instance_id) {
        buf.clear();
    }
}

pub fn log_buffer_contains(instance_id: &str, line: &str) -> bool {
    LOG_BUFFERS
        .get(instance_id)
        .is_some_and(|buffer| buffer.occurrences.contains_key(line))
}

pub fn get_log_delta(instance_id: &str, cursor: Option<LogCursor>) -> LogDelta {
    LOG_BUFFERS
        .entry(instance_id.to_string())
        .or_insert_with(LogRingBuffer::new)
        .delta(cursor)
}

pub fn remove_log_buffer(instance_id: &str) {
    LOG_BUFFERS.remove(instance_id);
}

/// Drops buffered logs for every instance or dedicated server that no longer
/// has a running process.
pub(crate) fn remove_inactive_log_buffers(active_log_ids: &[String]) {
    let active: std::collections::HashSet<&str> =
        active_log_ids.iter().map(String::as_str).collect();
    LOG_BUFFERS.retain(|log_id, _| active.contains(log_id.as_str()));
}

pub struct ProcessManager {
    processes: DashMap<Uuid, Process>,
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            processes: DashMap::new(),
        }
    }

    pub fn has_instance_process(&self, instance_id: &str) -> bool {
        self.processes
            .iter()
            .any(|entry| entry.value().metadata.instance_id == instance_id)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_new_process(
        &self,
        instance_id: &str,
        instance_path: &str,
        instance_name: &str,
        mut mc_command: Command,
        post_exit_command: Option<String>,
        maximize_window: bool,
        window_title: Option<String>,
        launch_preparation_timeout: u64,
        game_dir: PathBuf,
        logs_folder: PathBuf,
        xml_logging: bool,
        main_class_keep_alive: TempDir,
        rpc_server: RpcServer,
        offline_account: bool,
        post_process_init: impl AsyncFnOnce(
            &ProcessMetadata,
            &RpcServer,
        ) -> crate::Result<()>,
    ) -> crate::Result<ProcessMetadata> {
        mc_command.stdout(std::process::Stdio::piped());
        mc_command.stderr(std::process::Stdio::piped());
        mc_command.stdin(std::process::Stdio::piped());
        mc_command.kill_on_drop(true);

        let eligibility = if offline_account {
            Some(crate::anti_piracy::offline_action_guard().await?)
        } else {
            None
        };
        let mut mc_proc = mc_command.spawn().map_err(IOError::from)?;
        drop(eligibility);

        let stdout = mc_proc.stdout.take();
        let stderr = mc_proc.stderr.take();

        let mut process = Process {
            metadata: ProcessMetadata {
                uuid: Uuid::new_v4(),
                pid: mc_proc.id().unwrap_or_default(),
                maximize_window,
                window_title,
                start_time: Utc::now(),
                instance_id: instance_id.to_string(),
                instance_path: instance_path.to_string(),
                instance_name: instance_name.to_string(),
            },
            child: mc_proc,
            exit_status: tokio::sync::watch::channel(None).0,
            manually_killed: false,
            output_tasks: Vec::new(),
            rpc_server,
            _main_class_keep_alive: main_class_keep_alive,
        };

        let metadata = process.metadata.clone();

        if !logs_folder.exists() {
            tokio::fs::create_dir_all(&logs_folder)
                .await
                .map_err(|e| IOError::with_path(e, &logs_folder))?;
        }

        let log_path = logs_folder.join(LAUNCHER_LOG_PATH);

        clear_log_buffer(instance_id);

        {
            let mut log_file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&log_path)
                .map_err(|e| IOError::with_path(e, &log_path))?;

            // Initialize with timestamp header
            let now = chrono::Local::now();
            writeln!(
                log_file,
                "# Minecraft launcher log started at {}",
                now.format("%Y-%m-%d %H:%M:%S")
            )
            .map_err(|e| IOError::with_path(e, &log_path))?;
            writeln!(log_file, "# Instance: {instance_path} \n")
                .map_err(|e| IOError::with_path(e, &log_path))?;
            writeln!(log_file).map_err(|e| IOError::with_path(e, &log_path))?;
        }

        if let Some(stdout) = stdout {
            let log_path_clone = log_path.clone();

            let instance_id = metadata.instance_id.clone();
            let instance_path = metadata.instance_path.clone();
            let instance_name = metadata.instance_name.clone();
            let process_id = metadata.uuid.to_string();
            process.output_tasks.push(tokio::spawn(async move {
                Process::process_output(
                    &instance_id,
                    &instance_path,
                    &instance_name,
                    &process_id,
                    ProcessOutputReader::Stdout(stdout),
                    log_path_clone,
                    xml_logging,
                )
                .await;
            }));
        }

        if let Some(stderr) = stderr {
            let log_path_clone = log_path.clone();

            let instance_id = metadata.instance_id.clone();
            let instance_path = metadata.instance_path.clone();
            let instance_name = metadata.instance_name.clone();
            let process_id = metadata.uuid.to_string();
            process.output_tasks.push(tokio::spawn(async move {
                Process::process_output(
                    &instance_id,
                    &instance_path,
                    &instance_name,
                    &process_id,
                    ProcessOutputReader::Stderr(stderr),
                    log_path_clone,
                    xml_logging,
                )
                .await;
            }));
        }

        let initialization_result = {
            let initialization_metadata = process.metadata.clone();
            let initialization_rpc = process.rpc_server.clone();
            let initialization = post_process_init(
                &initialization_metadata,
                &initialization_rpc,
            );
            tokio::pin!(initialization);
            tokio::select! {
                result = &mut initialization => result,
                exit_status = process.child.wait() => {
                    let exit_status = exit_status.map_err(IOError::from)?;
                    for output_task in process.output_tasks.drain(..) {
                        if let Err(error) = output_task.await {
                            tracing::warn!(%error, "Minecraft output task failed");
                        }
                    }
                    let _ = Process::append_to_log_file(
                        &log_path,
                        &format!("\n# Process exited with status: {exit_status}\n"),
                    );
                    record_post_upgrade_launch_best_effort(instance_id, false).await;
                    return Err(crate::ErrorKind::LauncherError(format!(
                        "Minecraft exited before launcher initialization completed ({exit_status}). Check the selected Java version, wrapper command, and launcher log.",
                    ))
                    .as_error());
                }
                _ = tokio::time::sleep(PROCESS_INITIALIZATION_TIMEOUT) => {
                    let _ = process.child.kill().await;
                    record_post_upgrade_launch_best_effort(instance_id, false).await;
                    return Err(crate::ErrorKind::LauncherError(
                        "Minecraft launcher initialization did not respond within 15 seconds. Check the selected Java version and wrapper command."
                            .to_string(),
                    )
                    .as_error());
                }
            }
        };
        if let Err(error) = initialization_result {
            tracing::error!("Failed to run post-process init: {error}");
            let _ = process.child.kill().await;
            record_post_upgrade_launch_best_effort(instance_id, false).await;
            return Err(error);
        }

        let crash_reports_before = match crate::State::get().await {
            Ok(state) => Some(
                snapshot_crash_reports(
                    &state.directories.game_crash_reports_dir(&game_dir),
                )
                .await,
            ),
            Err(error) => {
                tracing::warn!(
                    "Failed to snapshot crash reports before launch: {error}"
                );
                None
            }
        };

        self.processes.insert(process.metadata.uuid, process);

        let (events, reactions) =
            L0Queue::channel(PROCESS_TICK_CAPACITY, PROCESS_EVENT_CAPACITY);
        tokio::spawn(Process::react_to_process(
            instance_id.to_string(),
            instance_path.to_string(),
            game_dir,
            logs_folder,
            post_exit_command,
            metadata.uuid,
            metadata.pid,
            crash_reports_before,
            reactions,
        ));
        let state = crate::State::get().await?;
        crate::scheduler::l0::spawn(Process::detect_process_exit(
            state,
            metadata.uuid,
            events,
            crate::scheduler::l0::quiesce_token(),
        ));

        emit_process(
            instance_id,
            metadata.uuid,
            metadata.pid,
            metadata.maximize_window,
            metadata.window_title.clone(),
            Some(launch_preparation_timeout),
            ProcessPayloadType::Launched,
            "Launched Minecraft",
            None,
        )
        .await?;

        Ok(metadata)
    }

    pub fn get(&self, id: Uuid) -> Option<ProcessMetadata> {
        self.processes.get(&id).map(|x| x.metadata.clone())
    }

    pub fn get_rpc(&self, id: Uuid) -> Option<RpcServer> {
        self.processes.get(&id).map(|x| x.rpc_server.clone())
    }

    pub fn get_all(&self) -> Vec<ProcessMetadata> {
        self.processes
            .iter()
            .map(|x| x.value().metadata.clone())
            .collect()
    }

    pub fn try_wait(
        &self,
        id: Uuid,
    ) -> crate::Result<Option<Option<ExitStatus>>> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            match process.child.try_wait() {
                Ok(status) => {
                    if let Some(status) = status {
                        process.exit_status.send_replace(Some(Ok(status)));
                    }
                    Ok(Some(status))
                }
                Err(error) => {
                    process
                        .exit_status
                        .send_replace(Some(Err(error.to_string())));
                    Err(error.into())
                }
            }
        } else {
            Ok(None)
        }
    }

    pub async fn wait_for(&self, id: Uuid) -> crate::Result<()> {
        let Some(mut exit_status) = self
            .processes
            .get(&id)
            .map(|process| process.exit_status.subscribe())
        else {
            return Ok(());
        };
        loop {
            let result = exit_status.borrow_and_update().clone();
            if let Some(result) = result {
                return result.map(|_| ()).map_err(|error| {
                    crate::ErrorKind::LauncherError(error).into()
                });
            }
            if exit_status.changed().await.is_err() {
                return Ok(());
            }
        }
    }

    pub async fn kill(&self, id: Uuid) -> crate::Result<()> {
        {
            if let Some(mut process) = self.processes.get_mut(&id) {
                process.child.start_kill()?;
                process.manually_killed = true;
            }
        }
        self.wait_for(id).await
    }

    fn remove(&self, id: Uuid) -> Option<Process> {
        self.processes.remove(&id).map(|(_, process)| process)
    }

    fn was_manually_killed(&self, id: Uuid) -> bool {
        self.processes
            .get(&id)
            .is_some_and(|process| process.manually_killed)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ProcessMetadata {
    pub uuid: Uuid,
    pub pid: u32,
    pub maximize_window: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_title: Option<String>,
    pub instance_id: String,
    pub instance_path: String,
    pub instance_name: String,
    pub start_time: DateTime<Utc>,
}

#[derive(Debug)]
struct Process {
    metadata: ProcessMetadata,
    child: Child,
    exit_status: tokio::sync::watch::Sender<Option<Result<ExitStatus, String>>>,
    manually_killed: bool,
    output_tasks: Vec<tokio::task::JoinHandle<()>>,
    _main_class_keep_alive: TempDir,
    rpc_server: RpcServer,
}

#[derive(Debug, Default, Serialize, Clone)]
pub struct Log4jEvent {
    pub timestamp_millis: Option<i64>,
    pub logger_name: Option<String>,
    pub level: Option<String>,
    pub thread_name: Option<String>,
    pub message: Option<String>,
    pub throwable: Option<String>,
}

impl Process {
    async fn read_bounded_output_line<R>(
        reader: &mut R,
    ) -> std::io::Result<Option<String>>
    where
        R: AsyncBufRead + Unpin,
    {
        let mut line = Vec::new();
        let mut saw_bytes = false;
        let mut truncated = false;

        loop {
            let (consumed, reached_line_end) = {
                let available = reader.fill_buf().await?;
                if available.is_empty() {
                    if !saw_bytes {
                        return Ok(None);
                    }
                    break;
                }

                saw_bytes = true;
                let consumed = available
                    .iter()
                    .position(|byte| *byte == b'\n')
                    .map_or(available.len(), |index| index + 1);
                let maximum_content_bytes = MAX_PERSISTED_LOG_LINE_BYTES
                    .saturating_sub(LOG_TRUNCATION_MARKER.len() + 1);
                let remaining =
                    maximum_content_bytes.saturating_sub(line.len());
                let copied = remaining.min(consumed);
                line.extend_from_slice(&available[..copied]);
                truncated |= copied < consumed;
                (consumed, available[consumed - 1] == b'\n')
            };
            reader.consume(consumed);
            if reached_line_end {
                break;
            }
        }

        if truncated {
            while matches!(line.last(), Some(b'\r' | b'\n')) {
                line.pop();
            }
            line.extend_from_slice(LOG_TRUNCATION_MARKER.as_bytes());
            line.push(b'\n');
        }

        Ok(Some(String::from_utf8_lossy(&line).into_owned()))
    }

    async fn process_output(
        instance_id: &str,
        _instance_path: &str,
        instance_name: &str,
        process_id: &str,
        reader: ProcessOutputReader,
        log_path: PathBuf,
        xml_logging: bool,
    ) {
        let mut buf_reader = BufReader::new(reader);

        if xml_logging {
            let mut reader = Reader::from_reader(buf_reader);
            reader.config_mut().enable_all_checks(false);

            let mut buf = Vec::new();
            let mut current_event = Log4jEvent::default();
            let mut in_event = false;
            let mut in_message = false;
            let mut in_throwable = false;
            let mut current_content = String::new();

            loop {
                match reader.read_event_into_async(&mut buf).await {
                    Err(e) => {
                        tracing::error!(
                            "Error at position {}: {:?}",
                            reader.buffer_position(),
                            e
                        );
                        break;
                    }
                    // exits the loop when reaching end of file
                    Ok(Event::Eof) => break,

                    Ok(Event::Start(e)) => {
                        match e.name().as_ref() {
                            b"log4j:Event" => {
                                // Reset for new event
                                current_event = Log4jEvent::default();
                                in_event = true;

                                // Extract attributes
                                for attr in e.attributes().flatten() {
                                    let key = String::from_utf8_lossy(
                                        attr.key.into_inner(),
                                    )
                                    .to_string();
                                    let value =
                                        String::from_utf8_lossy(&attr.value)
                                            .to_string();

                                    match key.as_str() {
                                        "logger" => {
                                            current_event.logger_name =
                                                Some(value)
                                        }
                                        "level" => {
                                            current_event.level = Some(value)
                                        }
                                        "thread" => {
                                            current_event.thread_name =
                                                Some(value)
                                        }
                                        "timestamp" => {
                                            current_event.timestamp_millis =
                                                value.parse::<i64>().ok()
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            b"log4j:Message" => {
                                in_message = true;
                                current_content = String::new();
                            }
                            b"log4j:Throwable" => {
                                in_throwable = true;
                                current_content = String::new();
                            }
                            _ => {}
                        }
                    }
                    Ok(Event::End(e)) => {
                        match e.name().as_ref() {
                            b"log4j:Message" => {
                                in_message = false;
                                current_event.message =
                                    Some(current_content.clone());
                            }
                            b"log4j:Throwable" => {
                                in_throwable = false;
                                current_event.throwable =
                                    if current_content.is_empty() {
                                        None
                                    } else {
                                        Some(current_content.clone())
                                    };

                                // Write log entry + throwable to file
                                if let Some(formatted_log) =
                                    Self::format_log4j_entry(&current_event)
                                {
                                    if let Err(e) = Process::append_to_log_file(
                                        &log_path,
                                        &formatted_log,
                                    ) {
                                        tracing::error!(
                                            "Failed to write to log file: {}",
                                            e
                                        );
                                    }

                                    if let Some(ref throwable) =
                                        current_event.throwable
                                        && let Err(e) =
                                            Process::append_to_log_file(
                                                &log_path, throwable,
                                            )
                                    {
                                        tracing::error!(
                                            "Failed to write throwable to log file: {}",
                                            e
                                        );
                                    }
                                }

                                Self::emit_log4j_event(
                                    instance_id,
                                    &current_event,
                                );
                            }
                            b"log4j:Event" => {
                                in_event = false;
                                // If no throwable was present, write the log entry at the end of the event
                                if current_event.message.is_some()
                                    && current_event.throwable.is_none()
                                {
                                    if let Some(formatted_log) =
                                        Self::format_log4j_entry(&current_event)
                                        && let Err(e) =
                                            Process::append_to_log_file(
                                                &log_path,
                                                &formatted_log,
                                            )
                                    {
                                        tracing::error!(
                                            "Failed to write to log file: {}",
                                            e
                                        );
                                    }

                                    if let Some(timestamp_millis) =
                                        current_event.timestamp_millis
                                    {
                                        let timestamp =
                                            timestamp_millis.to_string();
                                        let message = current_event
                                            .message
                                            .as_deref()
                                            .unwrap_or("")
                                            .trim();
                                        crate::api::multiplayer::observe_minecraft_log(
                                        instance_id,
                                        instance_name,
                                        process_id,
                                        message,
                                    )
                                    .await;
                                        if let Err(e) = Self::maybe_handle_server_join_logging(
                                            instance_id,
                                            &timestamp,
                                            message,
                                        ).await {
                                            tracing::error!("Failed to handle server join logging: {e}");
                                        }
                                    }

                                    Self::emit_log4j_event(
                                        instance_id,
                                        &current_event,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                    Ok(Event::Text(mut e)) => {
                        if in_message || in_throwable {
                            if let Ok(text) =
                                e.xml_content(XmlVersion::Explicit1_1)
                            {
                                append_bounded_log4j_content(
                                    &mut current_content,
                                    &text,
                                );
                            }
                        } else if !in_event
                            && !e.inplace_trim_end()
                            && !e.inplace_trim_start()
                            && let Ok(text) =
                                e.xml_content(XmlVersion::Explicit1_1)
                        {
                            if let Err(e) = Process::append_to_log_file(
                                &log_path,
                                &format!("{text}\n"),
                            ) {
                                tracing::error!(
                                    "Failed to write to log file: {}",
                                    e
                                );
                            }
                            Self::emit_legacy_log(instance_id, &text);
                        }
                    }
                    Ok(Event::CData(e)) => {
                        if (in_message || in_throwable)
                            && let Ok(text) =
                                e.xml_content(XmlVersion::Explicit1_1)
                        {
                            append_bounded_log4j_content(
                                &mut current_content,
                                &text,
                            );
                        }
                    }
                    _ => (),
                }

                buf.clear();
            }
        } else {
            while let Ok(Some(line)) =
                Self::read_bounded_output_line(&mut buf_reader).await
            {
                if !line.is_empty() {
                    if let Err(e) = Self::append_to_log_file(&log_path, &line) {
                        tracing::warn!("Failed to write to log file: {}", e);
                    }
                    Self::emit_legacy_log(instance_id, line.trim_ascii_end());
                    crate::api::multiplayer::observe_minecraft_log(
                        instance_id,
                        instance_name,
                        process_id,
                        line.trim_ascii_end(),
                    )
                    .await;
                    if let Err(e) = Self::maybe_handle_old_server_join_logging(
                        instance_id,
                        line.trim_ascii_end(),
                    )
                    .await
                    {
                        tracing::error!(
                            "Failed to handle old server join logging: {e}"
                        );
                    }
                }
            }
        }
    }

    fn format_timestamp(timestamp_millis: Option<i64>) -> String {
        if let Some(timestamp_val) = timestamp_millis {
            let datetime_utc = if timestamp_val > i32::MAX as i64 {
                let secs = timestamp_val / 1000;
                let nsecs = ((timestamp_val % 1000) * 1_000_000) as u32;

                chrono::DateTime::<Utc>::from_timestamp(secs, nsecs)
                    .unwrap_or_default()
            } else {
                chrono::DateTime::<Utc>::from_timestamp_secs(timestamp_val)
                    .unwrap_or_default()
            };

            let datetime_local = datetime_utc.with_timezone(&chrono::Local);
            format!("[{}]", datetime_local.format("%H:%M:%S"))
        } else {
            "[??:??:??]".to_string()
        }
    }

    fn format_log4j_entry(event: &Log4jEvent) -> Option<String> {
        let message = event.message.as_ref()?;
        let thread = event.thread_name.as_deref().unwrap_or("");
        let level = event.level.as_deref().unwrap_or("");
        let logger = event.logger_name.as_deref().unwrap_or("");
        let formatted_time = Self::format_timestamp(event.timestamp_millis);

        Some(format!(
            "{} [{}] [{}{}]: {}\n",
            formatted_time,
            thread,
            if !logger.is_empty() {
                format!("{logger}/")
            } else {
                String::new()
            },
            level,
            message.trim()
        ))
    }

    fn emit_log4j_event(instance_id: &str, event: &Log4jEvent) {
        let mut event = event.clone();
        event.message = event.message.as_deref().map(truncate_live_log_text);
        event.throwable =
            event.throwable.as_deref().map(truncate_live_log_text);

        if let Some(formatted) = Self::format_log4j_entry(&event) {
            push_log_line(instance_id, formatted.trim_end().to_string());
        }
        if let Some(ref throwable) = event.throwable {
            for line in throwable.lines().filter(|l| !l.is_empty()) {
                push_log_line(instance_id, line.to_string());
            }
        }

        #[cfg(feature = "tauri")]
        {
            if let Ok(event_state) = crate::EventState::get() {
                let _ = event_state.app.emit(
                    "log",
                    LogPayload {
                        instance_id: instance_id.to_string(),
                        event: LogEvent::Log4j(event),
                    },
                );
            }
        }
        #[cfg(not(feature = "tauri"))]
        {
            let _ = (instance_id, event);
        }
    }

    fn emit_legacy_log(instance_id: &str, message: &str) {
        let message = truncate_live_log_text(message);
        push_log_line(instance_id, message.clone());

        #[cfg(feature = "tauri")]
        {
            if let Ok(event_state) = crate::EventState::get() {
                let _ = event_state.app.emit(
                    "log",
                    LogPayload {
                        instance_id: instance_id.to_string(),
                        event: LogEvent::Legacy { message },
                    },
                );
            }
        }
        #[cfg(not(feature = "tauri"))]
        {
            let _ = (instance_id, message);
        }
    }

    fn append_to_log_file(
        path: impl AsRef<Path>,
        line: &str,
    ) -> std::io::Result<()> {
        let mut file =
            OpenOptions::new().append(true).create(true).open(path)?;

        file.write_all(line.as_bytes())?;
        Ok(())
    }

    async fn maybe_handle_server_join_logging(
        instance_id: &str,
        timestamp: &str,
        message: &str,
    ) -> crate::Result<()> {
        let timestamp = timestamp
            .parse::<i64>()
            .map(|x| x / 1000)
            .map_err(|x| {
                crate::ErrorKind::OtherError(format!(
                    "Failed to parse timestamp: {x}"
                ))
            })
            .and_then(|x| {
                Utc.timestamp_opt(x, 0).single().ok_or_else(|| {
                    crate::ErrorKind::OtherError(
                        "Failed to convert timestamp to DateTime".to_string(),
                    )
                })
            })?;
        Self::parse_and_insert_server_join(instance_id, message, timestamp)
            .await
    }

    async fn maybe_handle_old_server_join_logging(
        instance_id: &str,
        line: &str,
    ) -> crate::Result<()> {
        if let Some((timestamp, message)) = line.split_once(" [CLIENT] [INFO] ")
        {
            let timestamp =
                NaiveDateTime::parse_from_str(timestamp, "%Y-%m-%d %H:%M:%S")?
                    .and_local_timezone(chrono::Local)
                    .map(|x| x.to_utc())
                    .single()
                    .unwrap_or_else(Utc::now);
            Self::parse_and_insert_server_join(instance_id, message, timestamp)
                .await
        } else {
            Self::parse_and_insert_server_join(instance_id, line, Utc::now())
                .await
        }
    }

    async fn parse_and_insert_server_join(
        instance_id: &str,
        message: &str,
        timestamp: DateTime<Utc>,
    ) -> crate::Result<()> {
        let Some(host_port_string) = message.strip_prefix("Connecting to ")
        else {
            return Ok(());
        };
        let Some((host, port_string)) = host_port_string.rsplit_once(", ")
        else {
            return Ok(());
        };
        let Some(port) = port_string.parse::<u16>().ok() else {
            return Ok(());
        };

        let state = crate::State::get().await?;
        JoinLog::set(
            &state.data,
            &JoinLogKey {
                instance_id: instance_id.to_owned(),
                host: host.to_string(),
                port,
            },
            Some(&JoinLogEntry {
                join_time: timestamp,
            }),
        )
        .await?;
        {
            let instance_id = instance_id.to_owned();
            let host = host.to_owned();
            tokio::spawn(async move {
                let _ = emit_instance(
                    &instance_id,
                    InstancePayloadType::ServerJoined {
                        host,
                        port,
                        timestamp,
                    },
                )
                .await;
            });
        }

        Ok(())
    }

    /// L0 side of a running game (L0-1): it only detects. It polls the child,
    /// times playtime and posts what it saw; every reaction that writes the
    /// database, emits events, spawns or waits on other tasks runs in
    /// [`Self::react_to_process`] on the main runtime.
    async fn detect_process_exit(
        state: Arc<crate::State>,
        uuid: Uuid,
        events: L0Queue<ProcessEvent>,
        quiesce: QuiesceToken,
    ) -> crate::Result<()> {
        let mut clock = PlaytimeClock::new();
        let (status, missing) = loop {
            if let Some(process) = state.process_manager.try_wait(uuid)? {
                if let Some(status) = process {
                    break (status, false);
                }
            } else {
                break (ExitStatus::default(), true);
            }
            // Safety point after the poll: the poll holds no resource on
            // return, and an exit observed just before the quiesce is still
            // reported. A quiesced detector that saw no exit returns without
            // one; the reaction task takes over the child on the main runtime.
            if quiesce.safety_point().is_break() {
                tracing::info!(
                    %uuid,
                    "L0 process detector stopped at a quiesce"
                );
                return Ok(());
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
            if let Some(tick) = clock.take(false) {
                let elapsed = tick.elapsed;
                // Ticks are droppable; a refused tick is carried into the
                // next one. Only the exit below uses the reserved segment.
                if events.post(ProcessEvent::Playtime(tick), Delivery::Lossy)
                    != Posted::Queued
                {
                    clock.carry(elapsed);
                }
            }
        };
        let manually_killed = state.process_manager.was_manually_killed(uuid);
        let posted = events.post(
            ProcessEvent::Exited {
                status,
                missing,
                manually_killed,
                final_playtime: clock.take(true),
            },
            Delivery::Reserved,
        );
        if posted != Posted::Queued {
            tracing::warn!(
                %uuid,
                ?posted,
                "The process-exit event was not delivered; the reaction task will check the child"
            );
        }
        Ok(())
    }

    /// What a stopped detector's last look at the child means. Extracted so
    /// the four outcomes are tested without a real child.
    fn classify_stopped_detector<T>(
        result: crate::Result<Option<Option<T>>>,
    ) -> StoppedDetector<T> {
        match result {
            Ok(Some(Some(status))) => StoppedDetector::Exited(status),
            Ok(Some(None)) => StoppedDetector::StillRunning,
            Ok(None) => StoppedDetector::Missing,
            Err(error) => StoppedDetector::Unavailable(error),
        }
    }

    async fn wait_after_detector<T>(
        mut poll: impl FnMut() -> crate::Result<Option<Option<T>>>,
    ) -> crate::Result<Option<T>> {
        loop {
            match Self::classify_stopped_detector(poll()) {
                StoppedDetector::StillRunning => {
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
                StoppedDetector::Exited(status) => return Ok(Some(status)),
                StoppedDetector::Missing => return Ok(None),
                StoppedDetector::Unavailable(error) => return Err(error),
            }
        }
    }

    /// Main-runtime side of a running game: everything the detector posts is
    /// handled here in order, so the output pumps still finish before the
    /// `Finished` event, as before the split.
    #[allow(clippy::too_many_arguments)]
    async fn react_to_process(
        instance_id: String,
        instance_path: String,
        game_dir: PathBuf,
        logs_folder: PathBuf,
        post_exit_command: Option<String>,
        uuid: Uuid,
        pid: u32,
        crash_reports_before: Option<CrashReportSnapshot>,
        mut events: L0QueueReceiver<ProcessEvent>,
    ) -> crate::Result<()> {
        let state = crate::State::get().await?;
        if let Err(e) =
            crate::state::instances::commands::record_instance_play_session(
                &instance_id,
                &state.pool,
            )
            .await
        {
            tracing::warn!(
                "Failed to record play session for instance {}: {}",
                instance_id,
                e
            );
        }
        let (mc_exit_status, process_missing, manually_killed, final_playtime) = loop {
            match events.recv().await {
                Some(ProcessEvent::Playtime(tick)) => {
                    record_playtime(&instance_id, tick).await;
                }
                Some(ProcessEvent::Exited {
                    status,
                    missing,
                    manually_killed,
                    final_playtime,
                }) => {
                    // The reserved exit is served before lossy ticks queued
                    // ahead of it. Record those first so the receiver does
                    // not drop the playtime they carry.
                    for event in events.drain_lossy() {
                        if let ProcessEvent::Playtime(tick) = event {
                            record_playtime(&instance_id, tick).await;
                        }
                    }
                    break (status, missing, manually_killed, final_playtime);
                }
                // The detector stopped (quiesce, error or panic) without
                // reporting an exit. If the child is gone, synthesize the exit
                // and finish the normal cleanup; that is the in-session
                // compensation for a lost exit event. While it still runs,
                // keep using the original child handle instead of the PID.
                None => match Self::wait_after_detector(|| {
                    state.process_manager.try_wait(uuid)
                })
                .await
                {
                    Ok(Some(status)) => {
                        let manually_killed =
                            state.process_manager.was_manually_killed(uuid);
                        break (status, false, manually_killed, None);
                    }
                    Ok(None) => {
                        break (ExitStatus::default(), true, false, None);
                    }
                    Err(error) => {
                        tracing::warn!(
                            instance = %instance_id,
                            %error,
                            "The process detector stopped and the process could not be re-checked"
                        );
                        return Ok(());
                    }
                },
            }
        };
        if let Some(mut process) = state.process_manager.remove(uuid) {
            for output_task in process.output_tasks.drain(..) {
                if let Err(error) = output_task.await {
                    tracing::warn!(%error, "Minecraft output task failed");
                }
            }
        }
        crate::api::multiplayer::minecraft_process_finished(&instance_id).await;

        // Now fully complete- record the last stretch of playtime
        if let Some(tick) = final_playtime {
            record_playtime(&instance_id, tick).await;
        }

        let crash_reports_after = snapshot_crash_reports(
            &state.directories.game_crash_reports_dir(&game_dir),
        )
        .await;
        let clean_launch = mc_exit_status.success()
            && !manually_killed
            && !process_missing
            && crash_reports_before.as_ref().is_some_and(|before| {
                !crash_reports_changed(before, &crash_reports_after)
            });
        record_post_upgrade_launch_best_effort(&instance_id, clean_launch)
            .await;

        let log_path = logs_folder.join(LAUNCHER_LOG_PATH);

        if log_path.exists()
            && let Err(e) = Process::append_to_log_file(
                &log_path,
                &format!("\n# Process exited with status: {mc_exit_status}\n"),
            )
        {
            tracing::warn!("Failed to write exit status to log file: {}", e);
        }

        if mc_exit_status.success()
            && !manually_killed
            && let Err(error) =
                crate::api::logs::save_successful_mod_snapshot(&instance_id)
                    .await
        {
            tracing::warn!(
                %error,
                instance = %instance_id,
                "Failed to save successful launch Mod snapshot"
            );
        }

        emit_process(
            &instance_id,
            uuid,
            pid,
            false,
            None,
            None,
            ProcessPayloadType::Finished,
            "Exited process",
            Some(!mc_exit_status.success() && !manually_killed),
        )
        .await?;

        crate::state::recovery::coordinator::after_exit(
            std::sync::Arc::clone(&state),
            &instance_id,
        );

        // File changes detected while Minecraft was running are intentionally
        // deferred by synced-option reconciliation. Run one final pass after
        // the process has exited so changes to servers.dat (and other synced
        // files) are captured instead of being left pending indefinitely.
        let reconcile_instance_id = instance_id.clone();
        tokio::spawn(async move {
            if let Err(error) =
                crate::api::instance::synced_options::reconcile_instance(
                    &reconcile_instance_id,
                )
                .await
            {
                tracing::warn!(
                    instance = %reconcile_instance_id,
                    %error,
                    "Failed to reconcile synced options after Minecraft exited"
                );
            }
        });

        let _ = state.discord_rpc.clear_to_default(true).await;

        if mc_exit_status.success() {
            // We do not wait on the post exist command to finish running! We let it spawn + run on its own.
            // This behaviour may be changed in the future
            if let Some(hook) = post_exit_command {
                let mut cmd = shlex::split(&hook)
                    .ok_or_else(|| {
                        crate::ErrorKind::LauncherError(format!(
                            "Invalid post-exit command: {hook}",
                        ))
                    })?
                    .into_iter();

                if let Some(command) = cmd.next() {
                    // The post-exit hook runs in the instance's game working
                    // directory, including external direct-link instances.
                    let game_dir = crate::state::get_instance(
                        &instance_id,
                        &state.pool,
                    )
                    .await?
                    .map(|metadata| {
                        crate::state::instances::commands::instance_content_root(
                            &state.directories,
                            &metadata.instance,
                        )
                    })
                    .transpose()?
                    .unwrap_or_else(|| {
                        state.directories.instances_dir().join(&instance_path)
                    });
                    let mut command = Command::new(command);
                    crate::util::java_environment::configure_child_environment(
                        command.as_std_mut(),
                    );
                    command.args(cmd).current_dir(game_dir);
                    command.spawn().map_err(IOError::from)?;
                }
            }
        }

        Ok(())
    }
}

/// Spec N9: droppable playtime ticks get the lossy segment (128 minutes of
/// ticks), while the exit gets the reserved segment. A refused tick is carried
/// into the next one, so only the exit needs to arrive without loss.
const PROCESS_TICK_CAPACITY: usize = 128;
/// One exit per game, with room for a retry after a detector restart.
const PROCESS_EVENT_CAPACITY: usize = 8;

/// What the L0 process detector tells its reaction task.
enum ProcessEvent {
    Playtime(PlaytimeTick),
    Exited {
        status: ExitStatus,
        missing: bool,
        manually_killed: bool,
        final_playtime: Option<PlaytimeTick>,
    },
}

/// What a stopped detector's last look at the child means (K3.5).
enum StoppedDetector<T> {
    Exited(T),
    Missing,
    StillRunning,
    Unavailable(crate::Error),
}

/// A stretch of playtime ending at `ended_at`.
struct PlaytimeTick {
    elapsed: u64,
    ended_at: DateTime<Utc>,
}

/// Playtime the detector has measured but not yet handed over.
struct PlaytimeClock {
    last: Instant,
    /// Seconds of ticks the queue refused, added to the next tick.
    carried: u64,
}

impl PlaytimeClock {
    fn new() -> Self {
        Self {
            last: Instant::now(),
            carried: 0,
        }
    }

    /// The time since the last tick plus any carried time, once a minute
    /// has gathered or whenever `force`d; the clock restarts from now.
    ///
    /// The cadence uses the time since the last tick, not the carried total:
    /// a tick the queue refused must not be retried on every 50 ms poll.
    fn take(&mut self, force: bool) -> Option<PlaytimeTick> {
        let since_last = self.last.elapsed().as_secs();
        if !force && since_last < 60 {
            return None;
        }
        let elapsed = self.carried + since_last;
        if elapsed == 0 {
            return None;
        }
        self.last = Instant::now();
        self.carried = 0;
        Some(PlaytimeTick {
            elapsed,
            ended_at: Utc::now(),
        })
    }

    /// Keeps the time of a tick the queue refused, so the next tick that is
    /// accepted carries it and no playtime is lost.
    fn carry(&mut self, elapsed: u64) {
        self.carried += elapsed;
    }
}

/// Writes one playtime tick to the recent and daily playtime records.
async fn record_playtime(instance_id: &str, tick: PlaytimeTick) {
    let state = match crate::State::get().await {
        Ok(state) => state,
        Err(e) => {
            tracing::warn!(
                "Failed to get state for playtime update on instance {}: {}",
                instance_id,
                e
            );
            return;
        }
    };
    let started_at = tick.ended_at
        - Duration::seconds(tick.elapsed.min(i64::MAX as u64) as i64);
    if let Err(e) =
        crate::state::instances::commands::add_instance_recent_playtime(
            instance_id,
            tick.elapsed,
            &state.pool,
        )
        .await
    {
        tracing::warn!(
            "Failed to update playtime for instance {}: {}",
            instance_id,
            e
        );
    }
    if let Err(e) =
        crate::state::instances::commands::record_instance_daily_playtime(
            instance_id,
            started_at,
            tick.ended_at,
            &state.pool,
        )
        .await
    {
        tracing::warn!(
            "Failed to record daily playtime for instance {}: {}",
            instance_id,
            e
        );
    }
}

/// A log ring buffer filled to its byte capacity, for the swap-out gain
/// measurement (`scheduler::budget`).
#[cfg(test)]
pub(crate) fn filled_log_ring_buffer() -> Box<dyn std::any::Any + Send> {
    let mut buffer = LogRingBuffer::new();
    let line = "x".repeat(MAX_LIVE_LOG_LINE_BYTES);
    while buffer.byte_len + line.len() <= LOG_BUFFER_BYTE_CAPACITY {
        buffer.push(format!("{}{line}", buffer.sequence));
    }
    Box::new(buffer)
}

#[cfg(test)]
pub(crate) const LOG_RING_BUFFER_BYTE_CAPACITY: usize =
    LOG_BUFFER_BYTE_CAPACITY;

#[cfg(test)]
mod post_upgrade_tests {
    use super::*;

    #[test]
    fn log_delta_tracks_rollover_clear_and_caught_up_cursors() {
        let mut buffer = LogRingBuffer::new();
        buffer.push("first".to_string());
        let initial = buffer.delta(None);
        assert!(initial.reset);
        assert_eq!(initial.lines, ["first"]);
        assert!(buffer.delta(Some(initial.cursor)).lines.is_empty());
        for index in 0..LOG_BUFFER_CAPACITY {
            buffer.push(format!("line-{index}"));
        }
        let delta = buffer.delta(Some(initial.cursor));
        assert!(!delta.reset);
        assert_eq!(delta.lines.len(), LOG_BUFFER_CAPACITY);
        assert!(!buffer.occurrences.contains_key("first"));
        buffer.push("next".to_string());
        assert!(buffer.delta(Some(initial.cursor)).reset);
        let before_clear = buffer.delta(None).cursor;
        buffer.clear();
        buffer.push("new-run".to_string());
        let restarted = buffer.delta(Some(before_clear));
        assert!(restarted.reset);
        assert_eq!(restarted.lines, ["new-run"]);
    }

    #[test]
    fn log_dedup_index_preserves_duplicate_counts_until_last_occurrence_expires()
     {
        let mut buffer = LogRingBuffer::new();
        buffer.push("repeated".to_string());
        buffer.push("repeated".to_string());
        for index in 0..LOG_BUFFER_CAPACITY - 1 {
            buffer.push(index.to_string());
        }
        assert_eq!(buffer.occurrences.get("repeated"), Some(&1));
        buffer.push("last".to_string());
        assert!(!buffer.occurrences.contains_key("repeated"));
        buffer.clear();
        assert!(buffer.occurrences.is_empty());
    }

    #[test]
    fn live_log_lines_are_truncated_on_character_boundaries() {
        let line = format!("prefix{}suffix", "你".repeat(40_000));
        let truncated = truncate_live_log_text(&line);

        assert!(truncated.is_char_boundary(truncated.len()));
        assert!(truncated.len() <= MAX_LIVE_LOG_LINE_BYTES);
        assert!(truncated.contains("truncated by Axolotl"));
        assert!(truncated.starts_with("prefix"));
        assert!(truncated.ends_with("suffix"));
    }

    #[test]
    fn log4j_content_stops_growing_after_the_limit() {
        let mut content = String::new();
        append_bounded_log4j_content(
            &mut content,
            &"你".repeat(MAX_PERSISTED_LOG_LINE_BYTES),
        );
        let length_after_overflow = content.len();
        append_bounded_log4j_content(&mut content, "ignored");

        assert!(content.len() <= MAX_PERSISTED_LOG_LINE_BYTES);
        assert_eq!(content.len(), length_after_overflow);
        assert!(content.contains("truncated by Axolotl"));
    }

    #[tokio::test]
    async fn bounded_output_reader_consumes_oversized_line() {
        let input =
            format!("{}\nnext\n", "x".repeat(MAX_PERSISTED_LOG_LINE_BYTES * 2));
        let mut reader = BufReader::new(std::io::Cursor::new(input));

        let first = Process::read_bounded_output_line(&mut reader)
            .await
            .unwrap()
            .unwrap();
        let second = Process::read_bounded_output_line(&mut reader)
            .await
            .unwrap()
            .unwrap();

        assert!(first.contains("truncated by Axolotl"));
        assert!(first.len() <= MAX_PERSISTED_LOG_LINE_BYTES);
        assert_eq!(second, "next\n");
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn process_output_reader_preserves_both_streams_and_eof() {
        use std::process::Stdio;
        use tokio::io::AsyncReadExt;

        let mut child = Command::new("cmd.exe")
            .args(["/d", "/c", "echo stdout& echo stderr 1>&2"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut stdout =
            ProcessOutputReader::Stdout(child.stdout.take().unwrap());
        let mut stderr =
            ProcessOutputReader::Stderr(child.stderr.take().unwrap());
        let mut output = Vec::new();
        let mut errors = Vec::new();
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            let (out, err) = tokio::join!(
                stdout.read_to_end(&mut output),
                stderr.read_to_end(&mut errors)
            );
            out.unwrap();
            err.unwrap();
            assert!(child.wait().await.unwrap().success());
        })
        .await
        .unwrap();
        assert_eq!(String::from_utf8(output).unwrap().trim(), "stdout");
        assert_eq!(String::from_utf8(errors).unwrap().trim(), "stderr");
    }

    #[test]
    fn new_or_modified_crash_report_marks_session_changed() {
        let before = CrashReportSnapshot {
            readable: true,
            files: BTreeMap::from([("old.txt".to_string(), (10, None))]),
        };
        let unchanged = before.clone();
        let mut added = before.clone();
        added.files.insert("new.txt".to_string(), (20, None));
        let mut modified = before.clone();
        modified.files.insert("old.txt".to_string(), (11, None));

        assert!(!crash_reports_changed(&before, &unchanged));
        assert!(crash_reports_changed(&before, &added));
        assert!(crash_reports_changed(&before, &modified));
    }

    #[test]
    fn remove_inactive_log_buffers_keeps_active_log_ids() {
        push_log_line("remove_inactive_keep_test", "kept".to_string());
        push_log_line("remove_inactive_drop_test", "dropped".to_string());

        remove_inactive_log_buffers(&["remove_inactive_keep_test".to_string()]);

        assert!(!get_log_buffer("remove_inactive_keep_test").is_empty());
        assert!(get_log_buffer("remove_inactive_drop_test").is_empty());

        remove_log_buffer("remove_inactive_keep_test");
    }
}

#[cfg(test)]
impl ProcessManager {
    pub(crate) async fn insert_test_process(&self, instance_id: &str) -> Uuid {
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "state::process::process_wait_tests::sleeping_child",
            ])
            .env("AXOLOTL_PROCESS_WAIT_TEST", "1")
            .kill_on_drop(true)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let id = Uuid::new_v4();
        self.processes.insert(
            id,
            Process {
                metadata: ProcessMetadata {
                    uuid: id,
                    pid: child.id().unwrap(),
                    maximize_window: false,
                    window_title: None,
                    instance_id: instance_id.into(),
                    instance_path: instance_id.into(),
                    instance_name: instance_id.into(),
                    start_time: Utc::now(),
                },
                child,
                exit_status: tokio::sync::watch::channel(None).0,
                manually_killed: false,
                output_tasks: Vec::new(),
                _main_class_keep_alive: TempDir::new().unwrap(),
                rpc_server: crate::util::rpc::RpcServerBuilder::new()
                    .launch()
                    .await
                    .unwrap(),
            },
        );
        id
    }
}

#[cfg(test)]
mod process_wait_tests {
    use super::*;

    #[test]
    fn sleeping_child() {
        if std::env::var_os("AXOLOTL_PROCESS_WAIT_TEST").is_some() {
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    }

    #[tokio::test]
    async fn waiters_do_not_block_queries_or_kill_and_observe_the_same_exit() {
        let manager = Arc::new(ProcessManager::new());
        let id = manager.insert_test_process("test").await;
        let waiters = (0..3)
            .map(|_| {
                let manager = manager.clone();
                tokio::spawn(async move { manager.wait_for(id).await.unwrap() })
            })
            .collect::<Vec<_>>();
        tokio::task::yield_now().await;
        assert_eq!(manager.get_all().len(), 1);
        assert!(manager.try_wait(id).unwrap().unwrap().is_none());
        let monitor = manager.clone();
        let polling = tokio::spawn(async move {
            while monitor.try_wait(id).unwrap().unwrap().is_none() {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        });
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            manager.kill(id),
        )
        .await
        .unwrap()
        .unwrap();
        assert!(manager.was_manually_killed(id));
        for waiter in waiters {
            waiter.await.unwrap();
        }
        polling.await.unwrap();
        manager.remove(id);
        manager.wait_for(id).await.unwrap();
    }
}

#[cfg(test)]
mod playtime_clock_tests {
    use super::*;

    fn started(seconds_ago: u64) -> PlaytimeClock {
        PlaytimeClock {
            last: Instant::now() - std::time::Duration::from_secs(seconds_ago),
            carried: 0,
        }
    }

    #[test]
    fn a_minute_makes_a_tick_and_restarts_the_clock() {
        let mut clock = started(61);
        assert!(clock.take(false).is_some_and(|tick| tick.elapsed >= 61));
        assert!(clock.take(false).is_none());
    }

    #[test]
    fn a_refused_tick_is_carried_into_the_next_one() {
        let mut clock = started(61);
        let refused = clock.take(false).unwrap().elapsed;
        clock.carry(refused);
        assert!(
            clock.take(false).is_none(),
            "a refusal is retried at the next minute, not on every poll"
        );
        // The next minute's tick carries the refused one.
        clock.last = Instant::now() - std::time::Duration::from_secs(60);
        let next = clock.take(false).expect("a minute has gathered");
        assert!(next.elapsed >= refused + 60, "the refused time is not lost");
        assert!(
            clock.take(false).is_none(),
            "carried time is handed over once"
        );
    }

    #[test]
    fn the_final_tick_includes_carried_time() {
        let mut clock = PlaytimeClock::new();
        clock.carry(30);
        assert!(clock.take(true).is_some_and(|tick| tick.elapsed >= 30));
    }
}

#[cfg(test)]
mod stopped_detector_tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_stopped_detector_still_observes_the_game_exit() {
        let mut outcomes = [None, None, Some(7)].into_iter();
        let started = tokio::time::Instant::now();
        let status =
            Process::wait_after_detector(|| Ok(Some(outcomes.next().unwrap())))
                .await
                .unwrap();
        assert_eq!(status, Some(7));
        assert_eq!(started.elapsed(), std::time::Duration::from_secs(2));
    }

    #[test]
    fn an_exited_child_is_reported() {
        assert!(matches!(
            Process::classify_stopped_detector::<u8>(Ok(Some(Some(3)))),
            StoppedDetector::Exited(3)
        ));
    }

    #[test]
    fn a_running_child_is_not_cleaned_up() {
        assert!(matches!(
            Process::classify_stopped_detector::<u8>(Ok(Some(None))),
            StoppedDetector::StillRunning
        ));
    }

    #[test]
    fn a_missing_child_is_reported_as_missing() {
        assert!(matches!(
            Process::classify_stopped_detector::<u8>(Ok(None)),
            StoppedDetector::Missing
        ));
    }

    #[test]
    fn a_failed_recheck_is_unavailable() {
        let error =
            crate::ErrorKind::OtherError("recheck failed".into()).into();
        assert!(matches!(
            Process::classify_stopped_detector::<u8>(Err(error)),
            StoppedDetector::Unavailable(_)
        ));
    }
}

/// The 17 shared accesses of L0-1 (spec §5.2, tasks.md T3.2). Each test names
/// one item and asserts the detector does not perform it while the reaction
/// side does, so a regression that moves an access back onto L0 fails here.
/// This is the source-level separation criterion; the full subprocess/Tauri
/// acceptance runs remain listed in the task plan.
#[cfg(test)]
mod l0_separation_tests {
    const SOURCE: &str = include_str!("process.rs");

    fn function_body(name: &str, indent: &str) -> &'static str {
        let marker = format!("\n{indent}async fn {name}(");
        let start = SOURCE
            .find(&marker)
            .unwrap_or_else(|| panic!("{name} not found"));
        let rest = &SOURCE[start..];
        let close = format!("\n{indent}}}\n");
        let end = rest
            .find(&close)
            .unwrap_or_else(|| panic!("{name} has no end"))
            + close.len();
        &rest[..end]
    }

    fn detector() -> &'static str {
        function_body("detect_process_exit", "    ")
    }

    fn reaction() -> &'static str {
        function_body("react_to_process", "    ")
    }

    fn playtime() -> &'static str {
        function_body("record_playtime", "")
    }

    fn absent(body: &str, needle: &str) {
        assert!(
            !body.contains(needle),
            "the L0 detector must not contain {needle:?}"
        );
    }

    fn present(body: &str, needle: &str) {
        assert!(
            body.contains(needle),
            "the reaction side must contain {needle:?}"
        );
    }

    #[test]
    fn l0_process_monitor_does_not_touch_shared_resources() {
        for needle in [
            ".pool",
            "emit_process",
            "std::fs::",
            "Command::new",
            "tokio::spawn",
            ".lock()",
        ] {
            absent(detector(), needle);
        }
        present(reaction(), "record_instance_play_session");
    }

    #[test]
    fn l0_playtime_events_are_queued_not_written_item_2() {
        absent(detector(), "add_instance_recent_playtime");
        present(playtime(), "add_instance_recent_playtime");
    }

    #[test]
    fn l0_playtime_events_are_queued_not_written_item_3() {
        absent(detector(), "record_instance_daily_playtime");
        present(playtime(), "record_instance_daily_playtime");
    }

    #[test]
    fn l0_monitor_loop_body_has_no_await_on_shared_resources() {
        absent(detector(), ".pool");
        absent(detector(), "record_instance");
        present(detector(), "Delivery::Lossy");
        present(detector(), "tokio::time::sleep");
    }

    #[test]
    fn l0_does_not_await_child_output_tasks() {
        absent(detector(), "output_task.await");
        present(reaction(), "output_task.await");
    }

    #[test]
    fn l0_playtime_events_are_queued_not_written_item_6() {
        absent(detector(), "record_playtime");
        present(reaction(), "record_playtime");
    }

    #[test]
    fn l0_post_exit_file_io_is_dispatched_item_7() {
        absent(detector(), "snapshot_crash_reports");
        present(reaction(), "snapshot_crash_reports");
    }

    #[test]
    fn l0_post_upgrade_record_runs_at_l3() {
        absent(detector(), "record_post_upgrade_launch_best_effort");
        present(reaction(), "record_post_upgrade_launch_best_effort");
    }

    #[test]
    fn l0_post_exit_file_io_is_dispatched_item_9() {
        absent(detector(), "append_to_log_file");
        present(reaction(), "append_to_log_file");
    }

    #[test]
    fn l0_post_exit_file_io_is_dispatched_item_10() {
        absent(detector(), "save_successful_mod_snapshot");
        present(reaction(), "save_successful_mod_snapshot");
    }

    #[test]
    fn l0_does_not_await_event_emission() {
        absent(detector(), "emit_process");
        present(reaction(), "ProcessPayloadType::Finished");
    }

    #[test]
    fn l0_has_no_detached_spawn_item_12() {
        absent(detector(), "tokio::spawn");
        present(reaction(), "tokio::spawn");
    }

    #[test]
    fn l0_has_no_detached_spawn_item_13() {
        absent(detector(), "tokio::spawn");
        // The call, not the `reconcile_instance_id` local.
        present(reaction(), "synced_options::reconcile_instance(");
    }

    #[test]
    fn l0_does_not_call_discord_rpc() {
        absent(detector(), "discord_rpc");
        present(reaction(), "discord_rpc.clear_to_default");
    }

    #[test]
    fn l0_multiplayer_notify_is_dispatched() {
        absent(detector(), "minecraft_process_finished");
        present(reaction(), "minecraft_process_finished");
    }

    #[test]
    fn l0_post_exit_file_io_is_dispatched_item_16() {
        absent(detector(), "get_instance");
        present(reaction(), "get_instance");
    }

    #[test]
    fn l0_post_exit_hook_runs_at_l2() {
        absent(detector(), "Command::new");
        present(reaction(), "Command::new");
    }

    #[test]
    fn finished_event_implies_log_buffer_has_last_line() {
        // Source-order guard for V7: the pump await is the only statement
        // between the process removal and the Finished emit, so pinning their
        // order catches a reorder that would emit before the pumps drained.
        let body = reaction();
        let pumps = body.find("output_task.await").expect("pumps are awaited");
        let finished = body
            .find("ProcessPayloadType::Finished")
            .expect("Finished is emitted");
        assert!(
            pumps < finished,
            "the output pumps must finish before the Finished event"
        );
    }
}
