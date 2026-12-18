// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use crate::state::instances::adapters::sqlite::instance_rows;
use crate::state::instances::config_sync;
use crate::state::{Instance, State};
use crate::util::io;
use cap_fs_ext::{DirExt, MetadataExt};
use cap_std::fs::Dir;
use sha2::{Digest, Sha256};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
enum Removal<'a> {
    Internal,
    PreserveExternalFiles,
    AbandonedModpack,
    Confirmed(Option<&'a str>),
}

pub(crate) async fn remove_instance(
    instance_id: &str,
    state: &State,
) -> crate::Result<()> {
    remove_instance_with_policy(instance_id, state, Removal::Internal).await
}

pub(crate) async fn remove_instance_preserving_external_files(
    instance_id: &str,
    state: &State,
) -> crate::Result<()> {
    remove_instance_with_policy(
        instance_id,
        state,
        Removal::PreserveExternalFiles,
    )
    .await
}

pub(crate) async fn remove_abandoned_modpack_instance(
    instance_id: &str,
    state: &State,
) -> crate::Result<()> {
    remove_instance_with_policy(instance_id, state, Removal::AbandonedModpack)
        .await
}

pub(crate) async fn preview_instance_removal(
    instance_id: &str,
    state: &State,
) -> crate::Result<Option<String>> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    let Some(instance) =
        instance_rows::get_instance_by_id(instance_id, &state.pool).await?
    else {
        return Ok(None);
    };
    missing_profile_confirmation(&instance, state).await
}

pub(crate) async fn remove_confirmed_instance(
    instance_id: &str,
    state: &State,
    missing_profile: Option<&str>,
) -> crate::Result<()> {
    remove_instance_with_policy(
        instance_id,
        state,
        Removal::Confirmed(missing_profile),
    )
    .await
}

async fn remove_instance_with_policy(
    instance_id: &str,
    state: &State,
    removal: Removal<'_>,
) -> crate::Result<()> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    let interactive = matches!(removal, Removal::Confirmed(_));
    let _admission = if interactive {
        crate::install::runner::interactive_content_guard(state, instance_id)
            .await?
    } else {
        None
    };
    let _maintenance_guard =
        crate::api::instance::lock_instance_maintenance(instance_id).await;
    if crate::state::instance_has_running_process(instance_id, state).await? {
        return Err(crate::ErrorKind::InputError(
            "Cannot remove files while the instance is running".into(),
        )
        .into());
    }
    if interactive
        && crate::api::instance::has_active_instance_operation(instance_id)
    {
        return Err(crate::ErrorKind::InputError(
            "Wait for the active backup operation before removing this instance".into(),
        ).into());
    }
    let record_only = matches!(removal, Removal::Confirmed(Some(_)));
    if matches!(removal, Removal::Confirmed(None))
        && preview_instance_removal(instance_id, state)
            .await?
            .is_some()
    {
        return Err(profile_changed());
    }
    if !record_only {
        crate::api::instance::begin_instance_deletion(instance_id, state)
            .await?;
    }
    state.content_refresh.invalidate(instance_id).await;
    let result =
        remove_instance_files_and_state_checked(instance_id, state, removal)
            .await;
    if record_only {
        return result;
    }
    if let Err(error) = result {
        if let Err(cancel_error) =
            crate::api::instance::cancel_instance_deletion(instance_id, state)
                .await
        {
            tracing::warn!(
                instance_id,
                %cancel_error,
                "Failed to clear pending backup deletion marker"
            );
        }
        return Err(error);
    }
    crate::api::instance::delete_instance_backups(instance_id, state).await
}

#[cfg(test)]
async fn remove_instance_files_and_state(
    instance_id: &str,
    state: &State,
    preserve_external_files: bool,
) -> crate::Result<()> {
    remove_instance_files_and_state_checked(
        instance_id,
        state,
        if preserve_external_files {
            Removal::PreserveExternalFiles
        } else {
            Removal::Internal
        },
    )
    .await
}

