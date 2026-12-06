// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use crate::State;
use crate::event::InstancePayloadType;
use crate::event::emit::{emit_instance, emit_minecraft_crash_warning};
use crate::scheduler::order::instrument;
use crate::state::{
    DirectoryInfo, InstanceInstallStage, ProjectType, attached_world_data,
};
use crate::worlds::WorldType;
use futures::{
    FutureExt, StreamExt, future::BoxFuture, stream::FuturesUnordered,
};
use notify::event::{AccessKind, AccessMode};
use notify::{
    EventHandler, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use notify_debouncer_mini::{
    Config, DebounceEventResult, Debouncer, new_debouncer_opt,
};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime},
};
use tokio::sync::{RwLock, mpsc::channel};

use super::adapters::sqlite::instance_rows;
use super::config_sync::{CONFIG_FILE_NAME, CONFIG_FILE_TEMP_NAME};

struct ContentChangeWatcher(RecommendedWatcher);

#[derive(Default)]
struct ScreenshotReconciliations {
    active: HashSet<String>,
    dirty: HashSet<String>,
    jobs: FuturesUnordered<BoxFuture<'static, String>>,
}

impl ScreenshotReconciliations {
    fn enqueue(&mut self, instance_id: String) {
        self.enqueue_with(instance_id, |instance_id| async move {
            crate::api::instance::reconcile_screenshots(&instance_id).await
        });
    }

    fn enqueue_with<F, Fut>(&mut self, instance_id: String, run: F)
    where
        F: FnOnce(String) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = crate::Result<()>> + Send + 'static,
    {
        if !self.active.insert(instance_id.clone()) {
            self.dirty.insert(instance_id);
            return;
        }
        self.jobs.push(Box::pin(async move {
            let result = std::panic::AssertUnwindSafe(async {
                run(instance_id.clone()).await
            })
            .catch_unwind()
            .await;
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => tracing::debug!(%error, %instance_id, "Screenshot index reconciliation failed"),
                Err(_) => tracing::warn!(%instance_id, "Screenshot index reconciliation panicked"),
            }
            instance_id
        }));
    }

    async fn next(&mut self) {
        self.next_with(|instance_id| async move {
            crate::api::instance::reconcile_screenshots(&instance_id).await
        })
        .await;
    }

    async fn next_with<F, Fut>(&mut self, run: F)
    where
        F: FnOnce(String) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = crate::Result<()>> + Send + 'static,
    {
        if let Some(instance_id) = self.jobs.next().await {
            self.active.remove(&instance_id);
            if self.dirty.remove(&instance_id) {
                self.enqueue_with(instance_id, run);
            }
        }
    }
}

fn content_change_handler(mut handler: impl EventHandler) -> impl EventHandler {
    move |result: notify::Result<notify::Event>| {
        // The mini debouncer discards event kinds. Filter reads here so a scan
        // cannot invalidate itself by opening files (notably on Linux).
        if result.as_ref().is_ok_and(|event| {
            !event.need_rescan()
                && matches!(event.kind, EventKind::Access(kind) if kind != AccessKind::Close(AccessMode::Write))
        }) {
            return;
        }
        handler.handle_event(result);
    }
}

impl Watcher for ContentChangeWatcher {
    fn new<F: EventHandler>(
        event_handler: F,
        config: notify::Config,
    ) -> notify::Result<Self> {
        RecommendedWatcher::new(content_change_handler(event_handler), config)
            .map(Self)
    }

    fn watch(
        &mut self,
        path: &Path,
        recursive_mode: RecursiveMode,
    ) -> notify::Result<()> {
        self.0.watch(path, recursive_mode)
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        self.0.unwatch(path)
    }

    fn paths_mut(&mut self) -> Box<dyn notify::PathsMut + '_> {
        self.0.paths_mut()
    }

    fn configure(&mut self, config: notify::Config) -> notify::Result<bool> {
        self.0.configure(config)
    }

    fn kind() -> notify::WatcherKind {
        RecommendedWatcher::kind()
    }
}

