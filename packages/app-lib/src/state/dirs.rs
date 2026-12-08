// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Theseus directory information
use crate::LoadingBarType;
use crate::event::emit::{emit_loading, init_loading};
use crate::state::LAUNCHER_STATE;
use crate::state::store::derived_db::{DerivedDb, FILE_NAME};
use crate::state::store::discovered_javas::{
    DiscoveredJavaRecord, DiscoveredJavas,
};
use crate::state::store::pending_backup_repository_cleanups::{
    CleanupRecord, PendingBackupRepositoryCleanups,
};
use crate::state::store::{Collection as _, Handle, atom};
use crate::state::{Settings, documents};
use crate::util::fetch::IoSemaphore;
use chrono::Utc;
use dashmap::DashSet;
use sqlx::SqlitePool;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::fs;
use tokio::io::AsyncWriteExt;

pub const CACHES_FOLDER_NAME: &str = "caches";
pub const LAUNCHER_LOGS_FOLDER_NAME: &str = "launcher_logs";
pub const INSTANCES_FOLDER_NAME: &str = "profiles";
pub const SERVERS_FOLDER_NAME: &str = "servers";
pub const INSTALL_ROLLBACKS_FOLDER_NAME: &str = "install-rollbacks";
pub const METADATA_FOLDER_NAME: &str = "meta";