async fn remove_instance_files_and_state_checked(
    instance_id: &str,
    state: &State,
    removal: Removal<'_>,
) -> crate::Result<()> {
    let _synced_options_lock = state.lock_synced_options().await;
    let _instance_lock = state.lock_instance_content(instance_id).await;

    let Some(instance) =
        instance_rows::get_instance_by_id(instance_id, &state.pool).await?
    else {
        // The external-instance watcher can remove a record while a stale
        // library view still has its delete dialog open. Deletion is
        // idempotent, so finish cleanup successfully instead of surfacing a
        // spurious "Unknown instance" error.
        tracing::debug!(instance_id, "Instance was already removed");
        forget_sync_rows(instance_id, state).await;
        forget_derived_rows(instance_id, state.resource_cache()).await;
        return Ok(());
    };

    let managed_path = state.directories.instances_dir().join(&instance.path);
    let missing_managed_profile = if let Removal::Confirmed(expected) = removal
    {
        verify_profile_confirmation(&instance, state, expected).await?
    } else {
        has_managed_profile(&instance)
            && managed_profile_is_missing(
                &managed_path,
                &state.directories.instances_dir(),
            )
            .await?
    };
    if matches!(removal, Removal::AbandonedModpack)
        && (!missing_managed_profile
            || instance.install_stage
                != crate::state::InstanceInstallStage::MinecraftInstalling
            || instance.last_played.is_some()
            || instance.submitted_time_played != 0
            || instance.recent_time_played != 0)
    {
        return Err(crate::ErrorKind::InputError(
            "The previous install still has an instance. Review it in the library before removing it and retrying the installation.".into(),
        ).into());
    }
    crate::state::store::compatibility::ensure_instance_supported(
        &state.pool,
        instance_id,
    )
    .await?;
    super::content_file_operations::recover_before_instance_removal(
        state,
        instance_id,
        &super::instance_full_path(state, &instance),
        missing_managed_profile,
    )
    .await?;

    // Directly associated instances have no Axolotl profile directory. Their
    // version directory is the instance itself, so removal deliberately
    // deletes the externally managed content in place. Keep the shared
    // `.minecraft` root (assets/libraries/other versions) intact.
    let path = if matches!(removal, Removal::PreserveExternalFiles)
        || instance.symlink_target.is_some()
    {
        managed_path
    } else if instance.is_direct_linked() {
        crate::launcher::DirectLinkedLaunch::from_instance(&instance)?
            .ok_or_else(|| {
                crate::ErrorKind::LauncherError(
                    "Direct instance link metadata is incomplete".to_string(),
                )
            })?
            .stored_version_dir()
    } else if let Some(game_dir_override) = instance
        .game_dir_override
        .as_deref()
        .map(PathBuf::from)
        .filter(|path| is_version_isolated_game_dir(path))
    {
        // New instances created against a configured `.minecraft` root use
        // a private `versions/<name>` directory. Remove that external
        // directory when the instance is deleted, while preserving shared
        // (non-isolated) overrides for backwards compatibility.
        game_dir_override
    } else {
        managed_path
    };
    crate::state::store::recovery_documents::ensure_removal_supported(
        &state.pool,
        instance_id,
        missing_managed_profile,
    )
    .await?;
    let record_only = matches!(removal, Removal::Confirmed(Some(_)));
    if record_only {
        crate::state::store::recovery_documents::detach_instance_before_removal(&state.pool, instance_id).await?;
    } else {
        crate::state::store::recovery_documents::preserve_instance_before_removal(
            &state.pool,
            instance_id,
            &path,
        )
        .await?;
    }
    // Fence both recovery copies before the first destructive file operation.
    // A failed deletion retains its intent and the previous shards for inspection.
    let revision =
        crate::state::instances::adapters::sqlite::manifest_rows::revision(
            &state.pool,
            instance_id,
        )
        .await?;
    if let Removal::Confirmed(expected) = removal {
        verify_profile_confirmation(&instance, state, expected).await?;
    }
    if record_only {
        crate::state::instances::manifest::tombstone_preserving_backups(
            &state.directories,
            &state.pool,
            instance_id,
            revision,
        )
        .await?;
    } else {
        crate::state::instances::manifest::tombstone(
            &state.directories,
            &state.pool,
            instance_id,
            revision,
        )
        .await?;
    }

    let watched_path = crate::launcher::linked_game_dir(&instance)
        .or_else(|| instance.linked_dot_minecraft.as_deref().map(PathBuf::from))
        .unwrap_or_else(|| state.directories.instance_game_dir(&instance));
    crate::state::instances::watcher::unwatch_instance_folder(
        &instance.path,
        &watched_path,
        &state.file_watcher,
    )
    .await;
    if !record_only {
        crate::api::instance::remove_generated_instance_files(
            instance_id,
            state,
        )
        .await?;
        io::remove_dir_all(&path).await?;
    }
    instance_rows::delete_instance_by_id(
        &instance.id,
        &state.pool,
        missing_managed_profile,
    )
    .await?;
    let jobs = match crate::install::store::mark_instance_deleted(
        instance_id,
        state,
    )
    .await
    {
        Ok(jobs) => jobs,
        Err(error) => {
            tracing::warn!(instance_id, %error, "Could not annotate task history for removed instance");
            Vec::new()
        }
    };
    forget_sync_rows(&instance.id, state).await;
    forget_derived_rows(&instance.id, state.resource_cache()).await;
    if !record_only {
        config_sync::remove_config_file(&state.directories, &instance.path)
            .await?;
    }
    for job in jobs {
        if let Err(error) =
            crate::install::events::emit_install_job(&job.snapshot()).await
        {
            tracing::warn!(
                "Failed to emit deleted instance download state: {error}"
            );
        }
    }

    Ok(())
}

