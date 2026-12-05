//! CurseForge modpack update managed.

use crate::api::curseforge::archive::{loader_type, looks_like_game_version};
use crate::api::curseforge::catalog::get_file;
use crate::api::curseforge::dto::{
    CurseForgeInstallResult, CurseForgeInstalledFile,
    CurseForgeModpackInstallRequest, CurseForgeModpackInstallResult,
};
use crate::api::curseforge::modpack::{
    get_modpack_expected_members_with_reporter, install_modpack_with_reporter,
};
use crate::api::curseforge::selection::persist_manual_download;
use crate::install::{InstallJobEventKind, InstallProgressReporter};
use crate::state::instances::commands::materialization_path_key;
use crate::state::{
    ContentProviderRef, ContentSourceKind, CurseForgeFileId,
    CurseForgeProjectId, EditInstance, InstanceLink,
};
use crate::util::fetch::sha1_file_async;
use crate::{ErrorKind, State};
use std::collections::{HashMap, HashSet};

#[cfg(all(test, not(feature = "tauri")))]
#[path = "managed_tests.rs"]
mod tests;

pub async fn update_managed_modpack(
    instance_id: &str,
    file_id: u32,
) -> crate::Result<CurseForgeModpackInstallResult> {
    update_managed_modpack_with_reporter(instance_id, file_id, None).await
}