#[derive(Debug)]
pub struct DirectoryInfo {
    pub settings_dir: PathBuf, // Base settings directory- app database
    pub config_dir: PathBuf, // Base config directory- instances, minecraft downloads, etc. Changeable as a setting.
    pub app_identifier: String,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct DirectoryMoveWarning {
    pub id: uuid::Uuid,
    pub source: String,
    pub destination: String,
    pub missing_folders: Vec<&'static str>,
}

async fn create_move_destination<'a>(
    destination: &'a Path,
    created: &mut Vec<&'a Path>,
) -> std::io::Result<()> {
    let mut missing = Vec::new();
    for directory in destination
        .ancestors()
        .filter(|path| !path.as_os_str().is_empty())
    {
        match fs::metadata(directory).await {
            Ok(metadata) if metadata.is_dir() => break,
            Ok(_) => {
                return Err(std::io::Error::new(
                    ErrorKind::NotADirectory,
                    format!("{} is not a directory", directory.display()),
                ));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                missing.push(directory);
            }
            Err(error) => return Err(error),
        }
    }
    for directory in missing.into_iter().rev() {
        match fs::create_dir(directory).await {
            Ok(()) => created.push(directory),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                if !fs::metadata(directory).await?.is_dir() {
                    return Err(std::io::Error::new(
                        ErrorKind::NotADirectory,
                        format!("{} is not a directory", directory.display()),
                    ));
                }
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

async fn prepare_move_destination(destination: &Path) -> crate::Result<()> {
    let mut created = Vec::new();
    let result = async {
        create_move_destination(destination, &mut created).await?;
        let probe = destination
            .join(format!(".axolotl-directory-move-{}", uuid::Uuid::new_v4()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe)
            .await?;
        let written = async {
            file.write_all(b"test").await?;
            file.flush().await
        }
        .await;
        drop(file);
        let removed = fs::remove_file(&probe).await;
        written.and(removed)
    }
    .await;

    if let Err(error) = result {
        for directory in created.into_iter().rev() {
            if let Err(cleanup_error) = fs::remove_dir(directory).await
                && !matches!(
                    cleanup_error.kind(),
                    ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty
                )
            {
                tracing::warn!(
                    path = %directory.display(),
                    %cleanup_error,
                    "Failed to remove a newly created migration directory"
                );
            }
        }
        return Err(crate::ErrorKind::DirectoryMoveError(format!(
            "Cannot prepare the launcher data directory at {}: {error}",
            destination.display()
        ))
        .into());
    }
    Ok(())
}

async fn prepare_directory_move(
    source: &Path,
    destination: &Path,
) -> crate::Result<bool> {
    crate::util::io::create_dir_all(destination).await?;
    match crate::util::io::metadata(source).await {
        Ok(metadata) if metadata.is_dir() => Ok(true),
        Ok(_) => Err(crate::ErrorKind::DirectoryMoveError(format!(
            "The old launcher storage path is not a directory: {}",
            source.display()
        ))
        .into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // A disconnected drive must not prevent switching to a new root.
            // There is nothing to migrate, and creating the old path would
            // either fail again or recreate directories on the wrong drive.
            tracing::warn!(
                path = %source.display(),
                "Old launcher storage directory is missing; switching without migrating its files"
            );
            Ok(false)
        }
        Err(error) => Err(error.into()),
    }
}

struct MovePath {
    old: PathBuf,
    new: PathBuf,
    size: u64,
}

impl MovePath {
    fn is_operation_file(&self, content_root: &Path) -> bool {
        let profiles = content_root.join(INSTANCES_FOLDER_NAME);
        let Ok(relative) = self.old.strip_prefix(profiles) else {
            return false;
        };
        let mut parts = relative.iter().skip(1);
        [".axolotl", "operations"].into_iter().all(|name| {
            parts.next().is_some_and(|part| {
                part == name
                    || (cfg!(windows) && part.eq_ignore_ascii_case(name))
            })
        })
    }

    async fn copy_operation_file(
        &self,
        destination: &Path,
        io_semaphore: &IoSemaphore,
    ) -> crate::Result<()> {
        let _permit = io_semaphore.0.acquire().await?;
        let (Some(old_parent), Some(new_parent)) =
            (self.old.parent(), self.new.parent())
        else {
            return Err(crate::ErrorKind::DirectoryMoveError(
                "Recovery file has no parent directory".into(),
            )
            .into());
        };
        let parent = super::store::recovery_documents::owned_directory(
            destination,
            new_parent,
        )
        .await?;
        if fs::canonicalize(old_parent).await? == parent {
            return Err(crate::ErrorKind::DirectoryMoveError(format!(
                "Recovery files share the same source and destination directory: {}",
                parent.display()
            )).into());
        }
        let metadata = fs::symlink_metadata(&self.old).await?;
        if !metadata.is_file()
            || crate::util::io::is_symlink_or_reparse(&metadata)
        {
            return Err(crate::ErrorKind::DirectoryMoveError(format!(
                "Recovery path is not a regular file: {}",
                self.old.display()
            ))
            .into());
        }
        let (temporary_file, temporary) =
            tempfile::NamedTempFile::new_in(&parent)?.into_parts();
        let mut source_file = fs::File::open(&self.old).await?;
        let mut target_file = fs::File::from_std(temporary_file);
        tokio::io::copy(&mut source_file, &mut target_file).await?;
        target_file.sync_all().await?;
        drop(target_file);
        let name = self.new.file_name().ok_or_else(|| {
            crate::ErrorKind::DirectoryMoveError(
                "Recovery file has no destination name".into(),
            )
        })?;
        crate::util::io::atomically_replace_file(
            &temporary,
            &parent.join(name),
        )?;
        #[cfg(unix)]
        fs::File::open(&parent).await?.sync_all().await?;
        Ok(())
    }
}

async fn collect_directory_move_paths(
    source: &Path,
    destination: &Path,
    paths: &mut Vec<MovePath>,
    total_size: &mut u64,
) -> crate::Result<bool> {
    if !prepare_directory_move(source, destination).await? {
        return Ok(false);
    }

    for entry_path in
        crate::pack::import::get_all_subfiles(source, false).await?
    {
        let relative_path = entry_path.strip_prefix(source)?;
        let new_path = destination.join(relative_path);
        let path_size = entry_path.metadata().map(|x| x.len()).unwrap_or(0);

        *total_size += path_size;

        paths.push(MovePath {
            old: entry_path,
            new: new_path,
            size: path_size,
        });
    }

    Ok(true)
}

impl DirectoryInfo {
    pub(crate) fn synced_options_dir(&self) -> std::path::PathBuf {
        self.settings_dir.join(super::layout::SYNC_ROOT)
    }
    pub fn global_handle_if_ready() -> Option<&'static Self> {
        LAUNCHER_STATE.get().map(|x| &x.directories)
    }

    pub fn get_initial_settings_dir(&self) -> Option<PathBuf> {
        Self::initial_settings_dir_path(&self.app_identifier)
    }

    // Get the settings directory
    // init() is not needed for this function
    pub fn initial_settings_dir_path(app_identifier: &str) -> Option<PathBuf> {
        Self::env_path("THESEUS_CONFIG_DIR").or_else(|| {
            Some(
                dirs::data_dir()?.join(crate::brand::app_data_dir_identifier(
                    app_identifier,
                )),
            )
        })
    }

    /// Get all paths needed for Theseus to operate properly
    #[tracing::instrument(skip_all, level = "info")]
    pub async fn init(
        config_dir: Option<String>,
        app_identifier: &str,
    ) -> crate::Result<Self> {
        let settings_dir = Self::initial_settings_dir_path(app_identifier)
            .ok_or(crate::ErrorKind::FSError(
                "Could not find valid settings dir".to_string(),
            ))?;

        fs::create_dir_all(&settings_dir).await.map_err(|err| {
            crate::ErrorKind::FSError(format!(
                "Error creating Theseus config directory: {err}"
            ))
        })?;

        let config_dir =
            config_dir.map_or_else(|| settings_dir.clone(), PathBuf::from);

        Ok(Self {
            settings_dir,
            config_dir,
            app_identifier: app_identifier.to_owned(),
        })
    }

    /// Get the Minecraft instance metadata directory
    #[inline]
    pub fn metadata_dir(&self) -> PathBuf {
        self.config_dir.join(METADATA_FOLDER_NAME)
    }

    /// Get the Minecraft java versions metadata directory
    #[inline]
    pub fn java_versions_dir(&self) -> PathBuf {
        self.metadata_dir().join("java_versions")
    }

    /// Get the Minecraft versions metadata directory
    #[inline]
    pub fn versions_dir(&self) -> PathBuf {
        self.metadata_dir().join("versions")
    }

    /// Get the metadata directory for a given version
    #[inline]
    pub fn version_dir(&self, version: &str) -> PathBuf {
        self.versions_dir().join(version)
    }

    /// Get the Minecraft libraries metadata directory
    #[inline]
    pub fn libraries_dir(&self) -> PathBuf {
        self.metadata_dir().join("libraries")
    }

    /// Get the Minecraft assets metadata directory
    #[inline]
    pub fn assets_dir(&self) -> PathBuf {
        self.metadata_dir().join("assets")
    }

    /// Get the assets index directory
    #[inline]
    pub fn assets_index_dir(&self) -> PathBuf {
        self.assets_dir().join("indexes")
    }

    /// Get the assets objects directory
    #[inline]
    pub fn objects_dir(&self) -> PathBuf {
        self.assets_dir().join("objects")
    }

    /// Get the directory for a specific object
    #[inline]
    pub fn object_dir(&self, hash: &str) -> PathBuf {
        self.objects_dir().join(&hash[..2]).join(hash)
    }

    /// Get the Minecraft log config's directory
    #[inline]
    pub fn log_configs_dir(&self) -> PathBuf {
        self.metadata_dir().join("log_configs")
    }

    /// Get the Minecraft legacy assets metadata directory
    #[inline]
    pub fn legacy_assets_dir(&self) -> PathBuf {
        self.metadata_dir().join("resources")
    }

    /// Get the Minecraft legacy assets metadata directory
    #[inline]
    pub fn natives_dir(&self) -> PathBuf {
        self.metadata_dir().join("natives")
    }

    /// Get the natives directory for a version of Minecraft
    #[inline]
    pub fn version_natives_dir(&self, version: &str) -> PathBuf {
        self.natives_dir().join(version)
    }

    /// Get the directory containing instance icons
    #[inline]
    pub fn icon_dir(&self) -> PathBuf {
        self.config_dir.join("icons")
    }

    /// Get the instances directory
    #[inline]
    pub fn instances_dir(&self) -> PathBuf {
        self.config_dir.join(INSTANCES_FOLDER_NAME)
    }

    /// Get the directory containing managed dedicated servers
    #[inline]
    pub fn servers_dir(&self) -> PathBuf {
        self.config_dir.join(SERVERS_FOLDER_NAME)
    }

    /// Gets the directory of a managed dedicated server by id
    #[inline]
    pub fn server_dir(&self, server_id: &str) -> crate::Result<PathBuf> {
        crate::util::io::safe_relative_join(&self.servers_dir(), server_id)
    }

    #[inline]
    pub fn install_rollbacks_dir(&self) -> PathBuf {
        self.config_dir.join(INSTALL_ROLLBACKS_FOLDER_NAME)
    }

    /// Gets the logs dir for a given instance path
    #[inline]
    pub fn instance_logs_dir(&self, instance_path: &str) -> PathBuf {
        self.instances_dir().join(instance_path).join("logs")
    }

    /// Gets the logs dir for a resolved game directory (honours a per-instance
    /// `game_dir_override`), so launcher-captured logs follow the game dir.
    #[inline]
    pub fn game_logs_dir(&self, game_dir: &std::path::Path) -> PathBuf {
        game_dir.join("logs")
    }

    /// Gets the crash reports dir for a given instance path
    #[inline]
    pub fn crash_reports_dir(&self, instance_path: &str) -> PathBuf {
        self.instances_dir()
            .join(instance_path)
            .join("crash-reports")
    }

    /// Gets the crash reports dir for a resolved game directory (honours a
    /// per-instance `game_dir_override`), so game-written crash reports are
    /// read from the same place the game writes them.
    #[inline]
    pub fn game_crash_reports_dir(
        &self,
        game_dir: &std::path::Path,
    ) -> PathBuf {
        game_dir.join("crash-reports")
    }

    /// Resolve the game working directory (the "content" directory the game
    /// actually reads and writes: mods, saves, config, logs, crash-reports,
    /// options.txt, resourcepacks, datapacks, shaders, worlds) for an instance.
    ///
    /// Returns the per-instance override when set (an external /
    /// non-version-isolated folder), otherwise the managed folder under the
    /// instances directory.
    ///
    /// This is the SOLE resolver for anything that represents the game's own
    /// content. Launcher-owned bookkeeping (instance config file, icon, install
    /// rollbacks, content-backup metadata) must keep using `instances_dir()` and
    /// not go through this function.
    pub fn resolve_game_dir(
        &self,
        instance_path: &str,
        game_dir_override: Option<&str>,
    ) -> PathBuf {
        match game_dir_override {
            // The override must be an absolute path; a relative override would
            // make the game's working directory depend on the process cwd, so
            // treat it as unset and fall back to the managed folder.
            Some(override_dir)
                if !override_dir.is_empty()
                    && (Path::new(override_dir).is_absolute()
                        || Self::is_absolute_override(override_dir)) =>
            {
                PathBuf::from(override_dir)
            }
            _ => self.instances_dir().join(instance_path),
        }
    }

    /// Convenience: `resolve_game_dir` for an `Instance`, borrowing its
    /// relative `path` and optional `game_dir_override`.
    pub fn instance_game_dir(
        &self,
        instance: &crate::state::instances::Instance,
    ) -> PathBuf {
        // Symlink imports persist the exact external target independently of
        // the optional game-dir override. Use it as a fallback so content
        // management keeps operating on the real directory even for older
        // imports that predate the override field.
        let game_dir = instance
            .game_dir_override
            .as_deref()
            .or(instance.symlink_target.as_deref());
        self.resolve_game_dir(&instance.path, game_dir)
    }

    /// `Path::is_absolute` treats a Windows drive-letter path (e.g.
    /// `D:\Games\.minecraft`) as relative on non-Windows builds. Overrides are
    /// persisted and round-trip across OSes, so a drive-letter path must be
    /// honored as absolute on every platform.
    fn is_absolute_override(value: &str) -> bool {
        let bytes = value.as_bytes();
        bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'/' | b'\\')
    }

    #[inline]
    pub fn launcher_logs_dir(&self) -> Option<PathBuf> {
        self.get_initial_settings_dir()
            .map(|d| d.join(LAUNCHER_LOGS_FOLDER_NAME))
    }

    #[inline]
    pub fn launcher_logs_dir_path(app_identifier: &str) -> Option<PathBuf> {
        Self::initial_settings_dir_path(app_identifier)
            .map(|d| d.join(LAUNCHER_LOGS_FOLDER_NAME))
    }

    /// Get the cache directory for Theseus
    #[inline]
    pub fn caches_dir(&self) -> PathBuf {
        self.config_dir.join(CACHES_FOLDER_NAME)
    }

    pub fn databases_dir(&self) -> PathBuf {
        super::layout::data(&self.settings_dir)
    }

    pub fn cache_db_dir(&self) -> PathBuf {
        super::layout::cache(&self.settings_dir)
    }

    pub fn resource_cache_db(&self) -> PathBuf {
        self.cache_db_dir().join(crate::resources::cache::FILE_NAME)
    }

    pub fn content_store_dir(&self) -> PathBuf {
        self.caches_dir().join("content-store")
    }

    /// Get path from environment variable
    #[inline]
    fn env_path(name: &str) -> Option<PathBuf> {
        std::env::var_os(name).map(PathBuf::from)
    }

    #[tracing::instrument(skip_all, level = "info")]
    pub async fn move_launcher_directory(
        settings: &mut Settings,
        handle: &Handle,
        pool: &SqlitePool,
        io_semaphore: &IoSemaphore,
        app_identifier: &str,
    ) -> crate::Result<Option<DirectoryMoveWarning>> {
        let app_dir = DirectoryInfo::initial_settings_dir_path(app_identifier)
            .ok_or(crate::ErrorKind::FSError(
                "Could not find valid config dir".to_string(),
            ))?;
        Self::move_launcher_directory_at(
            settings,
            handle,
            pool,
            io_semaphore,
            app_dir,
        )
        .await
    }

    pub(super) async fn move_launcher_directory_at(
        settings: &mut Settings,
        handle: &Handle,
        pool: &SqlitePool,
        io_semaphore: &IoSemaphore,
        app_dir: PathBuf,
    ) -> crate::Result<Option<DirectoryMoveWarning>> {
        let mut directory_move_warning = None;
        let mut copied_paths = Vec::new();

        if let Some(ref prev_custom_dir) = settings.prev_custom_dir {
            let prev_dir = PathBuf::from(prev_custom_dir);

            let move_dir = settings
                .custom_dir
                .as_ref()
                .map_or_else(|| app_dir.clone(), PathBuf::from);

            fn get_disk_usage(path: &Path) -> crate::Result<Option<u64>> {
                let path = crate::util::io::canonicalize(path)?;

                let disks = sysinfo::Disks::new_with_refreshed_list();

                for disk in &disks {
                    if path.starts_with(disk.mount_point()) {
                        return Ok(Some(disk.available_space()));
                    }
                }

                Ok(None)
            }

            let new_dir = move_dir.to_string_lossy().to_string();

            if prev_dir != move_dir {
                crate::state::store::recovery_documents::import_legacy(
                    pool, &app_dir,
                )
                .await?;
                crate::state::store::recovery_documents::ensure_directory_move_supported(
                    pool, &prev_dir,
                )
                .await?;
                prepare_move_destination(&move_dir).await?;
                let loader_bar_id = init_loading(
                    LoadingBarType::DirectoryMove {
                        old: prev_dir.clone(),
                        new: move_dir.clone(),
                    },
                    100.0,
                    "Moving launcher directory",
                )
                .await?;

                if settings.backup_repository_path.is_none() {
                    let old_repository =
                        prev_dir.join("Backups").join("instances");
                    let new_repository =
                        move_dir.join("Backups").join("instances");
                    if let Some(path) = crate::api::instance::move_default_repository_for_launcher_directory(
                        &old_repository,
                        &new_repository,
                    )
                    .await?
                    {
                        PendingBackupRepositoryCleanups::set(
                            handle,
                            &path.to_string_lossy().to_string(),
                            Some(&CleanupRecord {
                                created_at: Utc::now().timestamp_millis(),
                            }),
                        )
                        .await?;
                    }
                }

                const MOVE_DIRS: &[&str] = &[
                    CACHES_FOLDER_NAME,
                    INSTANCES_FOLDER_NAME,
                    METADATA_FOLDER_NAME,
                ];

                let mut paths: Vec<MovePath> = vec![];
                let mut total_size = 0;
                let mut missing_folders = Vec::new();

                for &dir in MOVE_DIRS {
                    if !collect_directory_move_paths(
                        &prev_dir.join(dir),
                        &move_dir.join(dir),
                        &mut paths,
                        &mut total_size,
                    )
                    .await?
                    {
                        missing_folders.push(dir);
                    }
                    emit_loading(
                        &loader_bar_id,
                        10.0 / (MOVE_DIRS.len() as f64),
                        None,
                    )?;
                }

                let same_disk =
                    crate::util::io::is_same_disk(&prev_dir, &move_dir)
                        .unwrap_or(false);
                if !same_disk
                    && let Some(disk_usage) = get_disk_usage(&move_dir)?
                    && total_size > disk_usage
                {
                    return Err(crate::ErrorKind::DirectoryMoveError(format!("Not enough space to move directory to {}: only {} bytes available", move_dir.display(), disk_usage)).into());
                }

                let paths_len = paths.len();
                let (rename_paths, copies): (Vec<_>, Vec<_>) =
                    paths.into_iter().partition(|path| {
                        same_disk && !path.is_operation_file(&prev_dir)
                    });
                copied_paths = copies;

                // Recovery records must remain readable at the source until the new root is committed.
                futures::future::try_join_all(copied_paths.iter().map(
                    |path| async {
                        let result = if path.is_operation_file(&prev_dir) {
                            path.copy_operation_file(&move_dir, io_semaphore)
                                .await
                        } else {
                            crate::util::fetch::copy(
                                &path.old,
                                &path.new,
                                io_semaphore,
                            )
                            .await
                        };
                        result.map_err(|error| {
                            crate::ErrorKind::DirectoryMoveError(format!(
                                "Failed to copy {} to {}: {error}",
                                path.old.display(),
                                path.new.display()
                            ))
                        })?;
                        let progress = if same_disk {
                            90.0 / paths_len as f64
                        } else {
                            path.size as f64 / total_size.max(1) as f64 * 90.0
                        };
                        let _ = emit_loading(&loader_bar_id, progress, None);
                        Ok::<(), crate::Error>(())
                    },
                ))
                .await?;

                if !rename_paths.is_empty() {
                    let success_idxs = Arc::new(DashSet::new());

                    let loader_bar_id = Arc::new(&loader_bar_id);
                    let res =
                        futures::future::try_join_all(rename_paths.iter().enumerate().map(|(idx, x)| {
                            let loader_bar_id = loader_bar_id.clone();
                            let success_idxs = success_idxs.clone();

                            async move {
                                let _permit = io_semaphore.0.acquire().await?;

                                if let Some(parent) = x.new.parent() {
                                    crate::util::io::create_dir_all(parent).await.map_err(|e| {
                                        crate::Error::from(crate::ErrorKind::DirectoryMoveError(
                                            format!(
                                                "Failed to create directory {}: {}",
                                                parent.display(),
                                                e
                                            )
                                        ))
                                    })?;
                                }

                                crate::util::io::rename_or_move(
                                    &x.old,
                                    &x.new,
                                )
                                .await
                                    .map_err(|e| {
                                        crate::Error::from(crate::ErrorKind::DirectoryMoveError(
                                            format!(
                                                "Failed to move directory from {} to {}: {e:?}",
                                                x.old.display(),
                                                x.new.display(),
                                            ),
                                        ))
                                    })?;

                                let _ = emit_loading(
                                    &loader_bar_id,
                                    90.0 / paths_len as f64,
                                    None,
                                );

                                success_idxs.insert(idx);

                                Ok::<(), crate::Error>(())
                            }
                        }))
                        .await;

                    if let Err(e) = res {
                        for idx in success_idxs.iter() {
                            let path = &rename_paths[*idx.key()];

                            let res =
                                tokio::fs::rename(&path.new, &path.old).await;

                            if let Err(e) = res {
                                tracing::warn!(
                                    "Failed to rollback directory {}: {}",
                                    path.new.display(),
                                    e
                                );
                            }
                        }

                        return Err(e);
                    }
                }

                let new_root =
                    new_dir.trim_end_matches('/').trim_end_matches('\\');
                crate::state::store::recovery_documents::move_authority(
                    pool, &app_dir, &prev_dir, &move_dir,
                )
                .await?;
                // Derived records stay under the original settings directory;
                // only their Java executable paths follow the content move.
                let derived = DerivedDb::open(
                    super::layout::cache(&app_dir).join(FILE_NAME),
                )
                .await;
                derived
                    .write(async |derived_handle| {
                        let mut unit = atom(derived_handle).await?;
                        // A runtime is keyed by its path, so a moved install is
                        // a new key: the old ones go first, so two that trade
                        // places do not collide on the way.
                        let moved: Vec<(String, String, DiscoveredJavaRecord)> =
                            DiscoveredJavas::atom_get_all(&mut unit)
                                .await?
                                .into_iter()
                                .filter(|(path, _)| {
                                    path.starts_with(prev_custom_dir)
                                })
                                .map(|(path, record)| {
                                    let target =
                                        path.replace(prev_custom_dir, new_root);
                                    (path, target, record)
                                })
                                .collect();
                        for (old, _, _) in &moved {
                            DiscoveredJavas::atom_set(&mut unit, old, None)
                                .await?;
                        }
                        for (_, target, record) in &moved {
                            DiscoveredJavas::atom_set(
                                &mut unit,
                                target,
                                Some(record),
                            )
                            .await?;
                        }
                        unit.commit().await
                    })
                    .await?;

                let moved = documents::java::move_installations(
                    &documents::Documents::at(
                        app_dir.join(documents::DIR_NAME),
                        pool,
                    ),
                    prev_custom_dir,
                    new_root,
                    |path| {
                        crate::util::jre::is_java_install_staging_path(
                            Path::new(path),
                        )
                    },
                )
                .await?;
                for path in moved {
                    tracing::warn!(
                        java = %path,
                        "Dropping incomplete Java installation during directory migration"
                    );
                }

                let new_dir = new_dir
                    .trim_end_matches('/')
                    .trim_end_matches('\\')
                    .to_string();
                let new_dir = new_dir.as_str();
                let mut conn = pool.acquire().await?;
                crate::state::instances::adapters::sqlite::stored_paths::rewrite_launcher_directory(
                    &mut conn,
                    prev_custom_dir,
                    new_dir,
                )
                .await?;
                crate::state::instances::adapters::sqlite::config_sync_rows::mark_all_config_dirty(
                    &mut *conn,
                )
                .await?;

                if !missing_folders.is_empty() {
                    directory_move_warning = Some(DirectoryMoveWarning {
                        id: uuid::Uuid::new_v4(),
                        source: prev_dir.to_string_lossy().into_owned(),
                        destination: move_dir.to_string_lossy().into_owned(),
                        missing_folders,
                    });
                }
            }

            settings.custom_dir = Some(new_dir);
        }

        settings.prev_custom_dir.clone_from(&settings.custom_dir);
        if settings.custom_dir.is_none() {
            settings.custom_dir = Some(app_dir.to_string_lossy().to_string());
        }

        settings.update_launcher_directory(handle).await?;

        futures::future::join_all(copied_paths.iter().map(|path| async {
            let result = async {
                let _permit = io_semaphore.0.acquire().await?;
                crate::util::io::remove_file(&path.old).await?;
                Ok::<(), crate::Error>(())
            }
            .await;
            if let Err(error) = result {
                tracing::warn!(path = %path.old.display(), %error, "Failed to remove old file after directory migration");
            }
        }))
        .await;

        Ok(directory_move_warning)
    }
}

#[cfg(test)]
mod directory_move_tests {
    use super::{
        collect_directory_move_paths, prepare_directory_move,
        prepare_move_destination,
    };

    #[tokio::test]
    async fn migration_preflight_creates_a_missing_destination() {
        let temp = tempfile::tempdir().unwrap();
        let destination = temp.path().join("new/storage");

        prepare_move_destination(&destination).await.unwrap();

        assert!(destination.is_dir());
        assert!(
            tokio::fs::read_dir(destination)
                .await
                .unwrap()
                .next_entry()
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn directory_move_stages_recovery_files_without_consuming_the_source()
    {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("old");
        let destination = temp.path().join("new");
        let relative = "profiles/first/.axolotl/operations/record.json";
        let path = super::MovePath {
            old: source.join(relative),
            new: destination.join(relative),
            size: 6,
        };
        tokio::fs::create_dir_all(path.old.parent().unwrap())
            .await
            .unwrap();
        tokio::fs::create_dir(&destination).await.unwrap();
        tokio::fs::write(&path.old, b"record").await.unwrap();

        assert!(path.is_operation_file(&source));
        let io = super::IoSemaphore(tokio::sync::Semaphore::new(1));
        for _ in 0..2 {
            path.copy_operation_file(&destination, &io).await.unwrap();
            assert_eq!(tokio::fs::read(&path.old).await.unwrap(), b"record");
            assert_eq!(tokio::fs::read(&path.new).await.unwrap(), b"record");
        }
    }

    #[tokio::test]
    async fn migration_preflight_preserves_existing_temporary_file() {
        let temp = tempfile::tempdir().unwrap();
        let existing = temp.path().join(".tmp");
        tokio::fs::write(&existing, b"keep this file")
            .await
            .unwrap();

        prepare_move_destination(temp.path()).await.unwrap();

        assert_eq!(tokio::fs::read(existing).await.unwrap(), b"keep this file");
    }

    #[tokio::test]
    async fn migration_preflight_reports_an_occupied_destination() {
        let temp = tempfile::tempdir().unwrap();
        let destination = temp.path().join("existing-file");
        tokio::fs::write(&destination, b"existing data")
            .await
            .unwrap();

        let error = prepare_move_destination(&destination)
            .await
            .unwrap_err()
            .to_string();

        assert!(
            error.contains(destination.to_string_lossy().as_ref()),
            "{error}"
        );
        assert!(error.contains("not a directory"), "{error}");
        assert_eq!(
            tokio::fs::read(destination).await.unwrap(),
            b"existing data"
        );
    }

    #[tokio::test]
    async fn missing_old_storage_does_not_block_switching_directories() {
        let temp = tempfile::tempdir().unwrap();
        let missing_root = temp.path().join("disconnected-drive");
        let new_root = temp.path().join("new-storage");

        for folder in ["caches", "profiles", "meta"] {
            let destination = new_root.join(folder);
            assert!(
                !prepare_directory_move(
                    &missing_root.join(folder),
                    &destination
                )
                .await
                .unwrap()
            );
            assert!(destination.is_dir());
        }
        assert!(!missing_root.exists(), "never recreate the old storage");
    }

    #[tokio::test]
    async fn move_plan_distinguishes_missing_folders_from_empty_folders() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("old");
        let destination = temp.path().join("new");
        tokio::fs::create_dir_all(source.join("caches"))
            .await
            .unwrap();
        tokio::fs::create_dir_all(source.join("profiles"))
            .await
            .unwrap();
        let profile = source.join("profiles/instance.json");
        tokio::fs::write(&profile, b"instance").await.unwrap();

        let mut paths = Vec::new();
        let mut bytes = 0;
        let mut missing = Vec::new();
        for folder in ["caches", "profiles", "meta"] {
            if !collect_directory_move_paths(
                &source.join(folder),
                &destination.join(folder),
                &mut paths,
                &mut bytes,
            )
            .await
            .unwrap()
            {
                missing.push(folder);
            }
        }
        assert_eq!(missing, ["meta"]);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].old, profile);
        assert_eq!(paths[0].new, destination.join("profiles/instance.json"));
        assert_eq!(bytes, b"instance".len() as u64);
        assert!(destination.join("meta").is_dir());
    }

    #[tokio::test]
    async fn existing_old_storage_is_still_migrated() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("old/profiles");
        let destination = temp.path().join("new/profiles");
        tokio::fs::create_dir_all(&source).await.unwrap();
        tokio::fs::write(source.join("instance.json"), b"instance")
            .await
            .unwrap();

        assert!(prepare_directory_move(&source, &destination).await.unwrap());
        assert!(destination.is_dir());
        assert_eq!(
            tokio::fs::read(source.join("instance.json")).await.unwrap(),
            b"instance"
        );
    }

    #[tokio::test]
    async fn malformed_old_storage_is_not_treated_as_missing() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("profiles");
        tokio::fs::write(&source, b"not a directory").await.unwrap();

        let error = prepare_directory_move(&source, &temp.path().join("new"))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains(source.to_string_lossy().as_ref()), "{error}");
        assert!(error.contains("not a directory"), "{error}");
    }
}