pub struct FileWatcher {
    watcher: RwLock<Debouncer<ContentChangeWatcher>>,
    instance_ids: Arc<RwLock<HashMap<String, HashSet<String>>>>,
    content_changes: Arc<RwLock<HashMap<String, InstanceContentChangeState>>>,
    manual_import_directory: Arc<RwLock<Option<PathBuf>>>,
    manual_import_generation: Arc<AtomicU64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct InstanceContentWatchSnapshot {
    pub epoch: u64,
    pub generation: u64,
    pub dirty_paths: HashSet<String>,
    pub directory_dirty: bool,
}

#[derive(Default)]
struct InstanceContentChangeState {
    epoch: u64,
    generation: u64,
    dirty_paths: HashSet<String>,
    directory_dirty: bool,
    tracked_paths: HashSet<String>,
    committed_toggles: HashMap<String, CommittedToggle>,
}

#[derive(Clone)]
struct CommittedToggle {
    expires: Instant,
    file: Option<ToggleFileStamp>,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct ToggleFileStamp {
    bytes: u64,
    modified: SystemTime,
}

impl ToggleFileStamp {
    pub(super) async fn read(path: &Path) -> Option<Self> {
        let metadata = tokio::fs::symlink_metadata(path).await.ok()?;
        metadata.is_file().then_some(Self {
            bytes: metadata.len(),
            modified: metadata.modified().ok()?,
        })
    }
}

static NEXT_CONTENT_EPOCH: AtomicU64 = AtomicU64::new(1);

pub async fn init_watcher() -> crate::Result<FileWatcher> {
    let (tx, mut rx) = channel(1);
    let instance_ids =
        Arc::new(RwLock::new(HashMap::<String, HashSet<String>>::new()));
    let event_instance_ids = instance_ids.clone();
    let content_changes = Arc::new(RwLock::new(HashMap::<
        String,
        InstanceContentChangeState,
    >::new()));
    let event_content_changes = content_changes.clone();
    let manual_import_directory = Arc::new(RwLock::new(None::<PathBuf>));
    let event_manual_import_directory = manual_import_directory.clone();
    let manual_import_generation = Arc::new(AtomicU64::new(0));

    let file_watcher = new_debouncer_opt::<_, ContentChangeWatcher>(
        Config::default().with_timeout(Duration::from_secs_f32(1.0)),
        move |res: DebounceEventResult| {
            tx.blocking_send(res).ok();
        },
    )?;

    tokio::task::spawn(async move {
        let span = tracing::span!(tracing::Level::INFO, "init_watcher");
        tracing::info!(parent: &span, "Initing watcher");
        let mut screenshots = ScreenshotReconciliations::default();
        loop {
            let res = tokio::select! {
                res = rx.recv() => match res {
                    Some(res) => res,
                    None => break,
                },
                () = screenshots.next(), if !screenshots.jobs.is_empty() => continue,
            };
            let _span = span.enter();

            match res {
                Ok(events) => {
                    let _order_ids = instrument::hold(
                        "theseus::state::instances::watcher::FileWatcher.instance_ids",
                    );
                    // sched-order: theseus::state::instances::watcher::FileWatcher.instance_ids
                    let instance_ids = event_instance_ids.read().await;
                    instrument::touch(
                        "theseus::state::instances::watcher::FileWatcher.manual_import_directory",
                    );
                    // sched-order: theseus::state::instances::watcher::FileWatcher.manual_import_directory temporary
                    let manual_import_directory =
                        event_manual_import_directory.read().await.clone();
                    let mut emitted_events = HashSet::new();
                    let mut screenshot_instances = HashSet::new();
                    let mut synced_option_files =
                        HashMap::<String, HashSet<String>>::new();
                    let mut scan_manual_downloads = false;

                    for e in &events {
                        let direct_instances = instance_ids
                            .iter()
                            .filter_map(|(root, instance_ids)| {
                                let root = Path::new(root);
                                root.is_absolute()
                                    .then_some((root, instance_ids))
                                    .filter(|(root, _)| {
                                        e.path.starts_with(root)
                                    })
                            })
                            .max_by_key(|(root, _)| root.components().count())
                            .map(|(root, instance_ids)| {
                                (root.to_path_buf(), instance_ids.clone())
                            });
                        let mut instance_path = direct_instances
                            .as_ref()
                            .and_then(|(root, _)| root.file_name());

                        let mut found = false;
                        for component in e.path.components() {
                            if found {
                                instance_path = Some(component.as_os_str());
                                break;
                            }

                            if component.as_os_str()
                                == crate::state::dirs::INSTANCES_FOLDER_NAME
                            {
                                found = true;
                            }
                        }

                        if let Some(instance_path) = instance_path {
                            let instance_path_str =
                                instance_path.to_string_lossy().to_string();
                            let Some(instance_ids) = direct_instances
                                .as_ref()
                                .map(|(_, instance_ids)| instance_ids.clone())
                                .or_else(|| {
                                    instance_ids
                                        .get(&instance_path_str)
                                        .cloned()
                                })
                            else {
                                continue;
                            };
                            let relative_path = direct_instances
                                .as_ref()
                                .and_then(|(root, _)| {
                                    e.path.strip_prefix(root).ok()
                                })
                                .map(Path::to_path_buf)
                                .unwrap_or_else(|| {
                                    e.path
                                        .components()
                                        .skip_while(|component| {
                                            component.as_os_str()
                                                != instance_path
                                        })
                                        .skip(1)
                                        .collect()
                                });
                            let first_file_name = relative_path.iter().next();
                            let relative_path_string = relative_path
                                .to_string_lossy()
                                .replace('\\', "/");
                            for instance_id in instance_ids {
                                if let Some(file_name) = first_file_name
                                    .as_ref()
                                    .and_then(|name| name.to_str())
                                    .filter(|name| {
                                        matches!(
                                            *name,
                                            "command_history.txt"
                                                | "hotbar.nbt"
                                                | "options.txt"
                                                | "servers.dat"
                                                | "resourcepacks"
                                                | "datapacks"
                                        )
                                    })
                                {
                                    synced_option_files
                                        .entry(instance_id.clone())
                                        .or_default()
                                        .insert(file_name.to_owned());
                                }
                                if first_file_name
                                    .as_ref()
                                    .is_some_and(|x| *x == "screenshots")
                                {
                                    screenshot_instances
                                        .insert(instance_id.clone());
                                }
                                if !relative_path_string.is_empty() {
                                    record_upgrade_content_change(
                                        &event_content_changes,
                                        &instance_id,
                                        &relative_path_string,
                                    )
                                    .await;
                                }
                                if first_file_name
                                    .is_some_and(is_config_sync_file_name)
                                {
                                    continue;
                                }
                                let is_crash_report = first_file_name
                                    .as_ref()
                                    .is_some_and(|x| *x == "crash-reports")
                                    && e.path
                                        .extension()
                                        .as_ref()
                                        .is_some_and(|x| *x == "txt");
                                let is_jvm_crash =
                                    first_file_name.as_ref().is_some_and(|x| {
                                        x.to_string_lossy()
                                            .starts_with("hs_err_pid")
                                    }) && e
                                        .path
                                        .extension()
                                        .as_ref()
                                        .is_some_and(|x| *x == "log");
                                if is_crash_report || is_jvm_crash {
                                    crash_task(instance_id);
                                } else {
                                    let event = if first_file_name
                                        .as_ref()
                                        .is_some_and(|x| *x == "servers.dat")
                                    {
                                        Some(
                                            InstancePayloadType::ServersUpdated,
                                        )
                                    } else if first_file_name
                                        .as_ref()
                                        .is_some_and(|x| *x == "screenshots")
                                    {
                                        Some(
                                        InstancePayloadType::ScreenshotsUpdated,
                                    )
                                    } else if first_file_name
                                        .as_ref()
                                        .is_some_and(|x| {
                                            *x == "saves"
                                                && e.path
                                                    .file_name()
                                                    .as_ref()
                                                    .is_some_and(|x| {
                                                        *x == "level.dat"
                                                    })
                                        })
                                    {
                                        tracing::info!(
                                            "World updated: {}",
                                            e.path.display()
                                        );
                                        let world = e
                                            .path
                                            .parent()
                                            .unwrap()
                                            .file_name()
                                            .unwrap()
                                            .to_string_lossy()
                                            .to_string();
                                        if !e.path.is_file() {
                                            let instance_id =
                                                instance_id.clone();
                                            let world = world.clone();
                                            tokio::spawn(async move {
                                                if let Ok(state) = State::get().await
                                                && let Err(e) = attached_world_data::AttachedWorldData::remove_for_world(
                                                    &instance_id,
                                                    WorldType::Singleplayer,
                                                    &world,
                                                    &state.persistence
                                                ).await {
                                                    tracing::warn!("Failed to remove AttachedWorldData for '{world}': {e}")
                                                }
                                            });
                                        }
                                        Some(
                                            InstancePayloadType::WorldUpdated {
                                                world,
                                            },
                                        )
                                    } else if first_file_name
                                        .as_ref()
                                        .is_none_or(|x| *x != "saves")
                                        || affects_world_datapacks(
                                            &relative_path_string,
                                        )
                                    {
                                        (!is_committed_toggle_notification(
                                            &event_content_changes,
                                            &instance_id,
                                            &relative_path_string,
                                            &e.path,
                                        )
                                        .await)
                                            .then_some(
                                                InstancePayloadType::Synced,
                                            )
                                    } else {
                                        None
                                    };
                                    if let Some(event) = event
                                        && emitted_events.insert((
                                            instance_id.clone(),
                                            watch_event_key(&event),
                                        ))
                                    {
                                        let emit_instance_id =
                                            instance_id.clone();
                                        tokio::spawn(async move {
                                            let _ = emit_instance(
                                                &emit_instance_id,
                                                event,
                                            )
                                            .await;
                                        });
                                    }
                                }
                            }
                        } else if manual_import_directory.as_ref().is_some_and(
                            |directory| e.path.starts_with(directory),
                        ) {
                            scan_manual_downloads = true;
                        }
                    }
                    for instance_id in screenshot_instances {
                        screenshots.enqueue(instance_id);
                    }
                    for (instance_id, file_names) in synced_option_files {
                        tokio::spawn(async move {
                            for file_name in file_names {
                                if let Err(error) =
                                    crate::api::instance::reconcile_synced_option_file(
                                        &instance_id,
                                        &file_name,
                                    )
                                    .await
                                {
                                    tracing::error!(
                                        "Failed to reconcile {file_name} after filesystem change: {error}"
                                    );
                                }
                            }
                        });
                    }
                    if scan_manual_downloads
                        && let Some(directory) = manual_import_directory
                    {
                        tokio::spawn(async move {
                            if let Err(error) =
                                crate::api::curseforge::scan_pending_manual_downloads_in(
                                    &directory,
                                )
                                .await
                            {
                                tracing::warn!(
                                    "Unable to scan pending manual downloads: {error}"
                                );
                            }
                        });
                    }
                }
                Err(error) => tracing::warn!("Unable to watch file: {error}"),
            }
        }
    });

    Ok(FileWatcher {
        watcher: RwLock::new(file_watcher),
        instance_ids,
        content_changes,
        manual_import_directory,
        manual_import_generation,
    })
}

impl FileWatcher {
    pub(super) async fn remember_committed_toggles(
        &self,
        instance_id: &str,
        files: impl IntoIterator<Item = (String, String, ToggleFileStamp)>,
    ) {
        let mut changes = self.content_changes.write().await;
        let Some(change) = changes.get_mut(instance_id) else {
            return;
        };
        let now = Instant::now();
        change
            .committed_toggles
            .retain(|_, receipt| receipt.expires > now);
        // The file watcher batches notifications on a one-second timer.
        let expires = now + Duration::from_secs(3);
        for (source, destination, stamp) in files {
            change.committed_toggles.insert(
                source,
                CommittedToggle {
                    expires,
                    file: None,
                },
            );
            change.committed_toggles.insert(
                destination,
                CommittedToggle {
                    expires,
                    file: Some(stamp),
                },
            );
        }
    }

