// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::state::store::resource_execution_journals::ResourceExecutionJournals;
use crate::state::store::resource_history::ResourceHistory;
use crate::state::store::resource_history_cleanup_plans::ResourceHistoryCleanupPlans;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    io::ErrorKind,
    path::{Path, PathBuf},
};

fn invalid(message: impl Into<String>) -> ResourceError {
    ResourceError::InvalidRequest(message.into())
}
fn path_identity(path: &str) -> String {
    if cfg!(windows) {
        path.to_lowercase()
    } else {
        path.to_owned()
    }
}

#[cfg(test)]
mod path_tests {
    #[test]
    fn backup_path_identity_preserves_case_on_case_sensitive_platforms() {
        assert_eq!(
            super::path_identity("mods/A.zip_previous.zip.old")
                == super::path_identity("mods/a.zip_previous.zip.old"),
            cfg!(windows)
        );
    }

    #[tokio::test]
    async fn backup_probe_does_not_treat_other_io_errors_as_missing() {
        let temp = tempfile::tempdir().unwrap();
        let parent = temp.path().join("not-a-directory");
        std::fs::write(&parent, b"file").unwrap();
        let nested = parent.join("nested/backup.old");
        assert!(super::backup_exists(&nested).await.is_err());
        std::fs::remove_file(parent).unwrap();
        assert!(!super::backup_exists(&nested).await.unwrap());
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct CleanupDraft {
    #[serde(
        default = "crate::state::store::compatibility::legacy_protocol",
        alias = "schemaVersion"
    )]
    pub(super) schema_version: u32,
    #[serde(flatten)]
    pub(super) plan: ResourceHistoryCleanupPlan,
    #[serde(default)]
    pub(super) moves: Vec<String>,
    #[serde(default)]
    pub(super) committed: bool,
}

impl CleanupDraft {
    fn staged_files(
        &self,
    ) -> impl Iterator<Item = (&ResourceBackupFile, &str)> {
        self.plan
            .files
            .iter()
            .filter(|file| file.exists)
            .zip(self.moves.iter().map(String::as_str))
    }
}

async fn recover(draft: &CleanupDraft, root: &Path) -> ResourceResult<()> {
    for (file, temporary) in draft.staged_files() {
        let temporary = super::execution::checked_path(root, temporary)?;
        if !backup_exists(&temporary).await? {
            continue;
        }
        if !super::execution::matches_file(&temporary, &file.integrity).await? {
            return Err(invalid("cleanup recovery file changed"));
        }
        if draft.committed {
            tokio::fs::remove_file(temporary)
                .await
                .map_err(|error| invalid(error.to_string()))?;
        } else {
            let original =
                super::execution::checked_path(root, &file.relative_path)?;
            if backup_exists(&original).await? {
                return Err(invalid(
                    "backup path occupied during cleanup recovery",
                ));
            }
            tokio::fs::rename(temporary, original)
                .await
                .map_err(|error| invalid(error.to_string()))?;
        }
    }
    Ok(())
}

async fn recover_pending(
    instance_id: &str,
    root: &Path,
    state: &crate::State,
) -> ResourceResult<()> {
    let rows = ResourceHistoryCleanupPlans::payloads_for_instance(
        &state.data,
        instance_id,
    )
    .await?;
    for payload in rows {
        let mut draft: CleanupDraft =
            crate::state::store::compatibility::decode_payload(&payload)?;
        if draft.moves.is_empty() {
            continue;
        }
        idle(instance_id, state).await?;
        recover(&draft, root).await?;
        draft.moves.clear();
        ResourceHistoryCleanupPlans::consume(
            &state.data,
            draft.plan.id.as_str(),
            &serde_json::to_string(&draft)?,
        )
        .await?;
    }
    Ok(())
}

async fn root(
    instance_id: &str,
    state: &crate::State,
) -> ResourceResult<PathBuf> {
    let scope = crate::state::instances::commands::resolve_content_scope(
        instance_id,
        None,
        state,
    )
    .await?;
    if scope.instance.is_direct_linked()
        || scope.instance.symlink_target.is_some()
    {
        return Err(invalid(
            "old cleanup is only available for Axolotl-owned instances",
        ));
    }
    let root = crate::state::instances::commands::instance_content_root(
        &state.directories,
        &scope.instance,
    )?;
    let owned = crate::util::io::canonicalize(
        state.directories.instances_dir().join(&scope.instance.path),
    )
    .map_err(|error| invalid(error.to_string()))?;
    let instances =
        crate::util::io::canonicalize(state.directories.instances_dir())
            .map_err(|error| invalid(error.to_string()))?;
    if !root.starts_with(&owned) || !owned.starts_with(&instances) {
        return Err(invalid(
            "old cleanup cannot delete files in an external game directory",
        ));
    }
    Ok(root)
}