fn profile_changed() -> crate::Error {
    crate::ErrorKind::InputError(
        "The instance folder or storage changed. Review the removal again."
            .into(),
    )
    .into()
}

async fn verify_profile_confirmation(
    instance: &Instance,
    state: &State,
    expected: Option<&str>,
) -> crate::Result<bool> {
    let current = missing_profile_confirmation(instance, state).await?;
    if current.as_deref() != expected {
        return Err(profile_changed());
    }
    Ok(current.is_some())
}

fn has_managed_profile(instance: &Instance) -> bool {
    !instance.is_direct_linked()
        && instance.symlink_target.is_none()
        && instance.game_dir_override.is_none()
}

async fn missing_profile_confirmation(
    instance: &Instance,
    state: &State,
) -> crate::Result<Option<String>> {
    if !has_managed_profile(instance) {
        return Ok(None);
    }
    let instances = state.directories.instances_dir();
    let profile = io::safe_relative_join(&instances, &instance.path)?;
    if profile.parent() != Some(instances.as_path())
        || instance.path.contains(['/', '\\'])
    {
        return Err(crate::ErrorKind::InputError(
            "The instance folder is outside managed storage".into(),
        )
        .into());
    }
    let settings = state.directories.settings_dir.clone();
    let storage = state.directories.config_dir.clone();
    let Some(identity) = tokio::task::spawn_blocking(move || {
        probe_managed_profile(&settings, &storage, &profile)
    })
    .await
    .map_err(std::io::Error::other)??
    else {
        return Ok(None);
    };
    let evidence = serde_json::to_vec(&(
        &instance.id,
        &instance.created,
        &instance.path,
        identity,
    ))?;
    Ok(Some(format!("{:x}", Sha256::digest(evidence))))
}

type DirectoryIdentity = [u64; 2];

fn probe_managed_profile(
    settings: &Path,
    storage: &Path,
    profile: &Path,
) -> crate::Result<Option<(DirectoryIdentity, Option<DirectoryIdentity>)>> {
    let open = |path: &Path| {
        Dir::open_ambient_dir(path, cap_std::ambient_authority())
            .map_err(|error| storage_error(path, error))
    };
    let root = open(storage)?;
    let root_metadata = root
        .dir_metadata()
        .map_err(|error| storage_error(storage, error))?;
    let root_id = [root_metadata.dev(), root_metadata.ino()];
    let profiles = profile.parent().expect("checked managed folder");
    let profiles_name = crate::state::INSTANCES_FOLDER_NAME;
    match root.symlink_metadata(profiles_name) {
        Ok(metadata) => validate_managed_directory(&metadata, profiles)?,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let settings_metadata = open(settings)?
                .dir_metadata()
                .map_err(|error| storage_error(settings, error))?;
            if [settings_metadata.dev(), settings_metadata.ino()] == root_id {
                return Ok(Some((root_id, None)));
            }
            return Err(storage_error(profiles, error));
        }
        Err(error) => return Err(storage_error(profiles, error)),
    }
    let directory = root
        .open_dir_nofollow(profiles_name)
        .map_err(|error| storage_error(profiles, error))?;
    let metadata = directory
        .dir_metadata()
        .map_err(|error| storage_error(profiles, error))?;
    validate_managed_directory(&metadata, profiles)?;
    let name = profile.file_name().expect("checked managed folder");
    match directory.symlink_metadata(name) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let mut entries = directory
                .entries()
                .map_err(|error| storage_error(profiles, error))?;
            entries
                .next()
                .transpose()
                .map_err(|error| storage_error(profiles, error))?;
            Ok(Some((root_id, Some([metadata.dev(), metadata.ino()]))))
        }
        Err(error) => Err(io::IOError::with_path(error, profile).into()),
        Ok(metadata) => {
            validate_managed_directory(&metadata, profile)?;
            Ok(None)
        }
    }
}

