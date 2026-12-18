// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Cleanup of superseded, journaled sync generations.

use super::{ensure_supported_generation, journal, manifest};
use crate::ErrorKind;
use fs4::tokio::AsyncFileExt;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::io::ErrorKind::NotFound;
use std::path::{Path, PathBuf};
use tokio::fs;

const BATCH: usize = 128;

#[derive(Debug, Default, Serialize)]
pub struct SyncCleanupReport {
    pub journals_scanned: usize,
    pub retained_for_recovery: usize,
    pub retained_recent_or_uncommitted: usize,
    pub failed: usize,
    pub candidates: usize,
    pub candidate_files: usize,
    pub candidate_bytes: u64,
    pub removed: usize,
    pub shared_candidates: usize,
    pub shared_removed: usize,
    pub removed_files: usize,
    pub removed_bytes: u64,
    pub limit_reached: bool,
}

fn invalid(message: impl Into<String>) -> crate::Error {
    ErrorKind::InputError(message.into()).into()
}

pub(crate) async fn checked_path(
    path: &Path,
    directory: bool,
) -> crate::Result<Option<u64>> {
    let metadata = match fs::symlink_metadata(path).await {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    #[cfg(windows)]
    let reparse = {
        use std::os::windows::fs::MetadataExt;
        use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0
    };
    #[cfg(not(windows))]
    let reparse = false;
    if reparse
        || !(if directory {
            metadata.is_dir()
        } else {
            metadata.is_file()
        })
    {
        return Err(invalid(format!(
            "Unexpected sync maintenance path: {}",
            path.display()
        )));
    }
    Ok(Some(metadata.len()))
}

pub(crate) async fn require_path(
    path: &Path,
    directory: bool,
) -> crate::Result<()> {
    checked_path(path, directory).await?.ok_or_else(|| {
        invalid(format!("Missing sync maintenance path: {}", path.display()))
    })?;
    Ok(())
}

pub(crate) async fn lock(root: &Path) -> crate::Result<fs::File> {
    require_path(&root.join("state"), true).await?;
    let path = root.join("state/transaction.lock");
    require_path(&path, false).await?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .await?;
    if !lock.try_lock_exclusive()? {
        return Err(invalid("Sync publication is in progress"));
    }
    Ok(lock)
}

fn is_token(token: &str) -> bool {
    uuid::Uuid::parse_str(token).is_ok_and(|uuid| uuid.to_string() == token)
}

fn writer_lock(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".writer.lock");
    name.into()
}

fn generation_paths(head: &manifest::Head) -> crate::Result<HashSet<PathBuf>> {
    if !is_token(&head.transaction)
        || head.legacy_extensions_present
        || !head.extra.is_empty()
    {
        return Err(invalid("Unknown sync generation metadata"));
    }
    let prefix = format!("state/generations/{}/", head.transaction);
    let mut paths = HashSet::new();
    for (index, shard) in head.shards.iter().enumerate() {
        let name = format!("{index}.json");
        if !shard.extra.is_empty() || !is_sha256(&shard.sha256) {
            return Err(invalid("Unknown sync shard reference"));
        }
        if shard.file == format!("{prefix}{name}") {
            paths.insert(PathBuf::from(name));
        } else if shard.file
            != format!("{}/{}.json", manifest::SHARED_SHARDS, shard.sha256)
        {
            return Err(invalid("Unknown sync shard reference"));
        }
    }
    for (name, native) in &head.native {
        let file = match name.as_str() {
            "servers" => "native/servers.dat",
            "hotbars" => "native/hotbars.nbt",
            "command_history" => "native/command_history.txt",
            _ => return Err(invalid("Unknown native sync kind")),
        };
        if !native.extra.is_empty() || native.file != format!("{prefix}{file}")
        {
            return Err(invalid("Unknown native sync reference"));
        }
        paths.insert(PathBuf::from(file));
    }
    Ok(paths)
}

async fn validate_root(
    root: &Path,
    head: &manifest::Head,
) -> crate::Result<()> {
    let paths = generation_paths(head)?;
    if !paths.is_empty() {
        let generation = root.join("state/generations").join(&head.transaction);
        require_path(&generation, true).await?;
        if !head.native.is_empty() {
            require_path(&generation.join("native"), true).await?;
        }
        for path in paths {
            require_path(&generation.join(path), false).await?;
        }
    }
    let mut objects = HashSet::new();
    for shard in &head.shards {
        if shard.file.starts_with(manifest::SHARED_SHARDS) {
            require_path(&root.join(manifest::SHARED_SHARDS), true).await?;
            require_path(&root.join(&shard.file), false).await?;
        }
        let body =
            manifest::read_bounded(&root.join(&shard.file), 1 << 20).await?;
        manifest::collect_blob_paths(
            &serde_json::from_slice(&body)?,
            &mut objects,
        )?;
    }
    if !objects.is_empty() {
        require_path(&root.join("state/objects"), true).await?;
        for object in objects {
            let name = object
                .strip_prefix("state/objects/")
                .expect("object prefix");
            if !name.strip_suffix(".bin").is_some_and(is_sha256) {
                return Err(invalid("Unknown sync object reference"));
            }
            require_path(&root.join(object), false).await?;
        }
    }
    let collections = manifest::validate(root, head).await?;
    ensure_supported_generation(head, &collections)
}

