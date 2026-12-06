// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::sync_content_files::instance_content_root;
use crate::resources::ArtifactIntegrity;
use crate::resources::execution::{checked_path, matches_file};
use crate::state::State;
use crate::state::store::{
    content_file_fingerprints::ContentFileFingerprints,
    content_file_operations as journals,
};
use crate::util::io;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[cfg(test)]
#[path = "content_file_operations_tests.rs"]
mod tests;

#[derive(Serialize, Deserialize)]
struct FileMove {
    original: String,
    destination: String,
    integrity: ArtifactIntegrity,
}

#[derive(Serialize, Deserialize)]
struct Journal {
    #[serde(
        default = "crate::state::store::compatibility::legacy_protocol",
        alias = "schemaVersion"
    )]
    schema_version: u32,
    #[serde(default)]
    schematic: Option<super::install_schematic::Publication>,
    root: String,
    delete: bool,
    files: Vec<FileMove>,
}

fn recovery_error(message: impl Into<String>) -> crate::Error {
    crate::ErrorKind::InputError(message.into()).into()
}

/// Caller holds the instance lock through publication and the database commit.
pub(super) async fn prepare(
    state: &State,
    instance_id: &str,
    root: &Path,
    paths: Vec<(String, String)>,
    delete: bool,
    _access: crate::install::critical_section::WriteAccess<'_>,
) -> crate::Result<()> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    let cache_generation = state.resource_cache().generation().await;
    recover(state, instance_id, root).await?;
    let mut files = Vec::new();
    for (original, destination) in paths {
        if original == destination {
            continue;
        }
        let target = checked_path(root, &destination)?;
        if tokio::fs::try_exists(&target).await? {
            return Err(recovery_error(format!(
                "Content destination already exists: {destination}"
            )));
        }
        let previous = ContentFileFingerprints::get_current(
            &state.data,
            instance_id,
            &original,
        )
        .await?;
        let resolved = state
            .file_fingerprints
            .resolve_scan(
                root,
                &original,
                previous.as_ref(),
                false,
                &tokio_util::sync::CancellationToken::new(),
            )
            .await
            .map_err(crate::ErrorKind::ResourceError)?;
        if let Some(record) = &resolved.record {
            ContentFileFingerprints::set_current_at(
                &state.data,
                instance_id,
                record,
                cache_generation,
            )
            .await?;
        }
        files.push(FileMove {
            original,
            destination,
            integrity: resolved.identity.integrity,
        });
    }
    let journal = Journal {
        schema_version: 1,
        schematic: None,
        root: io::canonicalize(root)?.to_string_lossy().into_owned(),
        delete,
        files,
    };
    journals::set(&state.data, instance_id, &serde_json::to_string(&journal)?)
        .await?;
    Ok(())
}

/// Publishes no files until the full source identity has been durably recorded.
pub(super) async fn prepare_schematic(
    state: &State,
    instance_id: &str,
    root: &Path,
    publication: &super::install_schematic::Publication,
) -> crate::Result<()> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    let journal = Journal {
        schema_version: 1,
        root: io::canonicalize(root)?.to_string_lossy().into_owned(),
        delete: false,
        files: Vec::new(),
        schematic: Some(publication.clone()),
    };
    journals::set(&state.data, instance_id, &serde_json::to_string(&journal)?)
        .await
}

/// Used only when noclobber publication failed, while the instance lock is held.
pub(super) async fn discard_schematic(
    state: &State,
    instance_id: &str,
) -> crate::Result<()> {
    if let Some((payload, false)) =
        journals::get(&state.data, instance_id).await?
    {
        let journal: Journal =
            crate::state::store::compatibility::decode_payload(&payload)?;
        if journal.schematic.is_some() {
            journals::remove(&state.data, instance_id, &payload).await?;
        }
    }
    Ok(())
}

pub(super) async fn publish(
    state: &State,
    instance_id: &str,
    root: &Path,
    _access: crate::install::critical_section::WriteAccess<'_>,
) -> crate::Result<()> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    let (payload, _) = journals::get(&state.data, instance_id)
        .await?
        .ok_or_else(|| {
            recovery_error("Content operation journal disappeared")
        })?;
    let journal: Journal =
        crate::state::store::compatibility::decode_payload(&payload)?;
    for file in journal.files {
        let original = checked_path(root, &file.original)?;
        let destination = checked_path(root, &file.destination)?;
        let previous = ContentFileFingerprints::get_current(
            &state.data,
            instance_id,
            &file.original,
        )
        .await?;
        let current = state
            .file_fingerprints
            .resolve_scan(
                root,
                &file.original,
                previous.as_ref(),
                false,
                &tokio_util::sync::CancellationToken::new(),
            )
            .await
            .map_err(crate::ErrorKind::ResourceError)?;
        if !crate::resources::identity::exact_integrity(
            &current.identity.integrity,
            &file.integrity,
        ) || tokio::fs::try_exists(&destination).await?
        {
            return Err(recovery_error(format!(
                "Content changed before file operation: {}",
                file.original
            )));
        }
        io::rename_or_move(original, destination).await?;
    }
    Ok(())
}

pub(super) use crate::state::store::content_file_operations::mark_committed;