pub(crate) async fn update_managed_modpack_with_reporter(
    instance_id: &str,
    file_id: u32,
    reporter: Option<InstallProgressReporter>,
) -> crate::Result<CurseForgeModpackInstallResult> {
    let state = State::get().await?;
    let metadata = crate::state::instances::commands::get_instance_metadata(
        instance_id,
        &state.pool,
    )
    .await?
    .ok_or_else(|| ErrorKind::InputError("Unknown instance".to_string()))?;
    let project_id = match &metadata.link {
        InstanceLink::CurseForgeModpack { project_id, .. } => {
            project_id.parse::<u32>().map_err(|_| {
                ErrorKind::InputError(
                    "Linked CurseForge project ID is invalid".to_string(),
                )
            })?
        }
        _ => {
            return Err(ErrorKind::InputError(format!(
                "Instance {instance_id} is not a managed CurseForge pack, or has been disconnected."
            ))
            .into());
        }
    };
    let members = crate::state::instances::adapters::sqlite::pack_members::get_pack_members(
        &metadata.applied_content_set.id,
        &state.pool,
    )
    .await?;
    if members.iter().any(|member| !member.reconciled) {
        return Err(ErrorKind::InputError(
            "CurseForge pack membership is not calibrated yet; refresh the content page while online before updating"
                .to_string(),
        )
        .into());
    }
    let expected = get_modpack_expected_members_with_reporter(
        project_id,
        file_id,
        reporter.as_ref(),
    )
    .await?;
    let pack_file = get_file(project_id, file_id).await?;
    let game_version = pack_file
        .game_versions
        .iter()
        .find(|value| looks_like_game_version(value))
        .cloned()
        .unwrap_or_else(|| metadata.applied_content_set.game_version.clone());
    let loader = pack_file
        .game_versions
        .iter()
        .find_map(|value| {
            loader_type(value).map(|_| value.to_ascii_lowercase())
        })
        .or_else(|| {
            Some(metadata.applied_content_set.loader.as_str().to_string())
        });
    let installed_releases = members
        .iter()
        .filter(|member| {
            member.materialization_state
                == crate::state::instances::PackMemberMaterializationState::Present
        })
        .filter_map(|member| {
            Some((
                member.provider_project_id.clone()?,
                member.provider_release_id.clone()?,
            ))
        })
        .collect::<HashSet<_>>();
    let manual_downloads = expected
        .members
        .iter()
        .filter(|member| member.required)
        .filter(|member| {
            !installed_releases.contains(&(
                member.project_id.to_string(),
                member.file_id.to_string(),
            ))
        })
        .filter_map(|member| member.manual_download.clone())
        .collect::<Vec<_>>();
    if !manual_downloads.is_empty() {
        for download in &manual_downloads {
            persist_manual_download(instance_id, download).await?;
        }
        if let Some(reporter) = &reporter {
            let events = manual_downloads
                .iter()
                .map(|download| InstallJobEventKind::ContentFileSkipped {
                    path: download.file_name.clone(),
                    reason: "CurseForge requires manual download".to_string(),
                    project_id: Some(download.project_id.to_string()),
                    version_id: Some(download.file_id.to_string()),
                    manual_url: download.website_url.clone(),
                })
                .collect();
            reporter.record_events(events).await?;
        }
        return Ok(CurseForgeModpackInstallResult {
            content: CurseForgeInstallResult {
                manual_downloads,
                ..CurseForgeInstallResult::default()
            },
            overrides_written: 0,
            minecraft_version: game_version,
            loader,
        });
    }

    let entries = crate::state::instances::adapters::sqlite::content_entries::get_content_entries(
        &metadata.applied_content_set.id,
        &state.pool,
    )
    .await?
    .into_iter()
    .filter_map(|entry| entry.file_id.map(|file_id| (entry.id, file_id)))
    .collect::<HashMap<_, _>>();
    let original_files =
        crate::state::instances::adapters::sqlite::files::get_instance_files(
            instance_id,
            &state.pool,
        )
        .await?;
    let files = original_files
        .iter()
        .map(|file| (file.id.clone(), file.relative_path.clone()))
        .collect::<HashMap<_, _>>();
    let backup = if reporter.is_none() {
        Some(
            create_curseforge_update_backup(
                &metadata, &members, &entries, &files, &state,
            )
            .await?,
        )
    } else {
        None
    };
    let result = match install_modpack_with_reporter(
        CurseForgeModpackInstallRequest {
            instance_id: instance_id.to_string(),
            project_id,
            file_id,
            install_optional: false,
            allow_target_change: true,
        },
        reporter,
    )
    .await
    {
        Ok(result) => result,
        Err(error) => {
            if let Some(backup) = &backup {
                rollback_curseforge_update(
                    instance_id,
                    &metadata,
                    &members,
                    backup,
                    &[],
                    &state,
                )
                .await?;
            }
            return Err(error);
        }
    };
    if !result.content.manual_downloads.is_empty()
        || !result.content.failed_downloads.is_empty()
    {
        if let Some(backup) = &backup {
            rollback_curseforge_update(
                instance_id,
                &metadata,
                &members,
                backup,
                &result.content.installed,
                &state,
            )
            .await?;
        }
        return Ok(result);
    }

    // `install_modpack_with_reporter` resolves the target manifest and writes
    // the resulting Minecraft/loader metadata before returning. Read that
    // committed content set so the reconciliation edit cannot overwrite a
    // newly selected loader version with the pre-update instance metadata.
    let updated_content_set =
        crate::state::instances::adapters::sqlite::content_sets::get_applied_content_set(
            instance_id,
            &state.pool,
        )
        .await?
        .ok_or_else(|| {
            ErrorKind::InputError(
                "Instance has no applied content set after CurseForge update"
                    .to_string(),
            )
        })?;

    let previous_target = (
        metadata.applied_content_set.game_version.clone(),
        metadata.applied_content_set.loader,
        metadata.applied_content_set.loader_version.clone(),
    );

    finalize_updated_content(
        instance_id,
        &metadata.applied_content_set.id,
        &members,
        &entries,
        &original_files,
        &expected,
        &result.content.installed,
        &state,
    )
    .await?;
    crate::api::instance::edit(
        instance_id,
        EditInstance {
            link: Some(InstanceLink::CurseForgeModpack {
                project_id: project_id.to_string(),
                version_id: file_id.to_string(),
            }),
            content_set_patch: Some(crate::state::AppliedContentSetPatch {
                source_kind: Some(ContentSourceKind::CurseForge),
                game_version: Some(updated_content_set.game_version.clone()),
                protocol_version: None,
                loader: Some(updated_content_set.loader),
                loader_version: Some(
                    updated_content_set.loader_version.clone(),
                ),
            }),
            ..EditInstance::default()
        },
    )
    .await?;
    if let Some(backup) = &backup
        && let Err(error) =
            crate::api::curseforge::ensure_target_runtime_installed(
                instance_id,
                Some(&previous_target),
                Some(&updated_content_set),
                None,
                crate::launcher::InstanceCompletionPolicy::FinalizeHere,
            )
            .await
    {
        rollback_curseforge_update(
            instance_id,
            &metadata,
            &members,
            backup,
            &result.content.installed,
            &state,
        )
        .await?;
        return Err(error);
    }
    Ok(result)
}

async fn finalize_updated_content(
    instance_id: &str,
    content_set_id: &str,
    members: &[crate::state::instances::PackMember],
    entries: &HashMap<String, String>,
    files: &[crate::state::InstanceFile],
    expected: &crate::api::curseforge::CurseForgePackExpectedContent,
    installed: &[CurseForgeInstalledFile],
    state: &State,
) -> crate::Result<()> {
    cleanup_replaced_members(
        instance_id,
        members,
        entries,
        files,
        expected,
        installed,
        state,
    )
    .await?;
    crate::state::sync_content_files(instance_id, state).await?;
    crate::state::instances::commands::reconcile_curseforge_members(
        instance_id,
        content_set_id,
        expected,
        state,
    )
    .await
}