#[cfg(test)]
mod resolve_game_dir_tests {
    use super::DirectoryInfo;
    use std::path::PathBuf;

    fn dirs() -> DirectoryInfo {
        DirectoryInfo {
            settings_dir: PathBuf::from(r"C:\launcher\settings"),
            config_dir: PathBuf::from(r"C:\launcher"),
            app_identifier: "test".to_string(),
        }
    }

    #[test]
    fn server_directory_rejects_absolute_and_windows_alias_paths() {
        let dirs = dirs();
        assert_eq!(
            dirs.server_dir("server-1234").unwrap(),
            dirs.servers_dir().join("server-1234")
        );
        for id in [
            "../outside",
            "C:outside",
            "C:/outside",
            r"\outside",
            r"\\server\share",
            ".",
            "NUL",
            "server:stream",
            "server.",
        ] {
            assert!(dirs.server_dir(id).is_err(), "{id:?}");
        }
    }

    #[test]
    fn override_used_when_set_and_absolute() {
        let dirs = dirs();
        assert_eq!(
            dirs.resolve_game_dir("inst", Some(r"D:\Games\.minecraft")),
            PathBuf::from(r"D:\Games\.minecraft")
        );
    }

    #[test]
    fn managed_folder_used_without_override() {
        let dirs = dirs();
        assert_eq!(
            dirs.resolve_game_dir("inst", None),
            dirs.instances_dir().join("inst")
        );
    }

    #[test]
    fn managed_folder_used_for_empty_override() {
        let dirs = dirs();
        assert_eq!(
            dirs.resolve_game_dir("inst", Some("")),
            dirs.instances_dir().join("inst")
        );
    }

    #[test]
    fn managed_folder_used_for_relative_override() {
        // A relative override must be treated as unset to avoid a cwd-dependent
        // game working directory.
        let dirs = dirs();
        assert_eq!(
            dirs.resolve_game_dir("inst", Some(r"relative\dir")),
            dirs.instances_dir().join("inst")
        );
    }
}