async fn idle(instance_id: &str, state: &crate::State) -> ResourceResult<()> {
    if crate::state::instance_has_running_process(instance_id, state).await? {
        return Err(invalid("Cleanup deferred while the instance is running"));
    }
    crate::state::store::compatibility::ensure_history_cleanup_supported(
        &state.pool,
        instance_id,
    )
    .await?;
    for job in crate::install::store::list(false, state).await? {
        let snapshot = job.snapshot();
        if matches!(
            job.status,
            crate::install::InstallJobStatus::Queued
                | crate::install::InstallJobStatus::Running
                | crate::install::InstallJobStatus::Canceling
                | crate::install::InstallJobStatus::WaitingForUser
        ) && (snapshot.instance_id.as_deref() == Some(instance_id)
            || snapshot.source_instance_id.as_deref() == Some(instance_id))
        {
            return Err(invalid(
                "wait for the active instance task before cleaning backups",
            ));
        }
    }
    if ResourceExecutionJournals::pending_for_instance(&state.data, instance_id)
        .await?
    {
        return Err(invalid(
            "resource recovery must complete before cleaning backups",
        ));
    }
    Ok(())
}

pub(crate) fn recognizable(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    if let Some(value) = name
        .strip_prefix(".resource-")
        .and_then(|name| name.strip_suffix(".old"))
    {
        return value.rsplit_once('-').is_some_and(|(id, index)| {
            uuid::Uuid::parse_str(id).is_ok() && index.parse::<usize>().is_ok()
        });
    }
    let Some(name) = name.strip_suffix(".old") else {
        return false;
    };
    [".jar_", ".zip_"].iter().any(|separator| {
        name.split_once(separator).is_some_and(|(current, old)| {
            !current.is_empty()
                && (old.ends_with(".jar") || old.ends_with(".zip"))
        })
    })
}

async fn file_integrity(path: &Path) -> ResourceResult<ArtifactIntegrity> {
    let (size, sha1) = crate::util::fetch::sha1_file_async(path).await?;
    Ok(ArtifactIntegrity {
        size: Some(size),
        hashes: vec![ContentHash {
            algorithm: HashAlgorithm::Sha1,
            value: sha1,
        }],
    })
}

async fn backup_exists(path: &Path) -> ResourceResult<bool> {
    match tokio::fs::symlink_metadata(path).await {
        Ok(metadata)
            if metadata.is_file()
                && !super::export::scan::linked(&metadata) =>
        {
            Ok(true)
        }
        Ok(_) => Err(invalid("backup path is not a regular file")),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            for parent in path.ancestors().skip(1) {
                match tokio::fs::symlink_metadata(parent).await {
                    Ok(metadata)
                        if metadata.is_dir()
                            && !super::export::scan::linked(&metadata) =>
                    {
                        return Ok(false);
                    }
                    Ok(_) => {
                        return Err(invalid(
                            "backup parent is not a regular directory",
                        ));
                    }
                    Err(error) if error.kind() == ErrorKind::NotFound => {}
                    Err(error) => return Err(invalid(error.to_string())),
                }
            }
            Err(invalid(error.to_string()))
        }
        Err(error) => Err(invalid(error.to_string())),
    }
}

pub async fn scan(
    instance_id: String,
) -> ResourceResult<Vec<ResourceBackupFile>> {
    let state = crate::State::get().await?;
    let _lock = state.lock_instance_content_exclusive(&instance_id).await;
    scan_with_state(&instance_id, &state).await
}

