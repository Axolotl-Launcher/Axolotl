// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use crate::state::instances::{InstanceLaunchOverridesData, InstanceMetadata};
use crate::state::{DirectoryInfo, State};
use crate::util::io;
use chrono::{DateTime, Utc};
use dashmap::DashSet;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

pub(crate) const CONFIG_FILE_NAME: &str = "axolotl_config.json";
pub(crate) const CONFIG_FILE_TEMP_NAME: &str = "axolotl_config.json.tmp";

const CONFIG_SCHEMA_VERSION: u32 = 1;
const DIRTY_POLL_INTERVAL: Duration = Duration::from_secs(1);
const RECONCILE_INTERVAL: Duration = Duration::from_secs(60);

static DIRTY_INSTANCES: LazyLock<DashSet<String>> = LazyLock::new(DashSet::new);

enum ConfigSyncOutcome {
    Settled,
    ProfileMissing(PathBuf),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct InstanceConfigFile {
    schema_version: u32,
    instance_id: String,
    path: String,
    generated_at: DateTime<Utc>,
    name: String,
    icon_path: Option<String>,
    update_channel: String,
    symlink_target: Option<String>,
    #[serde(default)]
    game_dir_override: Option<String>,
    groups: Vec<String>,
    content_set: InstanceConfigContentSet,
    link: crate::state::instances::InstanceLink,
    launch_overrides: InstanceLaunchOverridesData,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct InstanceConfigContentSet {
    source_kind: crate::state::instances::ContentSourceKind,
    game_version: String,
    protocol_version: Option<u32>,
    loader: crate::state::ModLoader,
    loader_version: Option<String>,
}

pub(crate) fn mark_dirty(instance_id: impl Into<String>) {
    DIRTY_INSTANCES.insert(instance_id.into());
}

pub(crate) async fn run(state: Arc<State>) {
    let mut deferred_configs = BTreeSet::new();
    if let Err(error) = reconcile(&state, &mut deferred_configs).await {
        tracing::warn!("Failed to reconcile instance config files: {error}");
    }

    let mut dirty_tick = tokio::time::interval(DIRTY_POLL_INTERVAL);
    dirty_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    dirty_tick.tick().await;
    let mut reconcile_tick = tokio::time::interval(RECONCILE_INTERVAL);
    reconcile_tick
        .set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    reconcile_tick.tick().await;

    loop {
        if state.maintenance_gate.wait_until_resumed().await {
            // One catch-up reconcile per observed pause; the periodic branch
            // below keeps the normal reconcile cadence.
            if let Err(error) = reconcile(&state, &mut deferred_configs).await {
                tracing::warn!(
                    "Failed to reconcile instance config files: {error}"
                );
            }
        }
        tokio::select! {
            _ = dirty_tick.tick() => {
                let mut dirty = Vec::new();
                DIRTY_INSTANCES.retain(|instance_id| {
                    dirty.push(instance_id.clone());
                    false
                });

                for instance_id in dirty {
                    if let Err(error) = sync_and_track(&state, &instance_id, &mut deferred_configs).await {
                        tracing::warn!(
                            "Failed to sync instance config for {instance_id}: {error}"
                        );
                    }
                }
            }
            _ = reconcile_tick.tick() => {
                if let Err(error) = reconcile(&state, &mut deferred_configs).await {
                    tracing::warn!(
                        "Failed to reconcile instance config files: {error}"
                    );
                }
            }
        }
    }
}

async fn sync_and_track(
    state: &State,
    instance_id: &str,
    deferred_configs: &mut BTreeSet<String>,
) -> crate::Result<()> {
    match publish_and_sync(state, instance_id).await? {
        ConfigSyncOutcome::Settled => {
            deferred_configs.remove(instance_id);
        }
        ConfigSyncOutcome::ProfileMissing(profile) => {
            if deferred_configs.insert(instance_id.to_owned()) {
                tracing::warn!(
                    instance_id,
                    path = %profile.display(),
                    "Instance configuration copy deferred until its directory is available"
                );
            }
        }
    }
    Ok(())
}

async fn publish_and_sync(
    state: &State,
    instance_id: &str,
) -> crate::Result<ConfigSyncOutcome> {
    crate::state::store::recovery_mode::ensure_writable(&state.pool)?;
    // Keep the metadata read and file write in the same critical section as
    // deletion, so a sync cannot recreate a file while the profile is removed.
    let _instance_lock = state.lock_instance_content(instance_id).await;
    super::manifest::publish(&state.directories, &state.pool, instance_id)
        .await?;
    sync_instance_with_dirs(&state.directories, &state.pool, instance_id).await
}

#[cfg(test)]
pub(crate) async fn sync_instance(
    state: &State,
    instance_id: &str,
) -> crate::Result<()> {
    publish_and_sync(state, instance_id).await.map(drop)
}

async fn sync_instance_with_dirs(
    dirs: &DirectoryInfo,
    pool: &SqlitePool,
    instance_id: &str,
) -> crate::Result<ConfigSyncOutcome> {
    let Some(metadata) =
        super::adapters::sqlite::manifest_rows::metadata(pool, instance_id)
            .await?
    else {
        return Ok(ConfigSyncOutcome::Settled);
    };

    // Directly associated instances have no profile folder of their own and
    // must never write into the linked `.minecraft`; skip them entirely.
    if metadata.instance.is_direct_linked()
        || metadata.instance.linked_dot_minecraft.is_some()
        || metadata.instance.symlink_target.is_some()
        || metadata.instance.game_dir_override.is_some()
    {
        return Ok(ConfigSyncOutcome::Settled);
    }

    let root = dirs.instances_dir();
    let profile = root.join(&metadata.instance.path);
    let canonical = match tokio::fs::canonicalize(&profile).await {
        Ok(canonical) => canonical,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(ConfigSyncOutcome::ProfileMissing(profile));
        }
        Err(error) => {
            return Err(io::IOError::with_path(error, &profile).into());
        }
    };
    let canonical_root = match tokio::fs::canonicalize(&root).await {
        Ok(canonical) => canonical,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(ConfigSyncOutcome::ProfileMissing(profile));
        }
        Err(error) => return Err(io::IOError::with_path(error, &root).into()),
    };
    if !canonical.starts_with(canonical_root) {
        return Ok(ConfigSyncOutcome::Settled);
    }
    let config_path = config_path(dirs, &metadata.instance.path);
    if tokio::fs::symlink_metadata(&config_path)
        .await
        .is_ok_and(|value| value.file_type().is_symlink())
    {
        return Ok(ConfigSyncOutcome::Settled);
    }