fn validate_managed_directory(
    metadata: &cap_std::fs::Metadata,
    path: &Path,
) -> crate::Result<()> {
    #[cfg(windows)]
    if cap_std::fs::MetadataExt::file_attributes(metadata) & 0x400 != 0 {
        return Err(crate::ErrorKind::InputError(format!(
            "The folder at {} is a directory link or reparse point",
            path.display()
        ))
        .into());
    }
    if !metadata.is_dir() || metadata.is_symlink() {
        return Err(crate::ErrorKind::InputError(format!(
            "The folder at {} is a link or is not a directory",
            path.display()
        ))
        .into());
    }
    Ok(())
}

fn storage_error(path: &Path, error: std::io::Error) -> crate::Error {
    crate::ErrorKind::InputError(format!(
        "Cannot verify the instance storage at {}. Check that the drive is connected and the folder is accessible. {error}",
        path.display(),
    )).into()
}

async fn forget_sync_rows(instance_id: &str, state: &State) {
    if let Err(error) =
        crate::state::sync_state::forget_instance(state, instance_id).await
    {
        tracing::warn!(instance_id, %error, "Independent sync cleanup deferred");
    }
}

/// A missing profile can be forgotten only while its storage is reachable.
async fn managed_profile_is_missing(
    profile: &Path,
    instances: &Path,
) -> crate::Result<bool> {
    match tokio::fs::symlink_metadata(profile).await {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let availability = match tokio::fs::read_dir(instances).await {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    match tokio::fs::symlink_metadata(instances).await {
                        Err(missing)
                            if missing.kind()
                                == std::io::ErrorKind::NotFound =>
                        {
                            let content_root =
                                instances.parent().unwrap_or(instances);
                            tokio::fs::read_dir(content_root).await
                        }
                        _ => Err(error),
                    }
                }
                result => result,
            };
            let _entries = availability.map_err(|error| {
                    crate::ErrorKind::InputError(format!(
                        "Cannot check the instance storage at {}: {error}. Reconnect the drive or check the launcher data directory in Settings, then try again.",
                        instances.display()
                    ))
                })?;
            Ok(true)
        }
        Err(error) => Err(io::IOError::with_path(error, profile).into()),
    }
}

fn is_version_isolated_game_dir(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        == Some("versions")
}