pub(crate) async fn scan_with_state(
    instance_id: &str,
    state: &crate::State,
) -> ResourceResult<Vec<ResourceBackupFile>> {
    let root = root(instance_id, state).await?;
    recover_pending(instance_id, &root, state).await?;
    let histories =
        super::history::list_with_state(instance_id, None, state).await?;
    let mut result = Vec::new();
    let mut known = HashSet::new();
    for history in histories {
        let Some(relative) = history.backup_relative_path else {
            continue;
        };
        if !plans::safe_relative_path(&relative) {
            continue;
        }
        if history.backup_retired {
            continue;
        }
        known.insert(path_identity(&relative));
        let path = super::execution::checked_path(&root, &relative)?;
        let exists = backup_exists(&path).await?;
        let integrity = if exists {
            file_integrity(&path).await?
        } else {
            ArtifactIntegrity {
                size: None,
                hashes: vec![],
            }
        };
        result.push(ResourceBackupFile {
            original_file_name: history
                .previous
                .original_file_name
                .clone()
                .or_else(|| {
                    history
                        .previous
                        .relative_path
                        .rsplit('/')
                        .next()
                        .map(str::to_owned)
                }),
            id: history.id.clone(),
            history_id: Some(history.id),
            relative_path: relative,
            integrity,
            rollback_available: exists && history.backup_available,
            recognized: true,
            exists,
        });
    }
    let mut pending = vec![root.clone()];
    while let Some(directory) = pending.pop() {
        let mut reader = tokio::fs::read_dir(&directory)
            .await
            .map_err(|error| invalid(error.to_string()))?;
        while let Some(entry) = reader
            .next_entry()
            .await
            .map_err(|error| invalid(error.to_string()))?
        {
            let metadata = tokio::fs::symlink_metadata(entry.path())
                .await
                .map_err(|error| invalid(error.to_string()))?;
            if super::export::scan::linked(&metadata) {
                continue;
            }
            let kind = metadata.file_type();
            let path = entry.path();
            let relative = path
                .strip_prefix(&root)
                .map_err(|error| invalid(error.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            if kind.is_dir() {
                if !super::export::categories::forbidden(&format!(
                    "{relative}/"
                )) {
                    pending.push(path);
                }
            } else if kind.is_file()
                && relative.ends_with(".old")
                && !known.contains(&path_identity(&relative))
            {
                let path = super::execution::checked_path(&root, &relative)?;
                let id = HistoryId::new(format!(
                    "old:{}",
                    sha1_smol::Sha1::from(relative.as_bytes()).hexdigest()
                ))?;
                result.push(ResourceBackupFile {
                    original_file_name: None,
                    id,
                    history_id: None,
                    recognized: recognizable(&relative),
                    relative_path: relative,
                    integrity: file_integrity(&path).await?,
                    rollback_available: false,
                    exists: true,
                });
            }
        }
    }
    result.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(result)
}

pub async fn prepare(
    instance_id: String,
    ids: Vec<HistoryId>,
) -> ResourceResult<ResourceHistoryCleanupPlan> {
    let state = crate::State::get().await?;
    let _lock = state.lock_instance_content_exclusive(&instance_id).await;
    prepare_with_state(&instance_id, ids, &state).await
}

pub(crate) async fn prepare_with_state(
    instance_id: &str,
    ids: Vec<HistoryId>,
    state: &crate::State,
) -> ResourceResult<ResourceHistoryCleanupPlan> {
    idle(instance_id, state).await?;
    let selected: HashSet<_> = ids.iter().collect();
    if ids.is_empty() || ids.len() != selected.len() {
        return Err(invalid("select distinct backup files"));
    }
    let mut files: Vec<_> = scan_with_state(instance_id, state)
        .await?
        .into_iter()
        .filter(|file| selected.contains(&file.id))
        .collect();
    if files.len() != ids.len() || files.iter().any(|file| !file.recognized) {
        return Err(invalid(
            "selected backups are no longer eligible for cleanup",
        ));
    }
    let entries = super::history::list_with_state(instance_id, None, state)
        .await?
        .into_iter()
        .filter(|entry| selected.contains(&entry.id))
        .collect();
    let mut paths = HashSet::new();
    files.retain(|file| {
        !file.exists || paths.insert(path_identity(&file.relative_path))
    });
    let plan = ResourceHistoryCleanupPlan {
        id: PlanId::new(uuid::Uuid::new_v4().to_string())?,
        revision: 1,
        instance_id: instance_id.into(),
        instance_revision: plans::instance_revision(&state.pool, instance_id)
            .await?,
        entries,
        files,
        issues: vec![],
    };
    validate(&plan, state).await?;
    ResourceHistoryCleanupPlans::insert(
        &state.data,
        plan.id.as_str(),
        instance_id,
        plan.revision,
        &serde_json::to_string(&CleanupDraft {
            schema_version: 1,
            plan: plan.clone(),
            moves: Vec::new(),
            committed: false,
        })?,
    )
    .await?;
    Ok(plan)
}

async fn validate(
    plan: &ResourceHistoryCleanupPlan,
    state: &crate::State,
) -> ResourceResult<()> {
    idle(&plan.instance_id, state).await?;
    if plan.instance_revision
        != plans::instance_revision(&state.pool, &plan.instance_id).await?
    {
        return Err(invalid("instance changed since cleanup review"));
    }
    let root = root(&plan.instance_id, state).await?;
    let selected: HashSet<_> =
        plan.entries.iter().map(|entry| entry.id.as_str()).collect();
    let active_paths: HashMap<_, _> =
        ResourceHistory::backups_for_instance(&state.data, &plan.instance_id)
            .await?
            .into_iter()
            .filter_map(|(id, path)| path.map(|path| (id, path)))
            .collect();
    if plan.entries.iter().any(|entry| {
        !active_paths.get(entry.id.as_str()).is_some_and(|path| {
            entry.backup_relative_path.as_ref() == Some(path)
        })
    }) {
        return Err(invalid("backup reference changed since cleanup review"));
    }
    let retained_paths: HashSet<_> = active_paths
        .iter()
        .filter(|(id, _)| !selected.contains(id.as_str()))
        .map(|(_, path)| path_identity(path))
        .collect();
    let current_paths = crate::state::instances::adapters::sqlite::content_store_files::get_current_paths(&plan.instance_id, &state.pool)
        .await
        .map_err(|error| ResourceError::Database(error.to_string()))?;
    let current_paths: HashSet<_> = current_paths
        .into_iter()
        .map(|path| path_identity(&path))
        .collect();
    for file in &plan.files {
        let path = super::execution::checked_path(&root, &file.relative_path)?;
        let verified = match &file.history_id {
            Some(id) => {
                selected.contains(id.as_str())
                    && active_paths.get(id.as_str())
                        == Some(&file.relative_path)
            }
            None => file.exists && recognizable(&file.relative_path),
        };
        if !file.recognized
            || !verified
            || backup_exists(&path).await? != file.exists
        {
            return Err(invalid("backup file changed since cleanup review"));
        }
        if file.exists
            && !super::execution::matches_file(&path, &file.integrity).await?
        {
            return Err(invalid("backup file changed since cleanup review"));
        }
        let path_key = path_identity(&file.relative_path);
        if current_paths.contains(&path_key) {
            return Err(invalid(
                "backup is still referenced as current instance content",
            ));
        }
        if file.exists && retained_paths.contains(&path_key) {
            return Err(invalid(
                "backup is still required by another history entry",
            ));
        }
    }
    Ok(())
}

pub async fn execute(
    id: PlanId,
    revision: u32,
) -> ResourceResult<ResourceHistoryCleanupResult> {
    let state = crate::State::get().await?;
    execute_with_state(id, revision, &state).await
}

pub(crate) async fn execute_with_state(
    id: PlanId,
    revision: u32,
    state: &crate::State,
) -> ResourceResult<ResourceHistoryCleanupResult> {
    let _writer = state.acquire_install_db_permit().await?;
    let payload = ResourceHistoryCleanupPlans::open_payload(
        &state.data,
        id.as_str(),
        revision,
    )
    .await?
    .ok_or_else(|| invalid("cleanup plan expired or already executed"))?;
    let mut draft: CleanupDraft =
        crate::state::store::compatibility::decode_payload(&payload)?;
    let plan = draft.plan.clone();
    let _lock = state
        .lock_instance_content_exclusive(&plan.instance_id)
        .await;
    let consumed =
        ResourceHistoryCleanupPlans::consumed(&state.data, id.as_str()).await?;
    if consumed {
        return Err(invalid("cleanup plan already executed"));
    }
    let root = root(&plan.instance_id, state).await?;
    if !draft.moves.is_empty() {
        recover(&draft, &root).await?;
        return Err(invalid(
            "interrupted cleanup recovered; scan backups again",
        ));
    }
    validate(&plan, state).await?;
    for (index, file) in plan.files.iter().enumerate() {
        if !file.exists {
            continue;
        }
        let parent = file
            .relative_path
            .rsplit_once('/')
            .map(|(parent, _)| format!("{parent}/"))
            .unwrap_or_default();
        let temporary = format!(
            "{parent}.resource-cleanup-{}-{index}.old",
            plan.id.as_str()
        );
        let staging_path = super::execution::checked_path(&root, &temporary)?;
        if backup_exists(&staging_path).await? {
            return Err(invalid("cleanup staging path occupied"));
        }
        draft.moves.push(temporary);
    }
    if !draft.moves.is_empty() {
        ResourceHistoryCleanupPlans::save_progress(
            &state.data,
            id.as_str(),
            &serde_json::to_string(&draft)?,
        )
        .await?;
    }
    let commit = async {
        for (file, temporary) in draft.staged_files() {
            let path =
                super::execution::checked_path(&root, &file.relative_path)?;
            if !backup_exists(&path).await?
                || !super::execution::matches_file(&path, &file.integrity)
                    .await?
            {
                return Err(invalid("backup changed while cleaning"));
            }
            tokio::fs::rename(
                path,
                super::execution::checked_path(&root, temporary)?,
            )
            .await
            .map_err(|error| invalid(error.to_string()))?;
        }
        let (mut tx, tx_diagnostics) =
            crate::state::store::lock_diagnostics::begin(
                &state.pool,
                "BEGIN IMMEDIATE",
            )
            .await
            .map_err(crate::Error::from)?;
        for entry in &plan.entries {
            let history_id = &entry.id;
            ResourceHistory::retire_backup_in(
                &mut tx,
                history_id.as_str(),
                &plan.instance_id,
                entry.backup_relative_path.as_deref().ok_or_else(|| {
                    invalid("backup reference changed since cleanup review")
                })?,
            )
            .await?;
            crate::state::store::store_retained_refs::release(
                &mut *tx,
                &format!("resource-history:{}", history_id.as_str()),
            )
            .await?;
        }
        draft.committed = true;
        ResourceHistoryCleanupPlans::consume_in(
            &mut tx,
            id.as_str(),
            &serde_json::to_string(&draft)?,
        )
        .await?;
        for file in plan.files.iter().filter(|file| !file.exists) {
            let path =
                super::execution::checked_path(&root, &file.relative_path)?;
            if backup_exists(&path).await? {
                return Err(invalid(
                    "backup file changed since cleanup review",
                ));
            }
        }
        tx_diagnostics
            .observe("commit_wait", tx.commit())
            .await
            .map_err(crate::Error::from)?;
        tx_diagnostics.complete("committed");
        Ok::<_, ResourceError>(())
    }
    .await;
    if let Err(error) = commit {
        if !draft.moves.is_empty() {
            draft.committed = false;
            recover(&draft, &root).await?;
            draft.moves.clear();
            ResourceHistoryCleanupPlans::consume(
                &state.data,
                id.as_str(),
                &serde_json::to_string(&draft)?,
            )
            .await?;
        }
        return Err(error);
    }
    let mut result = ResourceHistoryCleanupResult {
        removed: vec![],
        failures: vec![],
    };
    for file in plan.files.iter().filter(|file| !file.exists) {
        result.removed.push(file.id.clone());
    }
    for (file, temporary) in draft.staged_files() {
        let outcome = async {
            let path = super::execution::checked_path(&root, temporary)?;
            if !backup_exists(&path).await?
                || !super::execution::matches_file(&path, &file.integrity)
                    .await?
            {
                return Err(invalid("backup changed while cleaning"));
            }
            tokio::fs::remove_file(&path)
                .await
                .map_err(|error| invalid(error.to_string()))?;
            Ok::<_, ResourceError>(())
        }
        .await;
        match outcome {
            Ok(()) => record_removed(&plan, file, &mut result.removed),
            Err(error) => {
                result.failures.push((file.id.clone(), error.to_string()))
            }
        }
    }
    if result.failures.is_empty() && !draft.moves.is_empty() {
        draft.moves.clear();
        ResourceHistoryCleanupPlans::save_payload(
            &state.data,
            id.as_str(),
            &serde_json::to_string(&draft)?,
        )
        .await?;
    }
    Ok(result)
}

fn record_removed(
    plan: &ResourceHistoryCleanupPlan,
    file: &ResourceBackupFile,
    removed: &mut Vec<HistoryId>,
) {
    removed.push(file.id.clone());
    let key = path_identity(&file.relative_path);
    removed.extend(plan.entries.iter().filter_map(|entry| {
        let path = entry.backup_relative_path.as_deref()?;
        (entry.id != file.id && path_identity(path) == key)
            .then(|| entry.id.clone())
    }));
}