    pub(crate) async fn track_upgrade_source(
        &self,
        instance_id: &str,
        paths: impl IntoIterator<Item = String>,
    ) -> Option<InstanceContentWatchSnapshot> {
        let mut changes = self.content_changes.write().await;
        let change = changes.get_mut(instance_id)?;
        change.tracked_paths.extend(paths);
        Some(change.snapshot())
    }

    pub(crate) async fn content_watch_snapshot(
        &self,
        instance_id: &str,
    ) -> Option<InstanceContentWatchSnapshot> {
        self.content_changes
            .read()
            .await
            .get(instance_id)
            .map(InstanceContentChangeState::snapshot)
    }

    pub(crate) async fn clear_content_changes_if_generation(
        &self,
        instance_id: &str,
        generation: u64,
    ) {
        let mut changes = self.content_changes.write().await;
        let Some(change) = changes.get_mut(instance_id) else {
            return;
        };
        if change.generation == generation {
            change.dirty_paths.clear();
            change.directory_dirty = false;
        }
    }

    #[cfg(test)]
    pub(crate) async fn record_upgrade_content_change(
        &self,
        instance_id: &str,
        relative_path: &str,
    ) {
        record_upgrade_content_change(
            &self.content_changes,
            instance_id,
            relative_path,
        )
        .await;
    }