/// Drops the derived rows this instance owned. They moved to a database of
/// their own, so the foreign keys that used to cascade with the instance no
/// longer exist and this deletion is what removes them. Removing them again
/// costs nothing, which is what makes the call safe on a retry, and a derived
/// record is worth less than the deletion itself, so a failure is a warning.
pub(crate) async fn forget_derived_rows(
    instance_id: &str,
    derived: &crate::resources::cache::ResourceCache,
) {
    use crate::state::store::content_refresh_pack::ContentRefreshPacks;
    use crate::state::store::content_refresh_scan_failures::ContentRefreshScanFailures;

    if let Err(error) =
        ContentRefreshPacks::forget_instance(derived, instance_id).await
    {
        tracing::warn!(
            instance_id,
            %error,
            "Failed to drop the saved pack metadata of a deleted instance"
        );
    }
    if let Err(error) =
        ContentRefreshScanFailures::forget_instance(derived, instance_id).await
    {
        tracing::warn!(
            instance_id,
            %error,
            "Failed to drop the scan failures of a deleted instance"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::store::content_refresh_pack::{
        ContentRefreshPacks, PackKey, PackRecord,
    };
    use crate::state::store::content_refresh_scan_failures::{
        ContentRefreshScanFailures, ScanFailureKey, ScanFailureRecord,
    };
    use std::sync::Arc;

    async fn state_with_one_instance() -> (tempfile::TempDir, Arc<State>) {
        let temp = tempfile::tempdir().unwrap();
        let directories = crate::state::DirectoryInfo {
            settings_dir: temp.path().into(),
            config_dir: temp.path().into(),
            app_identifier: "remove-instance-test".into(),
        };
        std::fs::create_dir_all(directories.instances_dir().join("example"))
            .unwrap();
        let pool = crate::state::store::databases::open(temp.path())
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO instances(id, path, name, install_stage, launcher_feature_version, created, modified)
                VALUES ('instance', 'example', 'Example', 'installed', 'none', 1, 1);
             INSERT INTO instance_content_sets(id, instance_id, name, source_kind, status, game_version, loader, created, modified)
                VALUES ('set', 'instance', 'Main', 'local', 'available', '1.21', 'fabric', 1, 1);
             UPDATE instances SET applied_content_set_id = 'set' WHERE id = 'instance';",
        )
        .execute(&pool)
        .await
        .unwrap();
        let state = crate::state::test_state(directories, pool).await.unwrap();
        (temp, state)
    }

    async fn record_file_journal(state: &State, root: &Path, committed: bool) {
        let payload = serde_json::json!({
            "root": io::canonicalize(root).unwrap().to_string_lossy(),
            "delete": true,
            "files": [{
                "original": "mods/previous.jar",
                "destination": "mods/previous.jar.removing",
                "integrity": { "size": 1, "hashes": [] }
            }]
        })
        .to_string();
        crate::state::store::content_file_operations::set(
            &state.data,
            "instance",
            &payload,
        )
        .await
        .unwrap();
        if committed {
            let mut tx = state.pool.begin().await.unwrap();
            crate::state::store::content_file_operations::mark_committed(
                "instance", &mut tx,
            )
            .await
            .unwrap();
            tx.commit().await.unwrap();
        }
    }

    #[tokio::test]
    async fn config_sync_waits_for_deletion_and_does_not_recreate_files() {
        for periodic in [false, true] {
            let (_temp, state) = state_with_one_instance().await;
            config_sync::sync_instance(&state, "instance")
                .await
                .unwrap();
            let profile = state.directories.instances_dir().join("example");
            assert!(profile.join(config_sync::CONFIG_FILE_NAME).is_file());
            if periodic {
                // Periodic sync follows pending recovery revisions, rather than
                // the optional compatibility config file's presence.
                crate::state::instances::adapters::sqlite::manifest_rows::force_dirty(
                    &state.pool,
                    "instance",
                )
                .await
                .unwrap();
            }

            let deleting = state.lock_instance_content("instance").await;
            std::fs::remove_file(profile.join(config_sync::CONFIG_FILE_NAME))
                .unwrap();
            let syncing_state = Arc::clone(&state);
            let mut syncing = tokio::spawn(async move {
                if periodic {
                    config_sync::reconcile_all(&syncing_state).await
                } else {
                    config_sync::sync_instance(&syncing_state, "instance").await
                }
            });
            assert!(
                tokio::time::timeout(
                    std::time::Duration::from_millis(100),
                    &mut syncing,
                )
                .await
                .is_err(),
                "config sync must wait while deletion holds the content lock"
            );
            assert!(!profile.join(config_sync::CONFIG_FILE_NAME).exists());

            remove_instance_files_and_state("instance", &state, false)
                .await
                .unwrap();
            drop(deleting);
            tokio::time::timeout(std::time::Duration::from_secs(5), syncing)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            assert!(!profile.exists());
            assert!(
                sqlx::query("PRAGMA foreign_key_check")
                    .fetch_all(&state.pool)
                    .await
                    .unwrap()
                    .is_empty()
            );
            state.pool.close().await;
        }
    }

    #[tokio::test]
    async fn failed_new_modpack_deletion_can_be_retried_without_false_receipt()
    {
        use crate::install::{model::*, recovery::apply_cleanup};

        let (_temp, state) = state_with_one_instance().await;
        let profile = state.directories.instances_dir().join("example");
        let mut job = InstallJobState::new(InstallRequest::CreateModpackInstance {
            location: crate::api::pack::install_from::CreatePackLocation::FromFile {
                path: state.directories.config_dir.join("test.mrpack"),
            },
            post_install_edit: None,
            game_dir_override: None,
        });
        job.target = InstallTarget::NewInstance {
            instance_id: Some("instance".into()),
        };
        job.cleanup = InstallCleanup::DeleteNewInstance {
            instance_id: Some("instance".into()),
        };
        sqlx::query(
            "CREATE TRIGGER instances.reject_test_delete BEFORE DELETE ON instances
             BEGIN SELECT RAISE(ABORT, 'test delete failure'); END"
        ).execute(&state.pool).await.unwrap();

        let error = apply_cleanup(&mut job, &state).await.unwrap_err();
        assert!(error.to_string().contains("test delete failure"), "{error}");
        assert!(!profile.exists());
        assert!(!job.instance_deleted());
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_some()
        );
        sqlx::query("DROP TRIGGER instances.reject_test_delete")
            .execute(&state.pool)
            .await
            .unwrap();

        apply_cleanup(&mut job, &state).await.unwrap();
        assert!(job.instance_deleted());
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_none()
        );
        assert!(crate::state::instances::adapters::sqlite::content_sets::get_applied_content_set("instance", &state.pool).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn abandoned_modpack_cleanup_requires_a_missing_unplayed_profile() {
        let (_temp, state) = state_with_one_instance().await;
        let profile = state.directories.instances_dir().join("example");
        crate::state::instances::commands::set_instance_install_stage(
            "instance",
            crate::state::InstanceInstallStage::MinecraftInstalling,
            &state.pool,
        )
        .await
        .unwrap();

        assert!(
            remove_abandoned_modpack_instance("instance", &state)
                .await
                .is_err()
        );
        assert!(profile.is_dir());
        std::fs::remove_dir(&profile).unwrap();
        remove_abandoned_modpack_instance("instance", &state)
            .await
            .unwrap();
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn deleting_a_missing_managed_profile_removes_its_record() {
        let (_temp, state) = state_with_one_instance().await;
        std::fs::remove_dir_all(
            state.directories.instances_dir().join("example"),
        )
        .unwrap();
        remove_instance_files_and_state("instance", &state, false)
            .await
            .unwrap();
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&state.pool)
                .await
                .unwrap()
                .is_empty()
        );
        state.pool.close().await;
    }

    #[tokio::test]
    async fn confirmed_missing_profile_removes_only_the_record_and_preserves_backups()
     {
        let (_temp, state) = state_with_one_instance().await;
        let profile = state.directories.instances_dir().join("example");
        tokio::fs::remove_dir(&profile).await.unwrap();
        let backups = state.directories.config_dir.join("Backups");
        tokio::fs::write(&backups, b"unavailable backup directory")
            .await
            .unwrap();

        let confirmation = preview_instance_removal("instance", &state)
            .await
            .unwrap()
            .unwrap();
        assert!(
            remove_confirmed_instance("instance", &state, None)
                .await
                .is_err()
        );
        remove_confirmed_instance("instance", &state, Some(&confirmation))
            .await
            .unwrap();
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            crate::state::instances::manifest::preserves_backups(
                &state.directories.settings_dir,
                "instance"
            )
            .await
            .unwrap()
        );
        assert_eq!(
            tokio::fs::read(&backups).await.unwrap(),
            b"unavailable backup directory"
        );
        assert!(!profile.exists());
        state.pool.close().await;
    }

    #[tokio::test]
    async fn missing_profile_confirmation_refuses_a_restored_folder_or_changed_storage()
     {
        let (_temp, state) = state_with_one_instance().await;
        let profiles = state.directories.instances_dir();
        let profile = profiles.join("example");
        tokio::fs::remove_dir(&profile).await.unwrap();
        let confirmation = preview_instance_removal("instance", &state)
            .await
            .unwrap()
            .unwrap();

        tokio::fs::create_dir(&profile).await.unwrap();
        let file = profile.join("keep.txt");
        tokio::fs::write(&file, b"restored").await.unwrap();
        assert!(
            remove_confirmed_instance("instance", &state, Some(&confirmation))
                .await
                .is_err()
        );
        assert_eq!(tokio::fs::read(&file).await.unwrap(), b"restored");

        let moved_profiles = profiles.with_file_name("other-profiles");
        tokio::fs::rename(&profiles, &moved_profiles).await.unwrap();
        tokio::fs::create_dir(&profiles).await.unwrap();
        assert!(
            remove_confirmed_instance("instance", &state, Some(&confirmation))
                .await
                .is_err()
        );
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            !crate::state::instances::manifest::preserves_backups(
                &state.directories.settings_dir,
                "instance"
            )
            .await
            .unwrap()
        );
        state.pool.close().await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn missing_profile_preview_refuses_a_dangling_profiles_link() {
        let (_temp, state) = state_with_one_instance().await;
        let profiles = state.directories.instances_dir();
        tokio::fs::remove_dir_all(&profiles).await.unwrap();
        std::os::unix::fs::symlink(
            profiles.with_file_name("offline"),
            &profiles,
        )
        .unwrap();
        assert!(preview_instance_removal("instance", &state).await.is_err());
        state.pool.close().await;
    }

    #[tokio::test]
    async fn deleting_missing_profile_clears_only_committed_file_recovery() {
        for committed in [false, true] {
            let (_temp, state) = state_with_one_instance().await;
            let profile = state.directories.instances_dir().join("example");
            record_file_journal(&state, &profile, committed).await;
            // Model missing game files with the durable journal still available.
            crate::state::store::recovery_documents::preserve_instance_before_removal(
                &state.pool,
                "instance",
                &profile,
            )
            .await
            .unwrap();
            std::fs::remove_dir_all(&profile).unwrap();
            let result =
                remove_instance_files_and_state("instance", &state, false)
                    .await;
            assert_eq!(result.is_ok(), committed);
            assert_eq!(
                instance_rows::get_instance_by_id("instance", &state.pool)
                    .await
                    .unwrap()
                    .is_none(),
                committed
            );
            assert_eq!(
                crate::state::store::content_file_operations::get(
                    &state.data,
                    "instance"
                )
                .await
                .unwrap()
                .is_none(),
                committed
            );
            state.pool.close().await;
        }
    }

    #[tokio::test]
    async fn missing_profiles_directory_and_missing_task_history_allow_instance_removal()
     {
        let (_temp, state) = state_with_one_instance().await;
        let profile = state.directories.instances_dir().join("example");
        let history = profile.join(".axolotl/operations/test.json");
        sqlx::query("INSERT INTO operation_publications(kind,id,instance_id,revision,object_path,sha256) VALUES('install_jobs','missing','instance',1,?,'unavailable')")
            .bind(history.to_string_lossy().as_ref()).execute(&state.pool).await.unwrap();
        assert!(
            remove_instance_files_and_state("instance", &state, false)
                .await
                .is_err()
        );
        assert!(profile.is_dir());
        std::fs::remove_dir_all(state.directories.instances_dir()).unwrap();
        remove_instance_files_and_state("instance", &state, false)
            .await
            .unwrap();
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            !crate::state::store::recovery_documents::can_replay_owner(
                &state.pool,
                "instance"
            )
            .await
            .unwrap()
        );
        state.pool.close().await;
    }

    #[tokio::test]
    async fn confirmed_removal_handles_missing_portable_history_parent() {
        let (_temp, state) = state_with_one_instance().await;
        let profile = state.directories.instances_dir().join("example");
        sqlx::query("INSERT INTO operation_publications(kind,id,instance_id,revision,object_path,sha256) VALUES('install_jobs','missing','instance',1,'profiles:example/.axolotl/operations/test.json','unavailable')")
            .execute(&state.pool).await.unwrap();
        assert!(
            remove_instance_files_and_state("instance", &state, false)
                .await
                .is_err()
        );
        std::fs::remove_dir_all(profile).unwrap();
        let confirmation = preview_instance_removal("instance", &state)
            .await
            .unwrap()
            .unwrap();
        remove_confirmed_instance("instance", &state, Some(&confirmation))
            .await
            .unwrap();
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn invalid_storage_is_not_treated_as_a_missing_profile() {
        let temp = tempfile::tempdir().unwrap();
        let storage = temp.path().join("not-a-directory");
        std::fs::write(&storage, b"keep").unwrap();
        assert!(
            managed_profile_is_missing(&storage.join("example"), &storage)
                .await
                .is_err()
        );
        assert_eq!(std::fs::read(&storage).unwrap(), b"keep");
    }

    #[tokio::test]
    async fn missing_external_content_keeps_its_recovery_journal() {
        let (temp, state) = state_with_one_instance().await;
        let external = temp.path().join("external");
        std::fs::create_dir_all(&external).unwrap();
        sqlx::query(
            "UPDATE instances SET game_dir_override = ? WHERE id = 'instance'",
        )
        .bind(external.to_string_lossy().as_ref())
        .execute(&state.pool)
        .await
        .unwrap();
        record_file_journal(&state, &external, true).await;
        std::fs::remove_dir_all(&external).unwrap();
        assert!(
            remove_instance_files_and_state("instance", &state, false)
                .await
                .is_err()
        );
        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            crate::state::store::content_file_operations::get(
                &state.data,
                "instance"
            )
            .await
            .unwrap()
            .is_some()
        );
        state.pool.close().await;
    }

    #[tokio::test]
    async fn a_changed_profile_root_does_not_discard_file_recovery() {
        let (temp, state) = state_with_one_instance().await;
        let different = temp.path().join("different");
        std::fs::create_dir_all(&different).unwrap();
        record_file_journal(&state, &different, true).await;
        // Retain the evidence while making the recorded profile unavailable.
        crate::state::store::recovery_documents::preserve_instance_before_removal(
            &state.pool,
            "instance",
            &state.directories.instances_dir().join("example"),
        )
        .await
        .unwrap();
        std::fs::remove_dir_all(
            state.directories.instances_dir().join("example"),
        )
        .unwrap();
        assert!(
            remove_instance_files_and_state("instance", &state, false)
                .await
                .is_err()
        );
        assert!(
            crate::state::store::content_file_operations::get(
                &state.data,
                "instance"
            )
            .await
            .unwrap()
            .is_some()
        );
        assert!(different.is_dir());
        state.pool.close().await;
    }

    /// The instance is what owns these rows now: the foreign keys that used to
    /// remove them went with the tables, so the deletion has to.
    #[tokio::test]
    async fn deleting_an_instance_drops_its_derived_rows() {
        let (_temp, state) = state_with_one_instance().await;
        let pack = PackKey {
            instance_id: "instance".into(),
            content_set_id: "set".into(),
        };
        ContentRefreshPacks::upsert(
            state.resource_cache(),
            &pack,
            &PackRecord {
                location_key: "root".into(),
                link_key: "link".into(),
                saved_at: 10,
                pack: None,
                attempted_at: 10,
                last_error: None,
            },
        )
        .await
        .unwrap();
        ContentRefreshScanFailures::upsert(
            state.resource_cache(),
            &ScanFailureKey {
                instance_id: "instance".into(),
                location_key: "root".into(),
                relative_path: "mods/bad.jar".into(),
            },
            &ScanFailureRecord {
                attempted_at: 10,
                error: "locked".into(),
            },
        )
        .await
        .unwrap();

        remove_instance_files_and_state("instance", &state, false)
            .await
            .unwrap();

        assert!(
            instance_rows::get_instance_by_id("instance", &state.pool)
                .await
                .unwrap()
                .is_none(),
            "the deletion step removes the instance itself"
        );
        assert!(
            ContentRefreshPacks::saved(state.resource_cache(), &pack)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            ContentRefreshScanFailures::failed(
                state.resource_cache(),
                "instance"
            )
            .await
            .unwrap()
            .is_empty()
        );
        state.pool.close().await;
    }

    /// A database a previous deletion never finished cleaning is left holding
    /// rows for an instance that is gone. Running the same step again finds no
    /// instance and still drops them, which is what makes it safe on a retry.
    #[tokio::test]
    async fn deleting_an_instance_that_is_gone_still_drops_its_derived_rows() {
        let (_temp, state) = state_with_one_instance().await;
        ContentRefreshScanFailures::upsert(
            state.resource_cache(),
            &ScanFailureKey {
                instance_id: "instance".into(),
                location_key: "root".into(),
                relative_path: "mods/bad.jar".into(),
            },
            &ScanFailureRecord {
                attempted_at: 10,
                error: "locked".into(),
            },
        )
        .await
        .unwrap();
        instance_rows::delete_instance_by_id("instance", &state.pool, false)
            .await
            .unwrap();

        remove_instance_files_and_state("instance", &state, false)
            .await
            .unwrap();

        assert!(
            ContentRefreshScanFailures::failed(
                state.resource_cache(),
                "instance"
            )
            .await
            .unwrap()
            .is_empty()
        );
        state.pool.close().await;
    }
}