    let temp_path = config_path.with_file_name(CONFIG_FILE_TEMP_NAME);

    match io::read(&config_path).await {
        Ok(existing) if config_matches(&metadata, &existing) => {
            return Ok(ConfigSyncOutcome::Settled);
        }
        Ok(existing) => {
            // This compatibility description is not the recovery authority.
            // Keep a newer schema or opaque fields rather than replacing them.
            let parsed: serde_json::Value = serde_json::from_slice(&existing)?;
            if parsed
                .get("schema_version")
                .and_then(serde_json::Value::as_u64)
                != Some(u64::from(CONFIG_SCHEMA_VERSION))
            {
                return Ok(ConfigSyncOutcome::Settled);
            }
            let known =
                serde_json::to_value(config_file(&metadata, Utc::now()))?;
            if parsed.as_object().is_none_or(|object| {
                object.keys().any(|key| known.get(key).is_none())
            }) {
                return Ok(ConfigSyncOutcome::Settled);
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }

    let bytes = serde_json::to_vec_pretty(&config_file(&metadata, Utc::now()))?;
    if let Err(error) =
        write_config_file(&config_path, &temp_path, &bytes).await
    {
        if error.kind() == ErrorKind::NotFound
            && matches!(
                tokio::fs::canonicalize(&profile).await,
                Err(ref missing) if missing.kind() == ErrorKind::NotFound
            )
        {
            return Ok(ConfigSyncOutcome::ProfileMissing(profile));
        }
        return Err(error.into());
    }

    Ok(ConfigSyncOutcome::Settled)
}

#[cfg(test)]
pub(crate) async fn reconcile_all(state: &State) -> crate::Result<()> {
    reconcile(state, &mut BTreeSet::new()).await
}

async fn reconcile(
    state: &State,
    deferred_configs: &mut BTreeSet<String>,
) -> crate::Result<()> {
    // Recovery revisions can be published in the original data root even
    // while the optional per-profile copy is unavailable.
    let mut ids = deferred_configs.clone();
    ids.extend(
        super::adapters::sqlite::manifest_rows::pending(&state.pool)
            .await?
            .into_iter()
            .map(|(id, _, _)| id),
    );
    // A completed publication can lose only its files. Probe heads during the
    // periodic pass and republish from healthy SQL without timestamp chains.
    for id in
        super::adapters::sqlite::manifest_rows::live_ids(&state.pool).await?
    {
        if !super::manifest::head_present(&state.directories.settings_dir, &id)
            .await?
        {
            super::adapters::sqlite::manifest_rows::force_dirty(
                &state.pool,
                &id,
            )
            .await?;
            ids.insert(id);
        }
    }
    for instance_id in ids {
        if let Err(error) =
            sync_and_track(state, &instance_id, deferred_configs).await
        {
            tracing::warn!(%error,instance_id,"Recovery publication deferred");
        }
    }

    Ok(())
}

pub(crate) async fn remove_config_file(
    dirs: &DirectoryInfo,
    instance_path: &str,
) -> crate::Result<()> {
    remove_if_exists(&config_path(dirs, instance_path)).await?;
    remove_if_exists(
        &dirs
            .instances_dir()
            .join(instance_path)
            .join(CONFIG_FILE_TEMP_NAME),
    )
    .await?;

    Ok(())
}

fn config_path(
    dirs: &DirectoryInfo,
    instance_path: &str,
) -> std::path::PathBuf {
    dirs.instances_dir()
        .join(instance_path)
        .join(CONFIG_FILE_NAME)
}

fn config_file(
    metadata: &InstanceMetadata,
    generated_at: DateTime<Utc>,
) -> InstanceConfigFile {
    let instance = &metadata.instance;

    InstanceConfigFile {
        schema_version: CONFIG_SCHEMA_VERSION,
        instance_id: instance.id.clone(),
        path: instance.path.clone(),
        generated_at,
        name: instance.name.clone(),
        icon_path: instance.icon_path.clone(),
        update_channel: instance.update_channel.key().to_string(),
        symlink_target: instance.symlink_target.clone(),
        game_dir_override: instance.game_dir_override.clone(),
        groups: metadata.groups.clone(),
        content_set: InstanceConfigContentSet {
            source_kind: metadata.applied_content_set.source_kind,
            game_version: metadata.applied_content_set.game_version.clone(),
            protocol_version: metadata.applied_content_set.protocol_version,
            loader: metadata.applied_content_set.loader,
            loader_version: metadata.applied_content_set.loader_version.clone(),
        },
        link: metadata.link.clone(),
        launch_overrides: InstanceLaunchOverridesData::from(
            &metadata.launch_overrides,
        ),
    }
}

fn config_matches(metadata: &InstanceMetadata, existing: &[u8]) -> bool {
    let Ok(existing_config) =
        serde_json::from_slice::<InstanceConfigFile>(existing)
    else {
        return false;
    };

    serde_json::to_vec_pretty(&config_file(
        metadata,
        existing_config.generated_at,
    ))
    .map(|expected| expected == existing)
    .unwrap_or(false)
}

async fn write_config_file(
    config_path: &Path,
    temp_path: &Path,
    bytes: &[u8],
) -> Result<(), io::IOError> {
    io::write(temp_path, bytes).await?;

    let rename_result = io::retry_windows_sharing_violation(
        config_path,
        "renaming axolotl_config.json",
        || tokio::fs::rename(temp_path, config_path),
    )
    .await;

    if let Err(error) = rename_result {
        let _ = io::remove_file(temp_path).await;
        return Err(io::IOError::with_path(error, config_path));
    }

    Ok(())
}

async fn remove_if_exists(path: &Path) -> crate::Result<()> {
    match io::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::instances::{
        ContentSet, ContentSetStatus, ContentSourceKind, CreateInstance,
        EditInstance, Instance, InstanceLaunchOverrides,
        InstanceLaunchOverridesPatch, InstanceLink, create_instance,
        edit_instance,
    };
    use crate::state::instances::{
        adapters::sqlite::manifest_rows, get_instance,
    };
    use crate::state::{
        InstanceInstallStage, LauncherFeatureVersion, ModLoader, ReleaseChannel,
    };
    use std::time::Duration;
    use tempfile::TempDir;

    async fn test_pool(dirs: &DirectoryInfo) -> SqlitePool {
        crate::state::store::databases::open(&dirs.settings_dir)
            .await
            .expect("isolated stable database")
    }

    fn test_dirs() -> (TempDir, DirectoryInfo) {
        let temp = tempfile::tempdir().expect("temp dir");
        let dirs = DirectoryInfo {
            settings_dir: temp.path().to_path_buf(),
            config_dir: temp.path().to_path_buf(),
            app_identifier: "test".to_string(),
        };
        std::fs::create_dir_all(dirs.instances_dir()).expect("instances dir");
        (temp, dirs)
    }

    async fn insert_instance(
        dirs: &DirectoryInfo,
        pool: &SqlitePool,
        instance_id: &str,
        instance_path: &str,
        name: &str,
    ) {
        std::fs::create_dir_all(dirs.instances_dir().join(instance_path))
            .expect("instance dir");
        let now = Utc::now().timestamp();
        let content_set_id = format!("content-set:{instance_id}");

        sqlx::query(
            "
            INSERT INTO instances (
                id,
                path,
                applied_content_set_id,
                install_stage,
                launcher_feature_version,
                update_channel,
                name,
                icon_path,
                symlink_target,
                created,
                modified,
                last_played,
                pinned_at,
                submitted_time_played,
                recent_time_played
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, NULL, NULL, ?, ?, NULL, NULL, 0, 0)
            ",
        )
        .bind(instance_id)
        .bind(instance_path)
        .bind(&content_set_id)
        .bind("not_installed")
        .bind("migrated_launch_hooks")
        .bind("release")
        .bind(name)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await
        .expect("insert instance");

        sqlx::query(
            "
            INSERT INTO instance_content_sets (
                id,
                instance_id,
                name,
                source_kind,
                status,
                game_version,
                protocol_version,
                loader,
                loader_version,
                revision,
                created,
                modified
            )
            VALUES (?, ?, 'Default', 'local', 'available', '1.21.4',
                NULL, 'vanilla', NULL, 0, ?, ?)
            ",
        )
        .bind(&content_set_id)
        .bind(instance_id)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await
        .expect("insert content set");

        sqlx::query(
            "INSERT INTO instance_links (instance_id, link_kind)
             VALUES (?, 'unmanaged')",
        )
        .bind(instance_id)
        .execute(pool)
        .await
        .expect("insert link");

        sqlx::query(
            "INSERT INTO instance_launch_overrides (instance_id, overrides)
             VALUES (?, jsonb('{}'))",
        )
        .bind(instance_id)
        .execute(pool)
        .await
        .expect("insert launch overrides");
    }

    fn sample_metadata() -> InstanceMetadata {
        let now = Utc::now();
        let instance = Instance {
            id: "local:serialization".to_string(),
            path: "Serialized Instance".to_string(),
            applied_content_set_id: Some("content-set:serialization".into()),
            install_stage: InstanceInstallStage::Installed,
            launcher_feature_version: LauncherFeatureVersion::MOST_RECENT,
            update_channel: ReleaseChannel::Beta,
            name: "Serialized Instance".to_string(),
            icon_path: Some(r"C:\absolute\icon.png".to_string()),
            symlink_target: Some(r"Z:\target".to_string()),
            linked_launcher: None,
            linked_launcher_root: None,
            linked_dot_minecraft: None,
            linked_version_id: None,
            linked_version_json_path: None,
            linked_game_dir_mode: None,
            game_dir_override: Some(r"D:\Games\.minecraft".to_string()),
            created: now,
            modified: now,
            last_played: Some(now),
            pinned_at: Some(now),
            submitted_time_played: 10,
            recent_time_played: 20,
        };
        let mut launch_overrides =
            InstanceLaunchOverrides::empty(instance.id.clone());
        launch_overrides.java_path = Some(r"C:\Java\bin\java.exe".to_string());

        InstanceMetadata {
            synced_options: Default::default(),
            instance,
            applied_content_set: ContentSet {
                id: "content-set:serialization".to_string(),
                instance_id: "local:serialization".to_string(),
                name: "Default".to_string(),
                source_kind: ContentSourceKind::ModrinthModpack,
                status: ContentSetStatus::Available,
                game_version: "1.21.4".to_string(),
                protocol_version: Some(767),
                loader: ModLoader::Fabric,
                loader_version: Some("0.16.9".to_string()),
                revision: 5,
                created: now,
                modified: now,
            },
            link: InstanceLink::ModrinthModpack {
                project_id: "project".to_string(),
                version_id: "version".to_string(),
            },
            groups: vec!["Group A".to_string()],
            launch_overrides,
            loader_components: Vec::new(),
        }
    }

    fn read_config(
        dirs: &DirectoryInfo,
        instance_path: &str,
    ) -> InstanceConfigFile {
        serde_json::from_slice(
            &std::fs::read(config_path(dirs, instance_path))
                .expect("read config"),
        )
        .expect("parse config")
    }

    #[test]
    fn serialization_round_trip_preserves_metadata_and_paths() {
        let config = config_file(&sample_metadata(), Utc::now());
        let bytes = serde_json::to_vec_pretty(&config).unwrap();
        let roundtrip: InstanceConfigFile =
            serde_json::from_slice(&bytes).unwrap();

        assert_eq!(roundtrip.schema_version, 1);
        assert_eq!(roundtrip.instance_id, "local:serialization");
        assert_eq!(roundtrip.path, "Serialized Instance");
        assert_eq!(roundtrip.name, "Serialized Instance");
        assert_eq!(roundtrip.update_channel, "beta");
        assert_eq!(
            roundtrip.icon_path.as_deref(),
            Some(r"C:\absolute\icon.png")
        );
        assert_eq!(roundtrip.symlink_target.as_deref(), Some(r"Z:\target"));
        assert_eq!(
            roundtrip.game_dir_override.as_deref(),
            Some(r"D:\Games\.minecraft")
        );
        assert_eq!(roundtrip.groups, vec!["Group A".to_string()]);
        assert_eq!(
            roundtrip.launch_overrides.java_path.as_deref(),
            Some(r"C:\Java\bin\java.exe")
        );
        match roundtrip.link {
            InstanceLink::ModrinthModpack {
                project_id,
                version_id,
            } => {
                assert_eq!(project_id, "project");
                assert_eq!(version_id, "version");
            }
            other => panic!("unexpected link: {other:?}"),
        }

        let text = String::from_utf8(bytes).unwrap();
        assert!(!text.contains("last_played"));
        assert!(!text.contains("pinned_at"));
        assert!(!text.contains("revision"));
        assert!(!text.contains("install_stage"));
    }

    #[tokio::test]
    async fn create_instance_marks_state_and_writes_config_file() {
        let (temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        let state_dirs = DirectoryInfo {
            settings_dir: dirs.settings_dir.clone(),
            config_dir: dirs.config_dir.clone(),
            app_identifier: dirs.app_identifier.clone(),
        };
        let state = crate::state::test_state(state_dirs, pool.clone())
            .await
            .expect("test state");

        let instance = create_instance(
            CreateInstance {
                name: "My Instance".to_string(),
                path: None,
                game_version: "1.21.4".to_string(),
                loader: ModLoader::Vanilla,
                loader_version: None,
                icon_path: None,
                link: InstanceLink::Unmanaged,
                symlink_target: None,
                game_dir_override: None,
            },
            &state,
        )
        .await
        .expect("create instance");

        let state_rows: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM instance_recovery_publications
             WHERE instance_id = ?",
        )
        .bind(&instance.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(state_rows, 1);

        sync_instance(&state, &instance.id)
            .await
            .expect("sync config");
        let config = read_config(&dirs, &instance.path);
        assert_eq!(config.instance_id, instance.id);
        assert_eq!(config.name, "My Instance");

        drop(state);
        drop(temp);
    }

    #[tokio::test]
    async fn edit_instance_updates_name_and_java_path() {
        let (temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        insert_instance(
            &dirs,
            &pool,
            "local:edit",
            "Edit Instance",
            "Old Name",
        )
        .await;
        manifest_rows::force_dirty(&pool, "local:edit")
            .await
            .unwrap();
        sync_instance_with_dirs(&dirs, &pool, "local:edit")
            .await
            .unwrap();

        edit_instance(
            "local:edit",
            EditInstance {
                name: Some("New Name".to_string()),
                launch_overrides: Some(InstanceLaunchOverridesPatch {
                    java_path: Some(Some(r"C:\Java\java.exe".to_string())),
                    ..InstanceLaunchOverridesPatch::default()
                }),
                ..EditInstance::default()
            },
            &pool,
        )
        .await
        .expect("edit instance");
        sync_instance_with_dirs(&dirs, &pool, "local:edit")
            .await
            .unwrap();

        let config = read_config(&dirs, "Edit Instance");
        assert_eq!(config.name, "New Name");
        assert_eq!(
            config.launch_overrides.java_path.as_deref(),
            Some(r"C:\Java\java.exe")
        );

        drop(temp);
    }

    #[tokio::test]
    async fn unchanged_content_does_not_rewrite_file() {
        let (temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        insert_instance(
            &dirs,
            &pool,
            "local:unchanged",
            "Unchanged Instance",
            "Name",
        )
        .await;
        manifest_rows::force_dirty(&pool, "local:unchanged")
            .await
            .unwrap();
        sync_instance_with_dirs(&dirs, &pool, "local:unchanged")
            .await
            .unwrap();

        let path = config_path(&dirs, "Unchanged Instance");
        let before_bytes = std::fs::read(&path).unwrap();
        let before_modified =
            std::fs::metadata(&path).unwrap().modified().unwrap();
        manifest_rows::force_dirty(&pool, "local:unchanged")
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;

        sync_instance_with_dirs(&dirs, &pool, "local:unchanged")
            .await
            .unwrap();

        let after_bytes = std::fs::read(&path).unwrap();
        let after_modified =
            std::fs::metadata(&path).unwrap().modified().unwrap();
        assert_eq!(before_bytes, after_bytes);
        assert_eq!(before_modified, after_modified);

        drop(temp);
    }

    #[tokio::test]
    async fn reconcile_all_rebuilds_missing_file() {
        let (temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        let state = crate::state::test_state(
            DirectoryInfo {
                settings_dir: dirs.settings_dir.clone(),
                config_dir: dirs.config_dir.clone(),
                app_identifier: dirs.app_identifier.clone(),
            },
            pool.clone(),
        )
        .await
        .unwrap();
        insert_instance(
            &dirs,
            &pool,
            "local:rebuild",
            "Rebuild Instance",
            "Name",
        )
        .await;
        manifest_rows::force_dirty(&pool, "local:rebuild")
            .await
            .unwrap();

        reconcile_all(&state).await.unwrap();

        assert!(config_path(&dirs, "Rebuild Instance").is_file());
        let published: bool=sqlx::query_scalar("SELECT published_revision=revision FROM instance_recovery_publications WHERE instance_id='local:rebuild'").fetch_one(&pool).await.unwrap();
        assert!(published);

        drop(temp);
    }

    #[tokio::test]
    async fn a_missing_profile_defers_only_its_compatibility_copy() {
        let (_temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        let state = crate::state::test_state(dirs, pool.clone()).await.unwrap();
        let id = "local:deferred-config";
        let instance_path = "Unavailable Instance";
        insert_instance(&state.directories, &pool, id, instance_path, "Name")
            .await;
        let profile = state.directories.instances_dir().join(instance_path);
        tokio::fs::remove_dir(&profile).await.unwrap();

        let mut deferred_configs = BTreeSet::new();
        reconcile(&state, &mut deferred_configs).await.unwrap();
        assert!(deferred_configs.contains(id));
        assert!(!profile.exists());
        assert!(manifest_rows::pending(&pool).await.unwrap().is_empty());
        assert!(
            super::super::manifest::head_present(
                &state.directories.settings_dir,
                id
            )
            .await
            .unwrap()
        );

        reconcile(&state, &mut deferred_configs).await.unwrap();
        assert_eq!(deferred_configs.len(), 1);
        tokio::fs::create_dir(&profile).await.unwrap();
        reconcile(&state, &mut deferred_configs).await.unwrap();

        assert!(deferred_configs.is_empty());
        assert_eq!(read_config(&state.directories, instance_path).name, "Name");
        assert!(manifest_rows::pending(&pool).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn reconcile_all_skips_when_state_is_latest() {
        let (temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        let state = crate::state::test_state(
            DirectoryInfo {
                settings_dir: dirs.settings_dir.clone(),
                config_dir: dirs.config_dir.clone(),
                app_identifier: dirs.app_identifier.clone(),
            },
            pool.clone(),
        )
        .await
        .unwrap();
        insert_instance(
            &dirs,
            &pool,
            "local:latest",
            "Latest Instance",
            "Name",
        )
        .await;
        sync_instance(&state, "local:latest").await.unwrap();
        assert!(manifest_rows::pending(&pool).await.unwrap().is_empty());
        let path = config_path(&dirs, "Latest Instance");
        let before_modified =
            std::fs::metadata(&path).unwrap().modified().unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;

        reconcile_all(&state).await.unwrap();

        let after_modified =
            std::fs::metadata(&path).unwrap().modified().unwrap();
        assert_eq!(before_modified, after_modified);

        drop(temp);
    }

    #[tokio::test]
    async fn corrupt_compatibility_json_is_preserved() {
        let (temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        insert_instance(
            &dirs,
            &pool,
            "local:corrupt",
            "Corrupt Instance",
            "Name",
        )
        .await;
        manifest_rows::force_dirty(&pool, "local:corrupt")
            .await
            .unwrap();
        std::fs::write(
            config_path(&dirs, "Corrupt Instance"),
            b"not valid json",
        )
        .unwrap();

        assert!(
            sync_instance_with_dirs(&dirs, &pool, "local:corrupt")
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read(config_path(&dirs, "Corrupt Instance")).unwrap(),
            b"not valid json"
        );

        drop(temp);
    }

    #[tokio::test]
    async fn deletion_cascades_state_and_removes_config_file() {
        let (temp, dirs) = test_dirs();
        let pool = test_pool(&dirs).await;
        insert_instance(
            &dirs,
            &pool,
            "local:delete",
            "Delete Instance",
            "Name",
        )
        .await;
        manifest_rows::force_dirty(&pool, "local:delete")
            .await
            .unwrap();
        sync_instance_with_dirs(&dirs, &pool, "local:delete")
            .await
            .unwrap();
        let path = config_path(&dirs, "Delete Instance");
        let temp_path = path.with_file_name(CONFIG_FILE_TEMP_NAME);
        std::fs::write(&temp_path, b"tmp").unwrap();

        remove_config_file(&dirs, "Delete Instance").await.unwrap();
        assert!(!path.exists());
        assert!(!temp_path.exists());

        sqlx::query("DELETE FROM instances WHERE id = ?")
            .bind("local:delete")
            .execute(&pool)
            .await
            .unwrap();
        let state_rows: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM instance_recovery_publications
             WHERE instance_id = ?",
        )
        .bind("local:delete")
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            state_rows, 1,
            "Deletion leaves a durable recovery tombstone"
        );

        drop(temp);
    }
}