/// Roll back interrupted moves, finish committed cleanup, or restore a published
/// schematic and its source metadata before any filesystem reconciliation.
pub(super) async fn recover(
    state: &State,
    instance_id: &str,
    root: &Path,
) -> crate::Result<()> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    let Some((payload, committed)) =
        journals::get(&state.data, instance_id).await?
    else {
        return Ok(());
    };
    if crate::state::instance_has_running_process(instance_id, state).await? {
        return Err(recovery_error(
            "File recovery deferred while the instance is running",
        ));
    }
    let journal: Journal =
        crate::state::store::compatibility::decode_payload(&payload)?;
    if io::canonicalize(root)? != io::canonicalize(&journal.root)? {
        return Err(recovery_error(
            "Instance directory changed before content recovery",
        ));
    }
    if let Some(publication) = &journal.schematic {
        let destination = checked_path(root, &publication.relative_path)?;
        if !committed && tokio::fs::try_exists(&destination).await? {
            if !matches_file(&destination, &publication.artifact.integrity)
                .await?
            {
                return Err(recovery_error(
                    "Published schematic changed before recovery",
                ));
            }
            super::install_schematic::commit_publication(
                state,
                instance_id,
                publication,
            )
            .await?;
        }
        let staging = checked_path(root, &publication.staging_path)?;
        if tokio::fs::try_exists(&staging).await? {
            if !matches_file(&staging, &publication.artifact.integrity).await? {
                return Err(recovery_error(
                    "Schematic staging file changed before recovery",
                ));
            }
            io::remove_file(staging).await?;
        }
        journals::remove(&state.data, instance_id, &payload).await?;
        return Ok(());
    }
    for file in journal.files.iter().rev() {
        let original = checked_path(root, &file.original)?;
        let destination = checked_path(root, &file.destination)?;
        if committed {
            if !journal.delete {
                ContentFileFingerprints::transfer(
                    &state.data,
                    instance_id,
                    &file.original,
                    &file.destination,
                    root,
                    &file.integrity,
                )
                .await?;
            }
            if journal.delete && tokio::fs::try_exists(&destination).await? {
                if !matches_file(&destination, &file.integrity).await? {
                    return Err(recovery_error(format!(
                        "Deleted content staging file changed: {}",
                        file.destination
                    )));
                }
                io::remove_file(destination).await?;
            }
        } else if tokio::fs::try_exists(&destination).await? {
            if tokio::fs::try_exists(&original).await?
                || !matches_file(&destination, &file.integrity).await?
            {
                return Err(recovery_error(format!(
                    "Content recovery conflict: {}",
                    file.original
                )));
            }
            io::rename_or_move(destination, original).await?;
        } else if !matches_file(&original, &file.integrity).await? {
            return Err(recovery_error(format!(
                "Original content could not be recovered: {}",
                file.original
            )));
        }
    }
    journals::remove(&state.data, instance_id, &payload).await?;
    Ok(())
}

/// A committed journal has no changes to roll back after its owned profile
/// was deleted. Uncommitted work and external roots still require recovery.
pub(super) async fn recover_before_instance_removal(
    state: &State,
    instance_id: &str,
    root: &Path,
    missing_managed_profile: bool,
) -> crate::Result<()> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    if !missing_managed_profile {
        return recover(state, instance_id, root).await;
    }
    let Some((payload, committed)) =
        journals::get(&state.data, instance_id).await?
    else {
        return Ok(());
    };
    if !committed {
        return Err(recovery_error(
            "The instance has unfinished file recovery. Restore its directory before deleting it.",
        ));
    }
    let journal: Journal =
        crate::state::store::compatibility::decode_payload(&payload)?;
    let recorded = Path::new(&journal.root);
    let same_root = match (root.parent(), recorded.parent()) {
        (Some(parent), Some(recorded_parent)) => {
            io::canonicalize(parent)? == io::canonicalize(recorded_parent)?
                && root.file_name() == recorded.file_name()
        }
        _ => false,
    };
    if !same_root {
        return Err(recovery_error(
            "Instance directory changed before content recovery",
        ));
    }
    journals::remove(&state.data, instance_id, &payload).await
}

pub(super) async fn rollback_error(
    state: &State,
    instance_id: &str,
    root: &Path,
    error: crate::Error,
    _access: crate::install::critical_section::WriteAccess<'_>,
) -> crate::Error {
    match recover(state, instance_id, root).await {
        Ok(()) => error,
        Err(recovery) => recovery_error(format!(
            "{error}; content recovery requires retry: {recovery}"
        )),
    }
}

pub(super) async fn finish(state: &State, instance_id: &str, root: &Path) {
    if let Err(error) = recover(state, instance_id, root).await {
        tracing::warn!(%instance_id, %error, "Committed content operation cleanup deferred");
    }
}

pub(crate) async fn recover_content_file_operations_for_instance(
    state: &State,
    instance_id: &str,
) -> crate::Result<()> {
    let _maintenance =
        crate::api::instance::lock_instance_maintenance(instance_id).await;
    if crate::state::instance_has_running_process(instance_id, state).await? {
        return Ok(());
    }
    let expected = journals::get(&state.data, instance_id).await?;
    if expected.is_none() {
        return Ok(());
    }
    let _lock = state
        .lock_instance_content_with_timeout(
            instance_id,
            std::time::Duration::from_secs(20),
        )
        .await?;
    let scope = super::resolve_content_scope(instance_id, None, state).await?;
    let root = instance_content_root(&state.directories, &scope.instance)?;
    if journals::get(&state.data, instance_id).await? != expected {
        return Ok(());
    }
    recover(state, instance_id, &root).await
}

pub(crate) async fn recover_content_file_operations(
    state: &State,
) -> crate::Result<()> {
    for instance_id in journals::get_instance_ids(&state.data).await? {
        if let Err(error) =
            recover_content_file_operations_for_instance(state, &instance_id)
                .await
        {
            tracing::warn!(%instance_id,%error,"One file recovery remains pending; other instances continue");
        }
    }
    Ok(())
}