async fn cleanup_replaced_members(
    instance_id: &str,
    members: &[crate::state::instances::PackMember],
    entries: &HashMap<String, String>,
    files: &[crate::state::InstanceFile],
    expected: &crate::api::curseforge::CurseForgePackExpectedContent,
    installed: &[CurseForgeInstalledFile],
    state: &State,
) -> crate::Result<()> {
    let targets = expected
        .members
        .iter()
        .map(|member| {
            (
                format!(
                    "curseforge:{}:{}",
                    member.project_id,
                    member.project_type.get_name()
                ),
                member,
            )
        })
        .collect::<HashMap<_, _>>();
    let installed_paths = installed
        .iter()
        .flat_map(|file| {
            [
                file.relative_path.clone(),
                format!("{}.disabled", file.relative_path),
            ]
        })
        .chain(
            expected
                .overrides
                .iter()
                .map(|file| file.expected_relative_path.clone()),
        )
        .map(|path| materialization_path_key(&path))
        .collect::<HashSet<_>>();
    for member in members {
        if matches!(
            member.override_kind,
            crate::state::instances::PackMemberOverrideKind::Version
                | crate::state::instances::PackMemberOverrideKind::Removed
        ) {
            continue;
        }
        let Some(file) = member
            .content_entry_id
            .as_ref()
            .and_then(|entry| entries.get(entry))
            .and_then(|id| files.iter().find(|file| &file.id == id))
        else {
            continue;
        };
        if let Some(target) = targets.get(&member.member_key) {
            if member.provider_release_id.as_deref()
                == Some(target.file_id.to_string().as_str())
            {
                continue;
            }
            if !installed.iter().any(|file| {
                file.project_id == target.project_id
                    && file.file_id == target.file_id
            }) {
                continue;
            }
            // A version can change without changing its filename. The installed
            // target is the replacement, even when its old index ID was reused.
            if materialization_path_key(&file.relative_path)
                == materialization_path_key(&target.expected_relative_path)
                || materialization_path_key(&file.relative_path)
                    == materialization_path_key(&format!(
                        "{}.disabled",
                        target.expected_relative_path
                    ))
            {
                continue;
            }
        }
        if installed_paths
            .contains(&materialization_path_key(&file.relative_path))
        {
            continue;
        }
        crate::state::instances::commands::remove_replaced_project_if_unchanged(
            instance_id, &file.relative_path, &file.sha1, file.size, state,
        ).await?;
    }
    Ok(())
}

pub(crate) struct CurseForgeUpdateBackup {
    pub(super) _directory: tempfile::TempDir,
    pub(super) files: Vec<(String, String, std::path::PathBuf)>,
}

pub(super) async fn create_curseforge_update_backup(
    metadata: &crate::state::InstanceMetadata,
    members: &[crate::state::instances::PackMember],
    entries: &HashMap<String, String>,
    files: &HashMap<String, String>,
    state: &State,
) -> crate::Result<CurseForgeUpdateBackup> {
    crate::util::io::create_dir_all(&state.directories.caches_dir()).await?;
    let directory = tempfile::Builder::new()
        .prefix("curseforge-pack-update-")
        .tempdir_in(state.directories.caches_dir())?;
    let instance_path = state.directories.instance_game_dir(&metadata.instance);
    let mut backups = Vec::new();
    for member in members {
        let Some(entry_id) = member.content_entry_id.as_ref() else {
            continue;
        };
        let Some(file_id) = entries.get(entry_id) else {
            continue;
        };
        let Some(relative_path) = files.get(file_id) else {
            continue;
        };
        let source = instance_path.join(relative_path);
        if !source.is_file() {
            continue;
        }
        let backup_path = directory
            .path()
            .join(format!("{}.backup", uuid::Uuid::new_v4()));
        tokio::fs::copy(&source, &backup_path).await?;
        backups.push((
            member.member_key.clone(),
            relative_path.clone(),
            backup_path,
        ));
    }
    Ok(CurseForgeUpdateBackup {
        _directory: directory,
        files: backups,
    })
}