    pub(crate) async fn configure_manual_import_directory(
        &self,
        directory: Option<PathBuf>,
    ) -> crate::Result<()> {
        instrument::touch(
            "theseus::state::instances::watcher::FileWatcher.manual_import_directory",
        );
        // sched-order: theseus::state::instances::watcher::FileWatcher.manual_import_directory temporary
        let current = self.manual_import_directory.read().await.clone();
        if current == directory {
            return Ok(());
        }

        let _order_watcher = instrument::hold(
            "theseus::state::instances::watcher::FileWatcher.watcher",
        );
        // sched-order: theseus::state::instances::watcher::FileWatcher.watcher
        let mut debouncer = self.watcher.write().await;
        if let Some(directory) = directory.as_ref() {
            debouncer
                .watcher()
                .watch(directory, RecursiveMode::NonRecursive)?;
        }
        if let Some(current) = current.as_ref() {
            let _ = debouncer.watcher().unwatch(current);
        }
        instrument::touch(
            "theseus::state::instances::watcher::FileWatcher.manual_import_directory",
        );
        // sched-order: theseus::state::instances::watcher::FileWatcher.manual_import_directory temporary
        *self.manual_import_directory.write().await = directory;
        let generation = self
            .manual_import_generation
            .fetch_add(1, Ordering::Relaxed)
            + 1;
        instrument::touch(
            "theseus::state::instances::watcher::FileWatcher.manual_import_directory",
        );
        // sched-order: theseus::state::instances::watcher::FileWatcher.manual_import_directory temporary
        let Some(directory) = self.manual_import_directory.read().await.clone()
        else {
            return Ok(());
        };
        let active_generation = self.manual_import_generation.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(3));
            interval.set_missed_tick_behavior(
                tokio::time::MissedTickBehavior::Skip,
            );
            loop {
                interval.tick().await;
                if active_generation.load(Ordering::Relaxed) != generation {
                    break;
                }
                if let Err(error) =
                    crate::api::curseforge::scan_pending_manual_downloads_in(
                        &directory,
                    )
                    .await
                {
                    tracing::warn!(
                        "Unable to poll pending manual downloads: {error}"
                    );
                }
            }
        });
        Ok(())
    }
}

