// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::crash_analysis::collect_crash_logs;
use crate::State;
use crate::state::documents;
use crate::state::store::Collection as _;
use crate::state::user_state::shared_logs::{SharedLogRecord, SharedLogs};

const LOGSHARE_BASE_URL: &str = "https://api.logshare.cn";
const LOGSHARE_AI_READ_TIMEOUT_SECS: u64 = 300;
const LOGSHARE_SOURCE_PREFIX: &str = "axolotl";

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LogShareSettings {
    pub share_provider: String,
    pub ai_source: String,
    pub auto_upload: bool,
    pub multi_file: bool,
    pub no_storage: bool,
    pub show_progress: bool,
}

impl Default for LogShareSettings {
    fn default() -> Self {
        Self {
            share_provider: "logshare".to_string(),
            ai_source: "logshare".to_string(),
            auto_upload: true,
            multi_file: true,
            no_storage: false,
            show_progress: true,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SharedLog {
    pub id: String,
    pub url: String,
    pub raw: String,
    pub token: String,
    pub provider: String,
    pub instance_id: Option<String>,
    pub instance_name: Option<String>,
    pub truncated: bool,
    pub created_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LogShareUploadResponse {
    pub success: bool,
    pub id: String,
    pub url: String,
    pub raw: String,
    pub token: String,
    #[serde(default)]
    pub deduplicated: bool,
    #[serde(default)]
    pub files: Vec<LogShareFile>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LogShareFile {
    pub name: String,
    pub size: u64,
    pub lines: u64,
    pub raw: String,
    pub insights: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LogShareDeleteResponse {
    pub success: bool,
    pub deleted: Vec<String>,
    pub failed: Vec<LogShareDeleteFailure>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LogShareDeleteFailure {
    pub id: String,
    pub message: String,
    pub code: u16,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
struct UploadFile {
    name: String,
    content: String,
}

#[derive(Serialize, Debug, Clone)]
struct UploadBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    files: Vec<UploadFile>,
    source: String,
}

impl UploadBody {
    fn require_log_content(&mut self) -> crate::Result<()> {
        self.files.retain(|file| !file.content.trim().is_empty());
        if self
            .content
            .as_ref()
            .is_some_and(|text| text.trim().is_empty())
        {
            self.content = None;
        }
        if self.files.is_empty() && self.content.is_none() {
            return Err(no_crash_logs());
        }
        Ok(())
    }
}

fn no_crash_logs() -> crate::Error {
    crate::ErrorKind::InputError("No crash logs available to share".into())
        .into()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UploadLimits {
    max_files: usize,
    max_total_bytes: usize,
    max_request_body_bytes: usize,
}

struct EncodedUpload {
    bytes: Vec<u8>,
    compressed: bool,
    json_bytes: usize,
    log_bytes: usize,
    file_count: usize,
}

fn encode_upload(
    body: &UploadBody,
    limits: &UploadLimits,
) -> crate::Result<EncodedUpload> {
    let file_count = body.files.len() + usize::from(body.content.is_some());
    let log_bytes = body
        .files
        .iter()
        .map(|file| file.content.len())
        .sum::<usize>()
        + body.content.as_ref().map_or(0, String::len);
    if file_count > limits.max_files || log_bytes > limits.max_total_bytes {
        return Err(crate::ErrorKind::InputError(format!(
            "LogShare upload exceeds the server limits: {file_count} files / {} allowed, {log_bytes} log bytes / {} allowed",
            limits.max_files, limits.max_total_bytes,
        )).into());
    }
    let json = serde_json::to_vec(body)?;
    let json_bytes = json.len();
    if json_bytes > limits.max_request_body_bytes {
        return Err(crate::ErrorKind::InputError(format!(
            "LogShare request exceeds the server limit: {json_bytes} JSON bytes / {} allowed",
            limits.max_request_body_bytes,
        )).into());
    }
    let mut encoder =
        flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder
        .write_all(&json)
        .map_err(crate::util::io::IOError::from)?;
    let gzip = encoder.finish().map_err(crate::util::io::IOError::from)?;
    let compressed = gzip.len() < json.len();
    Ok(EncodedUpload {
        bytes: if compressed { gzip } else { json },
        compressed,
        json_bytes,
        log_bytes,
        file_count,
    })
}

fn upload_request(
    client: &reqwest::Client,
    encoded: EncodedUpload,
) -> reqwest::RequestBuilder {
    let request = client
        .post(format!("{LOGSHARE_BASE_URL}/v1/log"))
        .header("Accept", "application/json")
        .header("Content-Type", "application/json");
    let request = if encoded.compressed {
        request.header("Content-Encoding", "gzip")
    } else {
        request
    };
    request.body(encoded.bytes)
}

fn upload_transport_error(error: reqwest::Error) -> crate::Error {
    tracing::warn!(error = ?error, timeout = error.is_timeout(), connect = error.is_connect(), "LogShare upload transport failed");
    crate::ErrorKind::NetworkError(format!(
        "LogShare upload transport failed: {error:?}"
    ))
    .into()
}

pub async fn get_log_share_settings() -> crate::Result<LogShareSettings> {
    let state = State::get().await?;
    let document =
        documents::log_share::read(&documents::Documents::new(&state)).await?;
    Ok(LogShareSettings {
        share_provider: document.share_provider,
        ai_source: document.ai_source,
        auto_upload: document.auto_upload,
        multi_file: document.multi_file,
        no_storage: document.no_storage,
        show_progress: document.show_progress,
    })
}

pub async fn update_log_share_settings(
    settings: LogShareSettings,
) -> crate::Result<()> {
    let settings = normalize_settings(settings);
    let state = State::get().await?;
    documents::log_share::update_share(
        &documents::Documents::new(&state),
        documents::log_share::ShareSettings {
            share_provider: settings.share_provider,
            auto_upload: settings.auto_upload,
            multi_file: settings.multi_file,
            no_storage: settings.no_storage,
            show_progress: settings.show_progress,
        },
    )
    .await
}

fn normalize_settings(mut settings: LogShareSettings) -> LogShareSettings {
    if settings.share_provider != "logshare" {
        settings.share_provider = "mclogs".to_string();
    }
    if settings.ai_source != "logshare" {
        settings.ai_source = "custom".to_string();
    }
    settings
}

pub async fn list_shared_logs() -> crate::Result<Vec<SharedLog>> {
    let state = State::get().await?;
    let rows = SharedLogs::get_all(&state.data).await?;
    Ok(rows
        .into_iter()
        .map(|(id, record)| SharedLog {
            id,
            url: record.url,
            raw: record.raw,
            token: record.token,
            provider: record.provider,
            instance_id: record.instance_id,
            instance_name: record.instance_name,
            truncated: record.truncated,
            created_at: record.created_at,
        })
        .collect())
}

pub async fn record_shared_log(log: SharedLog) -> crate::Result<()> {
    let state = State::get().await?;
    let record = SharedLogRecord {
        url: log.url,
        raw: log.raw,
        token: log.token,
        provider: log.provider,
        instance_id: log.instance_id,
        instance_name: log.instance_name,
        truncated: log.truncated,
        created_at: log.created_at.max(now_seconds()),
    };
    SharedLogs::set(&state.data, &log.id, Some(&record)).await
}

async fn remove_shared_log_record(id: &str) -> crate::Result<()> {
    let state = State::get().await?;
    SharedLogs::set(&state.data, &id.to_string(), None).await
}

pub async fn delete_shared_log(id: String, token: String) -> crate::Result<()> {
    if !token.is_empty()
        && let Err(error) = delete_log(&id, &token).await
    {
        tracing::warn!(
            "Remote LogShare deletion failed for {id}; removing the local record anyway: {error}"
        );
    }
    remove_shared_log_record(&id).await
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn source_identifier() -> String {
    format!("{LOGSHARE_SOURCE_PREFIX}/{}", env!("CARGO_PKG_VERSION"))
}

async fn prepare_upload(instance_id: &str) -> crate::Result<UploadBody> {
    let settings = get_log_share_settings().await?;
    let logs = collect_crash_logs(instance_id).await?;
    if logs
        .sources
        .iter()
        .all(|source| source.content.as_str().trim().is_empty())
    {
        return Err(no_crash_logs());
    }

    let combined = logs.combined_log.as_str().to_string();
    let files = if settings.multi_file {
        logs.sources
            .iter()
            .filter(|source| !source.content.as_str().trim().is_empty())
            .map(|source| UploadFile {
                name: source.name.clone(),
                content: source.content.as_str().to_string(),
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    Ok(UploadBody {
        content: files.is_empty().then_some(combined),
        files,
        source: source_identifier(),
    })
}

async fn request_client() -> crate::Result<reqwest::Client> {
    let state = State::get().await?;
    let proxy = state.proxy_config().await?;
    let builder = crate::util::http::client_builder()
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(LOGSHARE_AI_READ_TIMEOUT_SECS))
        .user_agent(crate::launcher_user_agent());
    proxy.apply(builder)?.build().map_err(Into::into)
}

pub async fn upload_crash(
    instance_id: &str,
) -> crate::Result<LogShareUploadResponse> {
    let prepared = prepare_upload(instance_id).await?;
    upload_prepared(prepared).await
}

async fn upload_prepared(
    mut prepared: UploadBody,
) -> crate::Result<LogShareUploadResponse> {
    prepared.require_log_content()?;
    let client = request_client().await?;
    let limits: UploadLimits = client
        .get(format!("{LOGSHARE_BASE_URL}/v1/limits"))
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(upload_transport_error)?
        .error_for_status()
        .map_err(upload_transport_error)?
        .json()
        .await
        .map_err(upload_transport_error)?;
    let encoded =
        tokio::task::spawn_blocking(move || encode_upload(&prepared, &limits))
            .await
            .map_err(|error| {
                crate::ErrorKind::OtherError(format!(
                    "Could not prepare LogShare upload: {error}"
                ))
            })??;
    tracing::info!(
        file_count = encoded.file_count,
        log_bytes = encoded.log_bytes,
        json_bytes = encoded.json_bytes,
        upload_bytes = encoded.bytes.len(),
        gzip = encoded.compressed,
        "Uploading crash logs to LogShare"
    );
    let started = std::time::Instant::now();
    let response = upload_request(&client, encoded)
        .send()
        .await
        .map_err(upload_transport_error)?;
    let status = response.status();
    let text = response.text().await.map_err(upload_transport_error)?;
    tracing::info!(elapsed_ms = started.elapsed().as_millis(), %status, "LogShare upload completed");
    if !status.is_success() {
        return Err(crate::ErrorKind::OtherError(format!(
            "LogShare upload failed with HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ))
        .into());
    }
    let value: Value = serde_json::from_str(&text).map_err(|_| {
        crate::ErrorKind::OtherError(
            "LogShare returned invalid JSON".to_string(),
        )
    })?;
    if value.get("success").and_then(Value::as_bool) != Some(true) {
        return Err(crate::ErrorKind::OtherError(format!(
            "LogShare upload failed: {}",
            value
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("unknown error")
        ))
        .into());
    }
    parse_upload_response(value)
}

fn parse_upload_response(
    value: Value,
) -> crate::Result<LogShareUploadResponse> {
    let mut ticket: LogShareUploadResponse = serde_json::from_value(value)?;
    if ticket.id.is_empty() || ticket.url.is_empty() || ticket.raw.is_empty() {
        return Err(crate::ErrorKind::OtherError(
            "LogShare returned an incomplete upload response".to_string(),
        )
        .into());
    }
    // A deduplication hit returns a fresh token that cannot delete the original.
    if ticket.deduplicated {
        ticket.token.clear();
    }
    Ok(ticket)
}

fn insights_url(
    id: &str,
    filename: Option<&str>,
) -> crate::Result<reqwest::Url> {
    let mut url = reqwest::Url::parse(LOGSHARE_BASE_URL)?;
    let mut segments =
        url.path_segments_mut().expect("LogShare URL has a host");
    segments.extend(["v1", "insights", id]);
    if let Some(filename) = filename {
        segments.extend(filename.split('/'));
    }
    drop(segments);
    Ok(url)
}

pub async fn get_insights(
    id: &str,
    filename: Option<&str>,
) -> crate::Result<Value> {
    let client = request_client().await?;
    let response = client
        .get(insights_url(id, filename)?)
        .header("Accept", "application/json")
        .header("Accept-Encoding", "br, gzip")
        .send()
        .await?;
    let status = response.status();
    let text = response.text().await?;
    if !status.is_success() {
        return Err(crate::ErrorKind::OtherError(format!(
            "LogShare analysis failed with HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ))
        .into());
    }
    serde_json::from_str(&text).map_err(|_| {
        crate::ErrorKind::OtherError(
            "LogShare returned invalid insights JSON".to_string(),
        )
        .into()
    })
}

pub async fn analyse_crash_direct(instance_id: &str) -> crate::Result<Value> {
    let prepared = prepare_upload(instance_id).await?;
    let client = request_client().await?;
    let response = client
        .post(format!("{LOGSHARE_BASE_URL}/v1/analyse"))
        .header("Accept", "application/json")
        .header("Accept-Encoding", "br, gzip")
        .json(&prepared)
        .send()
        .await?;
    let status = response.status();
    let text = response.text().await?;
    if !status.is_success() {
        return Err(crate::ErrorKind::OtherError(format!(
            "LogShare analysis failed with HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ))
        .into());
    }
    serde_json::from_str(&text).map_err(|_| {
        crate::ErrorKind::OtherError(
            "LogShare returned invalid analysis JSON".to_string(),
        )
        .into()
    })
}

pub async fn delete_log(
    id: &str,
    token: &str,
) -> crate::Result<LogShareDeleteResponse> {
    let client = request_client().await?;
    let response = client
        .delete(format!("{LOGSHARE_BASE_URL}/v1/log/{id}"))
        .bearer_auth(token)
        .header("Accept", "application/json")
        .header("Accept-Encoding", "br, gzip")
        .send()
        .await?;
    let status = response.status();
    let text = response.text().await?;
    if !status.is_success() {
        return Err(crate::ErrorKind::OtherError(format!(
            "LogShare deletion failed with HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ))
        .into());
    }
    serde_json::from_str(&text).map_err(|_| {
        crate::ErrorKind::OtherError(
            "LogShare returned invalid deletion JSON".to_string(),
        )
        .into()
    })
}

pub(super) async fn analyze_snapshot(
    mut files: Vec<(String, String)>,
    settings: &LogShareSettings,
    ticket: Option<LogShareUploadResponse>,
    emit: impl Fn(&str, Value) + Send + Sync,
) -> crate::Result<super::logagent::CloudResult> {
    files.retain(|(_, content)| !content.trim().is_empty());
    if files.is_empty() {
        return Err(no_crash_logs());
    }
    let content = files
        .iter()
        .map(|(name, content)| format!("===== {name} =====\n{content}"))
        .collect::<Vec<_>>()
        .join("\n\n");
    let prepared = UploadBody {
        content: (!settings.multi_file).then_some(content),
        files: if settings.multi_file {
            files
                .into_iter()
                .map(|(name, content)| UploadFile { name, content })
                .collect()
        } else {
            Vec::new()
        },
        source: source_identifier(),
    };
    let (url, body, ticket) = if settings.no_storage {
        (
            format!("{LOGSHARE_BASE_URL}/v1/ai/analyse"),
            Some(serde_json::to_value(&prepared)?),
            None,
        )
    } else {
        let ticket = match ticket {
            Some(ticket)
                if !ticket.id.is_empty()
                    && ticket.id.chars().all(|ch| {
                        ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'
                    }) =>
            {
                ticket
            }
            _ => upload_prepared(prepared).await?,
        };
        (
            format!("{LOGSHARE_BASE_URL}/v1/ai/{}", ticket.id),
            None,
            Some(ticket),
        )
    };
    if let Some(ticket) = &ticket {
        emit("uploaded", serde_json::to_value(ticket)?);
    }
    let content = stream_ai(url, body, settings.show_progress, emit).await?;
    Ok(super::logagent::CloudResult { content, ticket })
}

async fn stream_ai(
    url: String,
    body: Option<Value>,
    show_progress: bool,
    emit: impl Fn(&str, Value) + Send + Sync,
) -> crate::Result<String> {
    let client = request_client().await?;
    let mut request = client
        .request(
            if body.is_some() {
                reqwest::Method::POST
            } else {
                reqwest::Method::GET
            },
            url.as_str(),
        )
        .header("Accept", "text/event-stream")
        .header("Accept-Encoding", "br, gzip");
    if let Some(payload) = body {
        request = request.json(&payload);
    }

    let response = request.send().await?;
    let status = response.status();
    if !status.is_success() {
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(crate::ErrorKind::OtherError(
                "LogAgent queue is full, please retry later".to_string(),
            )
            .into());
        }
        let text = response.text().await?;
        return Err(crate::ErrorKind::OtherError(format!(
            "LogAgent analysis failed with HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ))
        .into());
    }

    let mut stream = response.bytes_stream();
    let mut parser = SseParser::new();
    let mut output = String::new();
    let mut received_bytes = 0usize;

    loop {
        let maybe = tokio::time::timeout(
            Duration::from_secs(LOGSHARE_AI_READ_TIMEOUT_SECS),
            stream.next(),
        )
        .await
        .map_err(|_| {
            crate::ErrorKind::OtherError(
                "LogAgent analysis timed out".to_string(),
            )
        })?;
        let Some(chunk) = maybe else {
            break;
        };
        let chunk = chunk?;
        received_bytes = received_bytes.saturating_add(chunk.len());
        if received_bytes > 8 * 1024 * 1024 {
            return Err(crate::ErrorKind::OtherError(
                "LogShare analysis exceeded its response budget".to_string(),
            )
            .into());
        }
        for event in parser.feed(&chunk) {
            if let Some(delta) = event.content {
                output.push_str(&delta);
                if show_progress {
                    emit("delta", json!({ "content": delta }));
                }
            }
            if let Some(status_event) = event.status_event
                && (show_progress || status_event.event_type == "queued")
            {
                emit(&status_event.event_type, status_event.data);
            }
            if let Some(message) = event.error {
                return Err(crate::ErrorKind::OtherError(format!(
                    "LogAgent analysis failed: {message}"
                ))
                .into());
            }
            if event.done {
                return Ok(output);
            }
        }
    }

    // A stream that ended without `event: done` is acceptable as long as text
    // was produced; otherwise it is a protocol error worth surfacing.
    if output.is_empty() {
        return Err(crate::ErrorKind::OtherError(
            "LogAgent analysis ended without output".to_string(),
        )
        .into());
    }
    Ok(output)
}

struct ParsedEvent {
    content: Option<String>,
    status_event: Option<ParsedStatusEvent>,
    done: bool,
    error: Option<String>,
}

struct ParsedStatusEvent {
    event_type: String,
    data: Value,
}

struct SseParser {
    buffer: Vec<u8>,
}

impl SseParser {
    fn new() -> Self {
        Self { buffer: Vec::new() }
    }

    fn feed(&mut self, chunk: &[u8]) -> Vec<ParsedEvent> {
        self.buffer.extend_from_slice(chunk);
        let mut events = Vec::new();
        loop {
            let lf_pos = find_bytes(&self.buffer, b"\n\n");
            let crlf_pos = find_bytes(&self.buffer, b"\r\n\r\n");
            let (pos, separator_len) = match (lf_pos, crlf_pos) {
                (Some(lf_pos), Some(crlf_pos)) if crlf_pos < lf_pos => {
                    (crlf_pos, 4)
                }
                (Some(lf_pos), _) => (lf_pos, 2),
                (None, Some(crlf_pos)) => (crlf_pos, 4),
                (None, None) => break,
            };
            let block =
                String::from_utf8_lossy(&self.buffer[..pos]).into_owned();
            self.buffer.drain(..pos + separator_len);
            if let Some(event) = parse_sse_block(&block) {
                events.push(event);
            }
        }
        events
    }
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn parse_sse_block(block: &str) -> Option<ParsedEvent> {
    let mut event_name: Option<String> = None;
    let mut data_lines = Vec::new();

    for line in block.lines() {
        if let Some(rest) = line.strip_prefix("event:") {
            event_name = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("data:") {
            data_lines.push(rest.trim_start().to_string());
        }
    }
    if event_name.is_none() && data_lines.is_empty() {
        return None;
    }

    let data_text = data_lines.join("\n");
    let event_name = event_name.as_deref().unwrap_or("message");

    match event_name {
        "done" => Some(ParsedEvent {
            content: None,
            status_event: None,
            done: true,
            error: None,
        }),
        "error" => Some(ParsedEvent {
            content: None,
            status_event: None,
            done: false,
            error: Some(
                serde_json::from_str::<Value>(&data_text)
                    .ok()
                    .and_then(|value| {
                        value
                            .get("error")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    })
                    .unwrap_or_else(|| data_text.clone()),
            ),
        }),
        "status" => {
            let Ok(value) = serde_json::from_str::<Value>(&data_text) else {
                return None;
            };
            let event_type = value
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("status")
                .to_string();
            Some(ParsedEvent {
                content: None,
                status_event: Some(ParsedStatusEvent {
                    event_type,
                    data: value,
                }),
                done: false,
                error: None,
            })
        }
        _ => {
            let Ok(value) = serde_json::from_str::<Value>(&data_text) else {
                return None;
            };
            let content = value
                .pointer("/choices/0/delta/content")
                .and_then(Value::as_str)
                .map(str::to_string);
            Some(ParsedEvent {
                content,
                status_event: None,
                done: false,
                error: None,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn limits() -> UploadLimits {
        UploadLimits {
            max_files: 200,
            max_total_bytes: 20 * 1024 * 1024,
            max_request_body_bytes: 32 * 1024 * 1024,
        }
    }

    #[tokio::test]
    async fn empty_upload_is_rejected_before_creating_a_network_client() {
        let result = upload_prepared(UploadBody {
            content: Some("\n\t".into()),
            files: vec![UploadFile {
                name: "latest.log".into(),
                content: String::new(),
            }],
            source: "axolotl/test".into(),
        })
        .await;
        assert!(result.unwrap_err().to_string().contains("No crash logs"));
    }

    #[test]
    fn upload_keeps_only_files_with_log_content() {
        let mut body = UploadBody {
            content: None,
            files: vec![
                UploadFile {
                    name: "empty.log".into(),
                    content: String::new(),
                },
                UploadFile {
                    name: "latest.log".into(),
                    content: "[INFO] game".into(),
                },
            ],
            source: "axolotl/test".into(),
        };
        body.require_log_content().unwrap();
        assert_eq!(body.files.len(), 1);
        assert_eq!(body.files[0].name, "latest.log");
    }

    #[test]
    fn upload_request_compresses_full_logs_and_marks_the_request_body() {
        let body = UploadBody {
            content: None,
            files: vec![UploadFile {
                name: "latest.log".into(),
                content: "[INFO] Loading mod 测试\n".repeat(300_000),
            }],
            source: "axolotl/test".into(),
        };
        let encoded = encode_upload(&body, &limits()).unwrap();
        assert!(encoded.compressed);
        assert!(encoded.bytes.len() < encoded.json_bytes / 10);
        let request = upload_request(
            &crate::util::http::client_builder().build().unwrap(),
            encoded,
        )
        .build()
        .unwrap();
        assert_eq!(request.headers()["content-type"], "application/json");
        assert_eq!(request.headers()["content-encoding"], "gzip");
        let mut decoder = flate2::read::GzDecoder::new(
            request.body().unwrap().as_bytes().unwrap(),
        );
        let mut decoded = String::new();
        decoder.read_to_string(&mut decoded).unwrap();
        let value: Value = serde_json::from_str(&decoded).unwrap();
        assert_eq!(value["files"][0]["content"], body.files[0].content);
        assert!(value.get("content").is_none());
    }

    #[test]
    fn upload_limits_count_files_utf8_and_uncompressed_json() {
        let body = UploadBody {
            content: Some("测\n".repeat(10)),
            files: Vec::new(),
            source: "axolotl/test".into(),
        };
        let mut limit = limits();
        limit.max_files = 0;
        assert!(encode_upload(&body, &limit).is_err());
        limit = limits();
        limit.max_total_bytes = 39;
        assert!(encode_upload(&body, &limit).is_err());
        limit.max_total_bytes = 40;
        assert!(encode_upload(&body, &limit).is_ok());
        limit.max_request_body_bytes = 40;
        assert!(encode_upload(&body, &limit).is_err());
    }

    #[test]
    fn multi_file_upload_does_not_duplicate_combined_content() {
        let body = UploadBody {
            content: None,
            files: vec![UploadFile {
                name: "latest.log".into(),
                content: "log".into(),
            }],
            source: "axolotl/test".into(),
        };
        let value = serde_json::to_value(body).unwrap();
        assert!(value.get("content").is_none());
        assert_eq!(value["files"][0]["content"], "log");
    }

    #[test]
    fn deduplicated_upload_discards_unusable_deletion_token() {
        for deduplicated in [false, true] {
            let ticket = parse_upload_response(json!({
                "success": true, "id": "sAbCdEf", "url": "https://logshare.cn/sAbCdEf",
                "raw": "https://api.logshare.cn/v1/raw/sAbCdEf", "token": "deletion-token",
                "deduplicated": deduplicated,
                "files": [{ "name": "latest.log", "size": 3, "lines": 1, "raw": "raw", "insights": "insights" }]
            })).unwrap();
            assert_eq!(
                ticket.token,
                if deduplicated { "" } else { "deletion-token" }
            );
            assert_eq!(ticket.files[0].name, "latest.log");
        }
    }

    #[test]
    fn insights_encodes_each_filename_segment() {
        assert_eq!(
            insights_url("sAbCdEf", Some("crash-reports/crash #1.txt"))
                .unwrap()
                .as_str(),
            "https://api.logshare.cn/v1/insights/sAbCdEf/crash-reports/crash%20%231.txt"
        );
        assert_eq!(
            insights_url("sAbCdEf", None).unwrap().as_str(),
            "https://api.logshare.cn/v1/insights/sAbCdEf"
        );
    }
}