fn is_sha256(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

pub(crate) async fn read_envelope(
    path: &Path,
    protocol: &str,
) -> crate::Result<Option<Value>> {
    if checked_path(path, false).await?.is_none() {
        return Ok(None);
    }
    let mut raw: Value =
        serde_json::from_slice(&manifest::read_bounded(path, 16 << 20).await?)?;
    if raw.as_object().is_none_or(|object| object.len() != 4)
        || raw["protocol"] != protocol
        || raw["schema_version"].as_u64() != Some(1)
        || raw["revision"].as_u64().is_none()
        || !raw["data"].is_object()
    {
        return Err(invalid(format!(
            "Unsupported sync document: {}",
            path.display()
        )));
    }
    Ok(Some(raw["data"].take()))
}

async fn read_head(path: &Path) -> crate::Result<Option<manifest::Head>> {
    Ok(read_envelope(path, "axolotl-sync-state")
        .await?
        .map(serde_json::from_value)
        .transpose()?)
}

fn journal_path(root: &Path, token: &str) -> PathBuf {
    root.join("state/journals").join(format!("{token}.json"))
}

#[derive(PartialEq)]
struct RecoveryHeads {
    current: manifest::Head,
    previous: Option<manifest::Head>,
    decision: Option<String>,
}

pub(crate) struct Retention {
    heads: RecoveryHeads,
    oldest: u64,
    tokens: HashSet<String>,
    shared: HashSet<String>,
}

/// Called under the sync transaction lock. Reuse validation of immutable
/// generations until publication changes a recovery head or its decision.
pub(crate) async fn refresh_retention(
    root: &Path,
    decision: Option<String>,
    cached: &mut Option<Retention>,
) -> crate::Result<()> {
    let current = read_head(&root.join("state/head.json"))
        .await?
        .ok_or_else(|| invalid("Current sync head is missing"))?;
    let previous = read_head(&root.join("state/head.json.previous")).await?;
    let heads = RecoveryHeads {
        current,
        previous,
        decision,
    };
    if cached.as_ref().is_some_and(|cached| cached.heads == heads) {
        return Ok(());
    }
    let RecoveryHeads {
        current,
        previous,
        decision,
    } = &heads;
    if previous.as_ref().is_some_and(|head| {
        head.revision >= current.revision && head != current
    }) {
        return Err(invalid("Current and previous sync heads disagree"));
    }
    // Publication may advance between batches. Protect the union of the
    // recovery heads and uncommitted intents observed throughout the scan.
    let mut shared = cached
        .as_ref()
        .map(|r| r.shared.clone())
        .unwrap_or_default();
    let mut tokens = HashSet::new();
    let mut oldest = current.revision;
    for head in std::iter::once(current).chain(previous.as_ref()) {
        validate_root(root, head).await?;
        shared.extend(head.shards.iter().map(|s| s.sha256.clone()));
        oldest = oldest.min(head.revision);
        tokens.insert(head.transaction.clone());
        if checked_path(&journal_path(root, &head.transaction), false)
            .await?
            .is_some()
            && journal::read_intent(root, &head.transaction, true)
                .await?
                .desired
                != *head
        {
            return Err(invalid("Sync head and journal disagree"));
        }
    }
    if let Some(token) = decision.as_deref() {
        if !is_token(token) {
            return Err(invalid("Unknown coordinator sync decision"));
        }
        require_path(&journal_path(root, token), false).await?;
        let intent = journal::read_intent(root, token, true).await?;
        if intent.desired != *current && intent.expected != current.revision {
            return Err(invalid(
                "Coordinator decision cannot be replayed against sync head",
            ));
        }
        validate_root(root, &intent.desired).await?;
        shared.extend(intent.desired.shards.iter().map(|s| s.sha256.clone()));
        tokens.insert(token.to_owned());
    }
    *cached = Some(Retention {
        heads,
        oldest,
        tokens,
        shared,
    });
    Ok(())
}

struct Candidate {
    files: Vec<(PathBuf, u64)>,
    directories: Vec<PathBuf>,
    journal: PathBuf,
    journal_bytes: u64,
}

impl Candidate {
    async fn inspect(
        root: &Path,
        token: &str,
        head: &manifest::Head,
    ) -> crate::Result<Self> {
        let mut allowed = generation_paths(head)?;
        allowed.extend(
            allowed
                .iter()
                .map(|path| writer_lock(path))
                .collect::<Vec<_>>(),
        );
        let generation = root.join("state/generations").join(token);
        let mut files = Vec::new();
        let mut directories = Vec::new();
        if checked_path(&generation, true).await?.is_some() {
            let mut entries = fs::read_dir(&generation).await?;
            while let Some(entry) = entries.next_entry().await? {
                let name = entry.file_name();
                if name == "native" && !head.native.is_empty() {
                    let native = entry.path();
                    require_path(&native, true).await?;
                    let mut entries = fs::read_dir(&native).await?;
                    while let Some(entry) = entries.next_entry().await? {
                        let relative =
                            Path::new("native").join(entry.file_name());
                        files.push(
                            inspect_file(&allowed, &relative, entry.path())
                                .await?,
                        );
                    }
                    directories.push(native);
                } else {
                    files.push(
                        inspect_file(&allowed, Path::new(&name), entry.path())
                            .await?,
                    );
                }
            }
            directories.push(generation);
        }
        let journal = journal_path(root, token);
        let mut previous = journal.as_os_str().to_owned();
        previous.push(".previous");
        if checked_path(Path::new(&previous), false).await?.is_some() {
            return Err(invalid("Unexpected previous copy of sync journal"));
        }
        let lock = writer_lock(&journal);
        if let Some(bytes) = checked_path(&lock, false).await? {
            files.push((lock, bytes));
        }
        let journal_bytes =
            checked_path(&journal, false).await?.ok_or_else(|| {
                invalid("Sync journal disappeared during maintenance")
            })?;
        Ok(Self {
            files,
            directories,
            journal,
            journal_bytes,
        })
    }

    async fn remove(self, report: &mut SyncCleanupReport) -> crate::Result<()> {
        // Leave the validated intent in place until all its files are gone so
        // a restart can resume after any interrupted removal.
        for (file, bytes) in self.files {
            fs::remove_file(file).await?;
            report.removed_files += 1;
            report.removed_bytes += bytes;
        }
        for directory in self.directories {
            fs::remove_dir(directory).await?;
        }
        fs::remove_file(self.journal).await?;
        report.removed_files += 1;
        report.removed_bytes += self.journal_bytes;
        report.removed += 1;
        Ok(())
    }
}

async fn inspect_file(
    allowed: &HashSet<PathBuf>,
    relative: &Path,
    path: PathBuf,
) -> crate::Result<(PathBuf, u64)> {
    if !allowed.contains(relative) {
        return Err(invalid(format!(
            "Unexpected generation entry: {}",
            path.display()
        )));
    }
    let size = checked_path(&path, false).await?.ok_or_else(|| {
        invalid("Generation file disappeared during maintenance")
    })?;
    Ok((path, size))
}

pub(crate) async fn open_journals(
    root: &Path,
) -> crate::Result<Option<fs::ReadDir>> {
    checked_path(&root.join("state/generations"), true).await?;
    let journals = root.join("state/journals");
    if checked_path(&journals, true).await?.is_some() {
        return Ok(Some(fs::read_dir(journals).await?));
    }
    Ok(None)
}

pub(crate) async fn next_journal(
    entries: &mut fs::ReadDir,
) -> crate::Result<Option<String>> {
    while let Some(entry) = entries.next_entry().await? {
        let name = entry.file_name();
        if let Some(token) = name
            .to_str()
            .and_then(|name| name.strip_suffix(".json"))
            .filter(|name| is_token(name))
        {
            return Ok(Some(token.to_owned()));
        }
    }
    Ok(None)
}

pub(crate) async fn open_shared(
    root: &Path,
) -> crate::Result<Option<fs::ReadDir>> {
    let dir = root.join(manifest::SHARED_SHARDS);
    if checked_path(&root.join("state/generations"), true)
        .await?
        .is_some()
        && checked_path(&dir, true).await?.is_some()
    {
        return Ok(Some(fs::read_dir(dir).await?));
    }
    Ok(None)
}

impl Retention {
    /// A partial journal inventory cannot establish that a shard is unused.
    /// Only call under the sync lock after a successful journal pass.
    pub(crate) async fn sweep_batch(
        &self,
        root: &Path,
        entries: &mut fs::ReadDir,
        apply: bool,
        budget: usize,
        report: &mut SyncCleanupReport,
    ) -> crate::Result<bool> {
        use sha2::{Digest, Sha256};
        require_path(&root.join("state/generations"), true).await?;
        let dir = root.join(manifest::SHARED_SHARDS);
        require_path(&dir, true).await?;
        for _ in 0..budget {
            let Some(entry) = entries.next_entry().await? else {
                return Ok(false);
            };
            let name = entry.file_name();
            let Some(hash) = name
                .to_str()
                .and_then(|n| n.strip_suffix(".json"))
                .filter(|h| is_sha256(h))
            else {
                continue;
            };
            if self.shared.contains(hash) {
                continue;
            }
            let path = dir.join(&name);
            let Some(size) = checked_path(&path, false).await? else {
                continue;
            };
            if size > 1 << 20 {
                continue;
            }
            let body = manifest::read_bounded(&path, 1 << 20).await?;
            if format!("{:x}", Sha256::digest(&body)) != hash
                || !matches!(
                    serde_json::from_slice::<Value>(&body),
                    Ok(Value::Object(_))
                )
            {
                continue;
            }
            let lock = writer_lock(&path);
            let sidecar = checked_path(&lock, false).await? == Some(0);
            report.shared_candidates += 1;
            report.candidate_files += 1 + usize::from(sidecar);
            report.candidate_bytes += size;
            if apply {
                // Writers hold the transaction lock from prepare through publication.
                if sidecar {
                    fs::remove_file(lock).await?;
                    report.removed_files += 1;
                }
                fs::remove_file(path).await?;
                report.shared_removed += 1;
                report.removed_files += 1;
                report.removed_bytes += size;
            }
        }
        Ok(true)
    }

    /// Evaluate and optionally remove a journal while holding the sync lock.
    pub(crate) async fn process_journal(
        &mut self,
        root: &Path,
        token: &str,
        apply: bool,
        report: &mut SyncCleanupReport,
    ) -> crate::Result<()> {
        report.journals_scanned += 1;
        if self.tokens.contains(token) {
            report.retained_for_recovery += 1;
            return Ok(());
        }
        require_path(&journal_path(root, token), false).await?;
        let intent = journal::read_intent(root, token, true).await?;
        if intent.desired.revision >= self.oldest {
            generation_paths(&intent.desired)?;
            self.shared
                .extend(intent.desired.shards.iter().map(|s| s.sha256.clone()));
            report.retained_recent_or_uncommitted += 1;
            return Ok(());
        }
        let candidate =
            Candidate::inspect(root, token, &intent.desired).await?;
        report.candidates += 1;
        report.candidate_files += candidate.files.len() + 1;
        report.candidate_bytes += candidate.journal_bytes
            + candidate.files.iter().map(|(_, bytes)| bytes).sum::<u64>();
        if apply {
            candidate.remove(report).await?;
        }
        Ok(())
    }
}

/// Offline entry point. The caller holds both coordinator and sync locks.
pub(crate) async fn scan(
    root: &Path,
    decision: Option<&str>,
    apply: bool,
    limit: Option<usize>,
    mut progress: impl FnMut(&SyncCleanupReport),
    mut failure: impl FnMut(&str, &crate::Error),
) -> crate::Result<SyncCleanupReport> {
    let mut report = SyncCleanupReport::default();
    let entries = open_journals(root).await?;
    let mut retention = None;
    refresh_retention(root, decision.map(str::to_owned), &mut retention)
        .await?;
    let mut retention = retention.expect("validated recovery roots");
    let Some(mut entries) = entries else {
        return Ok(report);
    };
    while let Some(token) = next_journal(&mut entries).await? {
        if let Err(error) = retention
            .process_journal(root, &token, apply, &mut report)
            .await
        {
            report.failed += 1;
            failure(&token, &error);
        }
        if report.journals_scanned % BATCH == 0 {
            progress(&report);
        }
        if limit.is_some_and(|limit| report.candidates >= limit) {
            report.limit_reached = true;
            break;
        }
    }
    if report.failed == 0
        && !report.limit_reached
        && let Some(mut entries) = open_shared(root).await?
    {
        loop {
            let remaining = limit
                .unwrap_or(usize::MAX)
                .saturating_sub(report.candidates + report.shared_candidates);
            if remaining == 0 {
                report.limit_reached = true;
                break;
            }
            if !retention
                .sweep_batch(
                    root,
                    &mut entries,
                    apply,
                    remaining.min(BATCH),
                    &mut report,
                )
                .await?
            {
                break;
            }
            progress(&report);
        }
    }
    Ok(report)
}