async fn is_committed_toggle_notification(
    changes: &RwLock<HashMap<String, InstanceContentChangeState>>,
    instance_id: &str,
    relative_path: &str,
    path: &Path,
) -> bool {
    let receipt = changes
        .read()
        .await
        .get(instance_id)
        .and_then(|state| state.committed_toggles.get(relative_path))
        .cloned();
    let Some(receipt) =
        receipt.filter(|receipt| receipt.expires > Instant::now())
    else {
        return false;
    };
    match receipt.file {
        Some(expected) => ToggleFileStamp::read(path).await == Some(expected),
        None => {
            matches!(tokio::fs::symlink_metadata(path).await, Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        }
    }
}

#[cfg(test)]
mod committed_toggle_tests {
    use super::*;

    #[tokio::test]
    async fn committed_toggle_ignores_match_but_reports_following_external_edits()
     {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("a.jar");
        let destination = root.path().join("a.jar.disabled");
        tokio::fs::write(&source, b"before").await.unwrap();
        let stamp = ToggleFileStamp::read(&source).await.unwrap();
        tokio::fs::rename(&source, &destination).await.unwrap();
        let watcher = init_watcher().await.unwrap();
        watcher
            .content_changes
            .write()
            .await
            .insert("instance".into(), new_instance_content_change_state());
        watcher
            .remember_committed_toggles(
                "instance",
                [("a.jar".into(), "a.jar.disabled".into(), stamp)],
            )
            .await;
        let matches = |relative_path, path| {
            is_committed_toggle_notification(
                &watcher.content_changes,
                "instance",
                relative_path,
                path,
            )
        };

        assert!(matches("a.jar", &source).await);
        assert!(matches("a.jar.disabled", &destination).await);
        tokio::fs::write(&destination, b"changed after rename")
            .await
            .unwrap();
        tokio::fs::write(&source, b"recreated").await.unwrap();
        assert!(!matches("a.jar", &source).await);
        assert!(!matches("a.jar.disabled", &destination).await);
    }
}

pub(crate) async fn watch_instances_init(
    watcher: &FileWatcher,
    dirs: &DirectoryInfo,
    pool: &sqlx::SqlitePool,
) {
    let Ok(instances) = instance_rows::list_instances(pool).await else {
        return;
    };

    let mut synced_instance_ids = Vec::with_capacity(instances.len());
    for instance in instances {
        let Ok(content_root) =
            crate::state::instances::commands::instance_content_root(
                dirs, &instance,
            )
        else {
            tracing::warn!(
                instance_id = instance.id,
                "Unable to resolve instance content root for watcher"
            );
            continue;
        };
        watch_instance_folder(
            &instance.id,
            &instance.path,
            &content_root,
            watcher,
        )
        .await;
        synced_instance_ids.push(instance.id);
    }

    // Register every watcher before reconciliation can wait on file or core
    // transactions. The tracked startup task then reconciles serially instead
    // of creating one competing database writer per installed instance.
    for instance_id in synced_instance_ids {
        if let Err(error) =
            crate::api::instance::synced_options::reconcile_instance(
                &instance_id,
            )
            .await
        {
            tracing::debug!(%instance_id, %error, "Initial synced option reconciliation failed");
        }
    }
}

pub(crate) async fn watch_instance_folder(
    instance_id: &str,
    instance_path: &str,
    full_instance_path: &Path,
    watcher: &FileWatcher,
) {
    let Ok(metadata) = tokio::fs::metadata(full_instance_path).await else {
        return;
    };

    if !metadata.is_dir() {
        return;
    }

    let mut to_watch = Vec::new();
    for full_path in instance_watch_paths(full_instance_path) {
        if full_path == full_instance_path {
            // The root is watched non-recursively after the subfolders.
            continue;
        }
        let meta = tokio::fs::symlink_metadata(&full_path).await;
        let exists = meta.is_ok();
        let is_symlink = meta.ok().is_some_and(|m| m.file_type().is_symlink());
        let sub_path = full_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        if !exists
            && !is_symlink
            && !sub_path.contains('.')
            && let Err(e) = crate::util::io::create_dir_all(&full_path).await
        {
            tracing::error!(
                "Failed to create directory for watcher {full_path:?}: {e}"
            );
            return;
        }

        to_watch.push(full_path);
    }

    let full_instance_path_key =
        full_instance_path.to_string_lossy().to_string();
    let _order_watcher = instrument::hold(
        "theseus::state::instances::watcher::FileWatcher.watcher",
    );
    // sched-order: theseus::state::instances::watcher::FileWatcher.watcher
    let mut debouncer = watcher.watcher.write().await;
    instrument::touch(
        "theseus::state::instances::watcher::FileWatcher.instance_ids",
    );
    // sched-order: theseus::state::instances::watcher::FileWatcher.instance_ids temporary
    let is_watched = watcher
        .instance_ids
        .read()
        .await
        .contains_key(&full_instance_path_key);
    if !is_watched {
        for full_path in &to_watch {
            if let Err(e) = debouncer
                .watcher()
                .watch(full_path, RecursiveMode::Recursive)
            {
                tracing::error!(
                    "Failed to watch directory for watcher {full_path:?}: {e}"
                );
                return;
            }
        }

        if let Err(e) = debouncer
            .watcher()
            .watch(full_instance_path, RecursiveMode::NonRecursive)
        {
            tracing::error!(
                "Failed to watch root instance directory for watcher {full_instance_path:?}: {e}"
            );
        }
    }

    let _order_ids = instrument::hold(
        "theseus::state::instances::watcher::FileWatcher.instance_ids",
    );
    // sched-order: theseus::state::instances::watcher::FileWatcher.instance_ids
    let mut instance_ids = watcher.instance_ids.write().await;
    instance_ids
        .entry(instance_path.to_string())
        .or_default()
        .insert(instance_id.to_string());
    instance_ids
        .entry(full_instance_path_key)
        .or_default()
        .insert(instance_id.to_string());
    // sched-order-release: theseus::state::instances::watcher::FileWatcher.instance_ids
    drop(instance_ids);
    drop(_order_ids);
    // sched-order-release: theseus::state::instances::watcher::FileWatcher.watcher
    drop(debouncer);
    drop(_order_watcher);
    instrument::touch(
        "theseus::state::instances::watcher::FileWatcher.content_changes",
    );
    // sched-order: theseus::state::instances::watcher::FileWatcher.content_changes temporary
    watcher
        .content_changes
        .write()
        .await
        .insert(instance_id.to_string(), new_instance_content_change_state());
}

/// Stops watching an instance folder and forgets its instance-id mapping.
///
/// Used when the instance folder is about to be renamed or replaced. On
/// Windows an active watch keeps an open directory handle, which blocks
/// renaming the folder with `ERROR_ACCESS_DENIED`; the folder must be
/// unwatched first and re-registered afterwards.
pub(crate) async fn unwatch_instance_folder(
    instance_path: &str,
    full_instance_path: &Path,
    watcher: &FileWatcher,
) {
    let full_instance_path_key =
        full_instance_path.to_string_lossy().to_string();
    let _order_watcher = instrument::hold(
        "theseus::state::instances::watcher::FileWatcher.watcher",
    );
    // sched-order: theseus::state::instances::watcher::FileWatcher.watcher
    let mut debouncer = watcher.watcher.write().await;
    let (removed_instance_ids, should_unwatch) = {
        let _order_ids = instrument::hold(
            "theseus::state::instances::watcher::FileWatcher.instance_ids",
        );
        // sched-order: theseus::state::instances::watcher::FileWatcher.instance_ids
        let mut mappings = watcher.instance_ids.write().await;
        let removed_instance_ids =
            mappings.remove(instance_path).unwrap_or_default();
        let mut should_unwatch = false;
        if let Some(shared_ids) = mappings.get_mut(&full_instance_path_key) {
            for instance_id in &removed_instance_ids {
                shared_ids.remove(instance_id);
            }
            if shared_ids.is_empty() {
                mappings.remove(&full_instance_path_key);
                should_unwatch = true;
            }
        }
        (removed_instance_ids, should_unwatch)
    };
    if should_unwatch {
        for full_path in instance_watch_paths(full_instance_path) {
            let _ = debouncer.watcher().unwatch(&full_path);
        }
    }
    // sched-order-release: theseus::state::instances::watcher::FileWatcher.watcher
    drop(debouncer);
    drop(_order_watcher);
    for instance_id in removed_instance_ids {
        instrument::touch(
            "theseus::state::instances::watcher::FileWatcher.content_changes",
        );
        // sched-order: theseus::state::instances::watcher::FileWatcher.content_changes temporary
        watcher.content_changes.write().await.remove(&instance_id);
    }
}

impl InstanceContentChangeState {
    fn snapshot(&self) -> InstanceContentWatchSnapshot {
        InstanceContentWatchSnapshot {
            epoch: self.epoch,
            generation: self.generation,
            dirty_paths: self.dirty_paths.clone(),
            directory_dirty: self.directory_dirty,
        }
    }
}

fn new_instance_content_change_state() -> InstanceContentChangeState {
    InstanceContentChangeState {
        epoch: NEXT_CONTENT_EPOCH.fetch_add(1, Ordering::Relaxed),
        ..InstanceContentChangeState::default()
    }
}

fn is_upgrade_content_change(
    relative_path: &str,
    tracked_paths: &HashSet<String>,
) -> bool {
    let normalized = relative_path.replace('\\', "/");
    let top_level = normalized.split('/').next().unwrap_or_default();
    matches!(
        top_level,
        "mods" | "resourcepacks" | "shaderpacks" | "datapacks"
    ) || tracked_paths.contains(&normalized)
}

fn affects_world_datapacks(relative_path: &str) -> bool {
    let mut components = relative_path.split('/');
    components.next() == Some("saves")
        && (components.next().is_none()
            || matches!(components.next(), None | Some("datapacks")))
}

fn watch_event_key(
    event: &InstancePayloadType,
) -> (std::mem::Discriminant<InstancePayloadType>, Option<String>) {
    (
        std::mem::discriminant(event),
        match event {
            InstancePayloadType::WorldUpdated { world } => Some(world.clone()),
            _ => None,
        },
    )
}

async fn record_upgrade_content_change(
    content_changes: &RwLock<HashMap<String, InstanceContentChangeState>>,
    instance_id: &str,
    relative_path: &str,
) {
    let mut content_changes = content_changes.write().await;
    if let Some(change) = content_changes.get_mut(instance_id)
        && is_upgrade_content_change(relative_path, &change.tracked_paths)
    {
        change.generation = change.generation.wrapping_add(1);
        change.dirty_paths.insert(relative_path.replace('\\', "/"));
        change.directory_dirty = true;
    }
}

/// All paths `watch_instance_folder` registers for a single instance,
/// including the root, so `unwatch_instance_folder` can release them again.
fn instance_watch_paths(full_instance_path: &Path) -> Vec<PathBuf> {
    // `saves` is both a ProjectType folder and part of the crash-report
    // extras; deduplicate so watch/unwatch stay symmetric (a leftover watch
    // handle on a subfolder keeps Windows from renaming the instance root).
    let mut seen = HashSet::new();
    let mut paths = Vec::new();
    for sub in ProjectType::iterator().map(|x| x.get_folder()).chain([
        "crash-reports",
        "saves",
        "screenshots",
    ]) {
        let full_path = full_instance_path.join(sub);
        if seen.insert(full_path.clone()) {
            paths.push(full_path);
        }
    }
    paths.push(full_instance_path.to_path_buf());
    paths
}

fn crash_task(instance_id: String) {
    tokio::task::spawn(async move {
        let res = async {
            let state = State::get().await?;
            let Some(instance) =
                instance_rows::get_instance_by_id(&instance_id, &state.pool)
                    .await?
            else {
                return Ok(());
            };

            if instance.install_stage == InstanceInstallStage::Installed {
                emit_minecraft_crash_warning(&instance_id, &instance.name)
                    .await?;
            }

            Ok::<(), crate::Error>(())
        }
        .await;

        match res {
            Ok(()) => {}
            Err(err) => {
                tracing::warn!("Unable to send crash report to frontend: {err}")
            }
        };
    });
}

fn is_config_sync_file_name(name: &std::ffi::OsStr) -> bool {
    let name = name.to_string_lossy();
    name == CONFIG_FILE_NAME || name == CONFIG_FILE_TEMP_NAME
}

#[cfg(test)]
mod screenshot_reconciliation_tests {
    use super::*;
    use std::future::Future;
    use std::sync::atomic::AtomicUsize;

    fn poll_jobs(queue: &mut ScreenshotReconciliations) {
        let mut next = std::pin::pin!(queue.next());
        let mut context =
            std::task::Context::from_waker(std::task::Waker::noop());
        assert!(next.as_mut().poll(&mut context).is_pending());
    }

    #[tokio::test]
    async fn screenshot_events_merge_across_batches_without_losing_dirty_rerun()
    {
        let mut queue = ScreenshotReconciliations::default();
        let first = Arc::new(tokio::sync::Notify::new());
        let runs = Arc::new(AtomicUsize::new(0));
        let signal = first.clone();
        let counter = runs.clone();
        queue.enqueue_with("one".into(), move |_| async move {
            counter.fetch_add(1, Ordering::SeqCst);
            signal.notified().await;
            Ok(())
        });
        poll_jobs(&mut queue);
        for _ in 0..200 {
            queue.enqueue_with("one".into(), |_| async {
                panic!("duplicate scan started")
            });
        }
        queue.enqueue_with("two".into(), |_| async { Ok(()) });
        assert_eq!(queue.jobs.len(), 2);
        assert_eq!(queue.dirty.len(), 1);
        queue.next_with(|_| async { Ok(()) }).await;
        assert!(queue.active.contains("one"));
        first.notify_one();
        let counter = runs.clone();
        queue
            .next_with(move |instance_id| async move {
                assert_eq!(instance_id, "one");
                counter.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
            .await;
        assert_eq!(
            queue.jobs.len(),
            1,
            "dirty events schedule a follow-up scan"
        );
        queue.next_with(|_| async { Ok(()) }).await;
        assert_eq!(runs.load(Ordering::SeqCst), 2);
        assert!(queue.jobs.is_empty());
        assert!(queue.active.is_empty());
        assert!(queue.dirty.is_empty());
    }

    #[tokio::test]
    async fn screenshot_reconciliation_failure_and_panic_release_the_instance()
    {
        let mut queue = ScreenshotReconciliations::default();
        queue.enqueue_with("failure".into(), |_| async {
            Err(crate::ErrorKind::OtherError("fixture failure".into()).into())
        });
        queue.enqueue_with("panic".into(), |_| async {
            panic!("fixture panic")
        });
        queue.next_with(|_| async { Ok(()) }).await;
        queue.next_with(|_| async { Ok(()) }).await;
        assert!(queue.active.is_empty());
        queue.enqueue_with("failure".into(), |_| async { Ok(()) });
        queue.enqueue_with("panic".into(), |_| async { Ok(()) });
        queue.next_with(|_| async { Ok(()) }).await;
        queue.next_with(|_| async { Ok(()) }).await;
        assert!(queue.active.is_empty());
    }

    #[tokio::test]
    async fn dropping_screenshot_queue_cancels_owned_reconciliation() {
        struct Dropped(Arc<std::sync::atomic::AtomicBool>);
        impl Drop for Dropped {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let dropped = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let guard = Dropped(dropped.clone());
        let mut queue = ScreenshotReconciliations::default();
        queue.enqueue_with("one".into(), move |_| async move {
            let _guard = guard;
            std::future::pending::<()>().await;
            Ok(())
        });
        poll_jobs(&mut queue);
        drop(queue);
        assert!(dropped.load(Ordering::SeqCst));
    }
}

#[cfg(test)]
mod shared_root_tests {
    use super::*;

    #[tokio::test]
    async fn shared_root_keeps_remaining_instance_watched() {
        let root = tempfile::tempdir().unwrap();
        let watcher = init_watcher().await.unwrap();
        let root_key = root.path().to_string_lossy().to_string();

        watch_instance_folder("instance-one", "one", root.path(), &watcher)
            .await;
        watch_instance_folder("instance-two", "two", root.path(), &watcher)
            .await;

        assert_eq!(
            watcher
                .instance_ids
                .read()
                .await
                .get(&root_key)
                .cloned()
                .unwrap_or_default(),
            HashSet::from([
                "instance-one".to_string(),
                "instance-two".to_string(),
            ])
        );

        unwatch_instance_folder("one", root.path(), &watcher).await;

        assert_eq!(
            watcher
                .instance_ids
                .read()
                .await
                .get(&root_key)
                .cloned()
                .unwrap_or_default(),
            HashSet::from(["instance-two".to_string()])
        );
        assert!(
            watcher
                .content_watch_snapshot("instance-one")
                .await
                .is_none()
        );
        assert!(
            watcher
                .content_watch_snapshot("instance-two")
                .await
                .is_some()
        );

        unwatch_instance_folder("two", root.path(), &watcher).await;
        assert!(watcher.instance_ids.read().await.get(&root_key).is_none());
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn watched_instance_folder_cannot_be_renamed_on_windows() {
        let temp = tempfile::tempdir().unwrap();
        let dirs = DirectoryInfo {
            settings_dir: temp.path().to_path_buf(),
            config_dir: temp.path().to_path_buf(),
            app_identifier: "test".to_string(),
        };
        let watcher = init_watcher().await.unwrap();
        let instance_path = "watched-instance";
        let full_path = dirs.instances_dir().join(instance_path);
        std::fs::create_dir_all(&full_path).unwrap();

        watch_instance_folder(
            "instance-1",
            instance_path,
            &full_path,
            &watcher,
        )
        .await;

        // On Windows, an active watch keeps a directory handle open and blocks
        // renaming the instance folder (ERROR_ACCESS_DENIED). This is the
        // failure the symlink import used to hit.
        let rename_result = std::fs::rename(
            &full_path,
            temp.path().join("watched-instance.bak"),
        );
        assert!(
            rename_result.is_err(),
            "a watched folder must not be renameable on Windows"
        );

        // The import flow unwatches the folder first; after that the rename
        // must succeed (the watcher closes its handles asynchronously, so a
        // short retry window is needed).
        unwatch_instance_folder(instance_path, &full_path, &watcher).await;

        let mut renamed = false;
        for _ in 0..20 {
            match std::fs::rename(
                &full_path,
                temp.path().join("watched-instance.bak"),
            ) {
                Ok(()) => {
                    renamed = true;
                    break;
                }
                Err(error)
                    if error.kind() == std::io::ErrorKind::PermissionDenied =>
                {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Err(error) => panic!("unexpected rename error: {error:?}"),
            }
        }
        assert!(
            renamed,
            "rename should succeed after the folder is unwatched"
        );

        drop(watcher);
    }
}

#[cfg(test)]
mod config_file_name_tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn recognizes_sync_config_files_but_not_other_instance_events() {
        assert!(is_config_sync_file_name(OsStr::new("axolotl_config.json")));
        assert!(is_config_sync_file_name(OsStr::new(
            "axolotl_config.json.tmp"
        )));
        assert!(!is_config_sync_file_name(OsStr::new("mods")));
        assert!(!is_config_sync_file_name(OsStr::new("servers.dat")));
    }

    #[tokio::test]
    async fn content_change_tracking_ignores_unrelated_paths() {
        let watcher = init_watcher().await.unwrap();
        watcher.content_changes.write().await.insert(
            "instance".to_string(),
            new_instance_content_change_state(),
        );
        watcher
            .track_upgrade_source(
                "instance",
                ["schematics/existing.schem".to_string()],
            )
            .await;

        watcher
            .record_upgrade_content_change("instance", "config/options.txt")
            .await;
        watcher
            .record_upgrade_content_change(
                "instance",
                "schematics/existing.schem",
            )
            .await;
        watcher
            .record_upgrade_content_change("instance", "mods/new.jar")
            .await;

        let snapshot =
            watcher.content_watch_snapshot("instance").await.unwrap();
        assert_eq!(snapshot.generation, 2);
        assert!(snapshot.dirty_paths.contains("mods/new.jar"));
        assert!(snapshot.dirty_paths.contains("schematics/existing.schem"));
        assert!(!snapshot.dirty_paths.contains("config/options.txt"));
    }

    #[tokio::test]
    async fn concurrent_content_notifications_do_not_lose_generation() {
        let watcher = Arc::new(init_watcher().await.unwrap());
        watcher.content_changes.write().await.insert(
            "instance".to_string(),
            new_instance_content_change_state(),
        );
        let mut tasks = Vec::new();
        for index in 0..32 {
            let watcher = Arc::clone(&watcher);
            tasks.push(tokio::spawn(async move {
                watcher
                    .record_upgrade_content_change(
                        "instance",
                        &format!("mods/{index}.jar"),
                    )
                    .await;
            }));
        }
        for task in tasks {
            task.await.unwrap();
        }

        let snapshot =
            watcher.content_watch_snapshot("instance").await.unwrap();
        assert_eq!(snapshot.generation, 32);
        assert_eq!(snapshot.dirty_paths.len(), 32);
    }

    #[tokio::test]
    async fn watcher_reinitialization_changes_content_epoch() {
        let first = init_watcher().await.unwrap();
        let second = init_watcher().await.unwrap();
        first.content_changes.write().await.insert(
            "instance".to_string(),
            new_instance_content_change_state(),
        );
        second.content_changes.write().await.insert(
            "instance".to_string(),
            new_instance_content_change_state(),
        );
        assert_ne!(
            first
                .content_watch_snapshot("instance")
                .await
                .unwrap()
                .epoch,
            second
                .content_watch_snapshot("instance")
                .await
                .unwrap()
                .epoch
        );
    }
}

#[cfg(test)]
mod content_event_tests {
    use super::*;
    use notify::event::{
        CreateKind, DataChange, Flag, ModifyKind, RemoveKind, RenameMode,
    };

    #[test]
    fn save_folder_changes_only_refresh_content_for_worlds_and_datapacks() {
        for path in [
            "saves",
            "saves/world",
            "saves/world/datapacks",
            "saves/world/datapacks/new.zip",
        ] {
            assert!(affects_world_datapacks(path));
        }
        for path in [
            "mods/test.jar",
            "saves/world/level.dat",
            "saves/world/region/r.0.0.mca",
        ] {
            assert!(!affects_world_datapacks(path));
        }
    }

    #[test]
    fn mixed_events_do_not_hide_content_changes_in_the_same_batch() {
        let mut seen = HashSet::new();
        for event in [
            InstancePayloadType::ScreenshotsUpdated,
            InstancePayloadType::ServersUpdated,
            InstancePayloadType::WorldUpdated {
                world: "first".into(),
            },
            InstancePayloadType::WorldUpdated {
                world: "second".into(),
            },
            InstancePayloadType::Synced,
        ] {
            assert!(seen.insert(watch_event_key(&event)));
        }
        assert!(!seen.insert(watch_event_key(&InstancePayloadType::Synced)));
    }

    #[test]
    fn ignores_access_events_before_debouncing() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut handler = content_change_handler(move |event| {
            tx.send(event).unwrap();
        });
        for kind in [
            AccessKind::Any,
            AccessKind::Read,
            AccessKind::Open(AccessMode::Any),
            AccessKind::Open(AccessMode::Read),
            AccessKind::Open(AccessMode::Write),
            AccessKind::Close(AccessMode::Read),
            AccessKind::Close(AccessMode::Any),
            AccessKind::Other,
        ] {
            handler
                .handle_event(Ok(notify::Event::new(EventKind::Access(kind))));
        }
        assert!(matches!(
            rx.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        ));
    }

    #[test]
    fn preserves_mutations_rescans_and_errors_before_debouncing() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut handler = content_change_handler(move |event| {
            tx.send(event).unwrap();
        });
        for kind in [
            EventKind::Any,
            EventKind::Other,
            EventKind::Access(AccessKind::Close(AccessMode::Write)),
            EventKind::Create(CreateKind::File),
            EventKind::Modify(ModifyKind::Data(DataChange::Content)),
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)),
            EventKind::Remove(RemoveKind::File),
        ] {
            let event = notify::Event::new(kind)
                .add_path(PathBuf::from("mods/example.jar"));
            handler.handle_event(Ok(event.clone()));
            assert_eq!(rx.try_recv().unwrap().unwrap(), event);
        }
        let rescan = notify::Event::new(EventKind::Access(AccessKind::Read))
            .set_flag(Flag::Rescan);
        handler.handle_event(Ok(rescan.clone()));
        assert_eq!(rx.try_recv().unwrap().unwrap(), rescan);
        handler.handle_event(Err(notify::Error::generic("watch failed")));
        assert_eq!(
            rx.try_recv().unwrap().unwrap_err().to_string(),
            "watch failed"
        );
    }

    async fn wait_for_content_change(
        watcher: &FileWatcher,
        previous_generation: u64,
        path: &str,
    ) -> InstanceContentWatchSnapshot {
        tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                let snapshot =
                    watcher.content_watch_snapshot("instance").await.unwrap();
                if snapshot.generation > previous_generation
                    && snapshot.dirty_paths.contains(path)
                {
                    return snapshot;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no content change received for {path}"))
    }

    #[tokio::test]
    async fn reads_leave_content_generation_unchanged_but_mutations_update_it()
    {
        let root = tempfile::tempdir().unwrap();
        let mods = root.path().join("mods");
        std::fs::create_dir_all(&mods).unwrap();
        let existing = mods.join("existing.jar");
        std::fs::write(&existing, b"initial content").unwrap();
        let deleted = mods.join("deleted.jar");
        std::fs::write(&deleted, b"content to delete").unwrap();
        let metadata = std::fs::metadata(&existing).unwrap();
        let watcher = init_watcher().await.unwrap();
        watch_instance_folder("instance", "instance", root.path(), &watcher)
            .await;
        let initial = watcher.content_watch_snapshot("instance").await.unwrap();

        for _ in 0..3 {
            assert_eq!(std::fs::read(&existing).unwrap(), b"initial content");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        // Batch mode may take twice the one-second debounce timeout.
        tokio::time::sleep(Duration::from_secs(3)).await;
        let after_reads = std::fs::metadata(&existing).unwrap();
        assert_eq!(metadata.len(), after_reads.len());
        assert_eq!(
            metadata.modified().unwrap(),
            after_reads.modified().unwrap()
        );
        assert_eq!(
            watcher.content_watch_snapshot("instance").await.unwrap(),
            initial
        );

        std::fs::write(&existing, b"changed content").unwrap();
        let changed = wait_for_content_change(
            &watcher,
            initial.generation,
            "mods/existing.jar",
        )
        .await;
        assert!(changed.directory_dirty);

        let created = mods.join("created.jar");
        std::fs::write(&created, b"new content").unwrap();
        let changed = wait_for_content_change(
            &watcher,
            changed.generation,
            "mods/created.jar",
        )
        .await;

        let renamed = mods.join("renamed.jar");
        std::fs::rename(&created, &renamed).unwrap();
        let changed = wait_for_content_change(
            &watcher,
            changed.generation,
            "mods/renamed.jar",
        )
        .await;

        std::fs::remove_file(&deleted).unwrap();
        wait_for_content_change(
            &watcher,
            changed.generation,
            "mods/deleted.jar",
        )
        .await;
        unwatch_instance_folder("instance", root.path(), &watcher).await;
    }
}