pub(super) async fn rollback_curseforge_update(
    instance_id: &str,
    metadata: &crate::state::InstanceMetadata,
    old_members: &[crate::state::instances::PackMember],
    backup: &CurseForgeUpdateBackup,
    installed: &[CurseForgeInstalledFile],
    state: &State,
) -> crate::Result<()> {
    let instance_path = state.directories.instance_game_dir(&metadata.instance);
    let old_paths = backup
        .files
        .iter()
        .map(|(_, relative_path, _)| relative_path.as_str())
        .collect::<HashSet<_>>();
    for installed_file in installed {
        if old_paths.contains(installed_file.relative_path.as_str()) {
            continue;
        }
        crate::state::instances::commands::remove_project(
            instance_id,
            &installed_file.relative_path,
            state,
        )
        .await?;
    }
    for (member_key, relative_path, backup_path) in &backup.files {
        let destination = instance_path.join(relative_path);
        if let Some(parent) = destination.parent() {
            crate::util::io::create_dir_all(parent).await?;
        }
        tokio::fs::copy(backup_path, &destination).await?;
        let Some(member) = old_members
            .iter()
            .find(|member| member.member_key == *member_key)
        else {
            continue;
        };
        let (Some(project_id), Some(file_id)) = (
            member.provider_project_id.as_deref(),
            member.provider_release_id.as_deref(),
        ) else {
            continue;
        };
        let provider_ref = ContentProviderRef::CurseForge {
            project_id: CurseForgeProjectId::new(project_id.parse().map_err(
                |_| {
                    ErrorKind::InputError(
                        "Stored CurseForge project ID is invalid".to_string(),
                    )
                },
            )?)?,
            file_id: Some(CurseForgeFileId::new(file_id.parse().map_err(
                |_| {
                    ErrorKind::InputError(
                        "Stored CurseForge file ID is invalid".to_string(),
                    )
                },
            )?)?),
        };
        let (size, sha1) = sha1_file_async(&destination).await?;
        crate::state::record_project_file_atomic(
            instance_id,
            relative_path,
            &sha1,
            size,
            member.project_type,
            ContentSourceKind::CurseForge,
            crate::state::instances::ContentOwnershipKind::PackManaged,
            Some(&provider_ref),
            true,
            None,
            state,
        )
        .await?;
    }

    let current_members = crate::state::instances::adapters::sqlite::pack_members::get_pack_members(
        &metadata.applied_content_set.id,
        &state.pool,
    )
    .await?;
    {
        let _instance_lock = state.lock_instance_content(instance_id).await;
        let (mut tx, tx_diagnostics) =
            crate::state::store::lock_diagnostics::begin(
                &state.pool,
                "BEGIN IMMEDIATE",
            )
            .await?;
        let old_keys = old_members
            .iter()
            .map(|member| member.member_key.as_str())
            .collect::<HashSet<_>>();
        for member in current_members {
            if !old_keys.contains(member.member_key.as_str()) {
                crate::state::instances::adapters::sqlite::pack_members::delete_pack_member_in_transaction(
                    &member.id,
                    &mut tx,
                )
                .await?;
            }
        }
        for old_member in old_members {
            let current_entry_id = crate::state::instances::adapters::sqlite::pack_members::find_member_entry_id(
                &metadata.applied_content_set.id,
                &old_member.member_key,
                &mut *tx,
            )
            .await?;
            let mut restored_member = old_member.clone();
            if current_entry_id.is_some() {
                restored_member.content_entry_id = current_entry_id;
            }
            crate::state::instances::adapters::sqlite::pack_members::upsert_pack_member_in_transaction(
                &restored_member,
                &mut tx,
            )
            .await?;
        }
        crate::state::instances::adapters::sqlite::content_sets::bump_content_set_revision_in_transaction(
            &metadata.applied_content_set.id,
            &mut tx,
        )
        .await?;
        tx_diagnostics.observe("commit_wait", tx.commit()).await?;
        tx_diagnostics.complete("committed");
    }
    crate::api::instance::edit(
        instance_id,
        EditInstance {
            link: Some(metadata.link.clone()),
            content_set_patch: Some(crate::state::AppliedContentSetPatch {
                source_kind: Some(metadata.applied_content_set.source_kind),
                game_version: Some(
                    metadata.applied_content_set.game_version.clone(),
                ),
                protocol_version: Some(
                    metadata.applied_content_set.protocol_version,
                ),
                loader: Some(metadata.applied_content_set.loader),
                loader_version: Some(
                    metadata.applied_content_set.loader_version.clone(),
                ),
            }),
            ..EditInstance::default()
        },
    )
    .await?;
    Ok(())
}
