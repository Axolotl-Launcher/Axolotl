// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! A content view and its revision read from one database snapshot.

use super::Handle;
use crate::resources::{ResourceId, SourceId};
use crate::state::instances::adapters::sqlite::resource_rows::{
    EntryProject, ResourceStore, entry_identities, project_key,
};
use crate::state::instances::adapters::sqlite::{instance_rows, links};
use crate::state::instances::{
    ContentEntry, ContentSet, Instance, InstanceFile, InstanceLink, PackMember,
    PendingManualDownload,
};
use crate::state::{ContentProvider, ContentProviderRef};
use sqlx::Row;
use std::collections::{HashMap, HashSet};

pub(crate) struct SnapshotRecords {
    pub pack_presentation: Option<super::content_refresh_pack::PackRecord>,
    pub fingerprints: HashMap<
        String,
        super::content_file_fingerprints::FileFingerprintRecord,
    >,
    pub presentations: HashMap<
        String,
        super::content_refresh_presentations::PresentationRecord,
    >,
    pub instance: Instance,
    pub content_set: ContentSet,
    pub link: InstanceLink,
    pub files: Vec<InstanceFile>,
    pub entries: Vec<ContentEntry>,
    pub members: Vec<PackMember>,
    pub pending: Vec<PendingManualDownload>,
    pub dependencies:
        HashMap<String, crate::state::instances::ContentDependencyInfo>,
    pub references: HashMap<String, Vec<ContentProviderRef>>,
    pub unreadable_modrinth_refs: HashSet<String>,
    pub origins: HashMap<String, ContentProvider>,
    pub artifacts:
        HashMap<String, crate::resources::installed::InstalledArtifactRecord>,
    pub entry_resources: HashMap<String, ResourceId>,
    pub pack_resources: HashMap<String, ResourceId>,
    pub pack_resource: Option<ResourceId>,
    pub preferred_source: SourceId,
    pub checks: Vec<(
        super::content_refresh_checks::RefreshCheckKey,
        super::content_refresh_checks::RefreshCheckRecord,
    )>,
}

pub(crate) async fn get(
    handle: &Handle,
    instance_id: &str,
) -> crate::Result<SnapshotRecords> {
    use super::Collection as _;

    use crate::state::instances::adapters::sqlite::{
        content_entries, content_sets, files, pack_members,
    };
    // Shared-memory configuration and rollback-journal domains must reserve
    // their snapshot together. Otherwise a reader can hold instances.db while
    // waiting for a configuration writer whose commit waits for that reader.
    let stable = handle
        .pool()
        .connect_options()
        .get_filename()
        .file_name()
        .is_some_and(|name| name == "system.db");
    let (mut tx, tx_diagnostics) =
        crate::state::store::lock_diagnostics::begin(
            handle.pool(),
            if stable { "BEGIN IMMEDIATE" } else { "BEGIN" },
        )
        .await?;
    let instance = get_instance(&mut tx, instance_id).await?;
    let content_set =
        content_sets::get_applied_content_set(instance_id, &mut *tx)
            .await?
            .ok_or_else(|| {
                crate::ErrorKind::InputError(
                    "Instance has no applied content set".into(),
                )
            })?;
    #[cfg(test)]
    pause::between_reads().await;
    let link = links::get_instance_link(instance_id, &mut *tx).await?;
    let files = files::get_instance_files(instance_id, &mut *tx).await?;
    let entries =
        content_entries::get_content_entries(&content_set.id, &mut *tx).await?;
    let rows: Vec<pack_members::PackMemberRow> = sqlx::query_as("SELECT * FROM instance_pack_members WHERE content_set_id = ? ORDER BY created_at, id")
        .bind(&content_set.id).fetch_all(&mut *tx).await?;
    let members = rows
        .into_iter()
        .map(TryInto::try_into)
        .collect::<crate::Result<Vec<_>>>()?;
    let rows: Vec<pack_members::PendingManualDownloadRow> = sqlx::query_as("SELECT * FROM instance_pending_manual_downloads WHERE instance_id = ? AND state IN ('waiting', 'matched', 'error') ORDER BY created_at, id")
        .bind(instance_id).fetch_all(&mut *tx).await?;
    let pending = rows
        .into_iter()
        .map(TryInto::try_into)
        .collect::<crate::Result<Vec<_>>>()?;
    let mut dependencies =
        HashMap::<String, crate::state::instances::ContentDependencyInfo>::new(
        );
    for entry in &entries {
        if entry.auto_dependency {
            dependencies.insert(
                entry.id.clone(),
                crate::state::instances::ContentDependencyInfo {
                    auto_dependency: true,
                    orphaned: true,
                    ..Default::default()
                },
            );
        }
    }
    let edges = sqlx::query("SELECT parent_entry_id, child_entry_id, parent_provider, child_provider, parent_project_id, child_project_id, parent_release_id, child_release_id FROM instance_content_dependencies WHERE content_set_id = ? ORDER BY created_at, id")
        .bind(&content_set.id).fetch_all(&mut *tx).await?;
    for row in edges {
        let parent: String = row.try_get("parent_entry_id")?;
        let child: String = row.try_get("child_entry_id")?;
        let providers =
            ContentProvider::from_str(row.try_get("parent_provider")?)
                .and_then(|parent| {
                    Ok((
                        parent,
                        ContentProvider::from_str(
                            row.try_get("child_provider")?,
                        )?,
                    ))
                });
        let Ok((parent_provider, child_provider)) = providers else {
            tracing::warn!("Skipping invalid dependency provider");
            continue;
        };
        dependencies.entry(parent).or_default().requires.push(
            crate::state::instances::ContentDependencyRef {
                provider: child_provider,
                project_id: row.try_get("child_project_id")?,
                release_id: row.try_get("child_release_id")?,
            },
        );
        let info = dependencies.entry(child).or_default();
        info.orphaned = false;
        info.required_by
            .push(crate::state::instances::ContentDependencyRef {
                provider: parent_provider,
                project_id: row.try_get("parent_project_id")?,
                release_id: row.try_get("parent_release_id")?,
            });
    }
    let rows = sqlx::query("SELECT ref.content_entry_id, ref.provider, ref.provider_project_id, ref.provider_release_id, ref.provider_file_id, ref.is_origin FROM instance_content_provider_refs ref JOIN instance_content_entries entry ON entry.id = ref.content_entry_id WHERE entry.content_set_id = ? ORDER BY ref.content_entry_id, ref.is_origin DESC, ref.provider, ref.provider_project_id")
        .bind(&content_set.id).fetch_all(&mut *tx).await?;
    let mut references = HashMap::<String, Vec<ContentProviderRef>>::new();
    let mut unreadable_modrinth_refs = HashSet::new();
    let mut origins = HashMap::new();
    let mut entry_projects = Vec::<EntryProject>::new();
    for row in rows {
        let entry: String = row.try_get("content_entry_id")?;
        let provider: String = row.try_get("provider")?;
        let project_id: String = row.try_get("provider_project_id")?;
        let origin: bool = row.try_get("is_origin")?;
        let is_modrinth = provider == "modrinth";
        let reference = ContentProviderRef::from_database(
            &provider,
            &project_id,
            row.try_get::<Option<String>, _>("provider_release_id")?
                .as_deref(),
            row.try_get::<Option<String>, _>("provider_file_id")?
                .as_deref(),
        );
        entry_projects.push((entry.clone(), provider, project_id, origin));
        match reference {
            Ok(reference) => {
                if origin {
                    origins.insert(entry.clone(), reference.provider());
                }
                references.entry(entry).or_default().push(reference);
            }
            Err(error) => {
                tracing::warn!(%entry, %error, "Skipping invalid content provider reference");
                if is_modrinth {
                    unreadable_modrinth_refs.insert(entry);
                }
            }
        }
    }
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT exact.entry_id, exact.artifact FROM resource_installed_artifacts exact JOIN instance_content_entries entry ON entry.id = exact.entry_id WHERE entry.content_set_id = ?")
        .bind(&content_set.id).fetch_all(&mut *tx).await?;
    let artifacts: HashMap<String, crate::resources::installed::InstalledArtifactRecord> = rows.into_iter().filter_map(|(entry, payload)| {
        match serde_json::from_str(&payload) {
            Ok(record) => Some((entry, record)),
            Err(error) => { tracing::warn!(%entry, %error, "Skipping invalid installed artifact"); None }
        }
    }).collect();
    let pack_project: Option<(String, Option<String>)> = sqlx::query_as("SELECT source, project_id FROM resource_instance_pack_projects WHERE instance_id = ?")
        .bind(instance_id).fetch_optional(&mut *tx).await?;
    let pack_project = pack_project
        .and_then(|(source, id)| project_key(&source, id.as_deref()?));
    let preferred = if super::configuration_documents::runtime(handle.pool()) {
        None
    } else {
        let preferred: String = sqlx::query_scalar(
            "SELECT preferred_source FROM resource_preferences WHERE id = 1",
        )
        .fetch_one(&mut *tx)
        .await?;
        Some(preferred)
    };
    let evidence_guards =
        super::content_evidence::guards(&mut tx, instance_id).await?;
    let evidence_entries =
        super::content_evidence::entry_files(&mut tx, instance_id).await?;
    tx_diagnostics.observe("commit_wait", tx.commit()).await?;
    tx_diagnostics.complete("committed");
    let member_projects = members
        .iter()
        .filter_map(|member: &PackMember| {
            Some((
                &member.id,
                project_key(
                    member.provider?.as_str(),
                    member.provider_project_id.as_deref()?,
                )?,
            ))
        })
        .collect::<Vec<_>>();
    let projects = entry_projects
        .iter()
        .filter_map(|(_, source, id, _)| project_key(source, id))
        .chain(member_projects.iter().map(|(_, project)| project.clone()))
        .chain(pack_project.iter().cloned())
        .chain(artifacts.values().filter_map(|record| {
            let project = &record.artifact.reference.release.project;
            project_key(project.source.as_str(), project.project_id.as_str())
        }))
        .collect::<Vec<_>>();
    let identities = ResourceStore::new(handle.pool().clone())
        .enrich_many(&projects)
        .await;
    let mut entry_resources = entry_identities(&entry_projects, &identities);
    for (entry, record) in &artifacts {
        let project = &record.artifact.reference.release.project;
        if let Some(identity) = identities.get(project) {
            entry_resources
                .entry(entry.clone())
                .or_insert_with(|| identity.clone());
        }
    }
    let pack_resources = member_projects
        .into_iter()
        .filter_map(|(member, project)| {
            Some((member.clone(), identities.get(&project)?.clone()))
        })
        .collect();
    let pack_resource =
        pack_project.and_then(|project| identities.get(&project).cloned());
    // The routing preference is presentation state, outside the relationship
    // snapshot. Reading its documents must not extend the core write reservation.
    let preferred = match preferred {
        Some(preferred) => preferred,
        None => {
            super::configuration_documents::preferred_source(handle).await?
        }
    };
    let preferred_source =
        SourceId::new(preferred).unwrap_or_else(|_| SourceId::modrinth());
    let fingerprints = super::content_evidence::read_scoped(
        handle,
        "fingerprint",
        instance_id,
        &evidence_guards,
        None,
    )
    .await;
    let presentations = super::content_evidence::read_scoped(
        handle,
        "presentation",
        instance_id,
        &evidence_guards,
        None,
    )
    .await;
    let checks = super::content_evidence::read_scoped::<
        super::content_refresh_checks::RefreshCheckRecord,
    >(
        handle,
        "check",
        instance_id,
        &evidence_guards,
        Some(&evidence_entries),
    )
    .await
    .into_iter()
    .map(|(entry_id, record)| {
        (
            super::content_refresh_checks::RefreshCheckKey {
                instance_id: instance_id.into(),
                entry_id,
            },
            record,
        )
    })
    .collect();
    let mut files = files;
    super::content_evidence::hydrate_with_guards(
        handle,
        instance_id,
        &mut files,
        &evidence_guards,
    )
    .await;
    Ok(SnapshotRecords {
        pack_presentation: None,
        fingerprints,
        presentations,
        instance,
        content_set,
        link,
        files,
        entries,
        members,
        pending,
        dependencies,
        references,
        unreadable_modrinth_refs,
        origins,
        artifacts,
        entry_resources,
        pack_resources,
        pack_resource,
        preferred_source,
        checks,
    })
}

/// The same snapshot with the saved pack metadata, which lives in the derived
/// database: those rows left this one, so they are read beside the transaction
/// that reads the rest instead of inside it.
pub(crate) async fn get_with_saved_pack(
    handle: &Handle,
    derived: &crate::resources::cache::ResourceCache,
    instance_id: &str,
) -> crate::Result<SnapshotRecords> {
    let mut records = get(handle, instance_id).await?;
    records.pack_presentation =
        super::content_refresh_pack::ContentRefreshPacks::saved(
            derived,
            &super::content_refresh_pack::PackKey {
                instance_id: instance_id.to_string(),
                content_set_id: records.content_set.id.clone(),
            },
        )
        .await?;
    Ok(records)
}

pub(crate) async fn get_instance(
    conn: &mut sqlx::SqliteConnection,
    instance_id: &str,
) -> crate::Result<Instance> {
    let row: instance_rows::InstanceRow =
        sqlx::query_as("SELECT * FROM instances WHERE id = ?")
            .bind(instance_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| {
                crate::ErrorKind::InputError("Unknown instance".into())
            })?;
    let mut instance: Instance = row.try_into()?;
    let direct =
        instance_rows::get_direct_link_fields(instance_id, &mut *conn).await?;
    instance.linked_launcher = direct.launcher;
    instance.linked_launcher_root = direct.launcher_root;
    instance.linked_dot_minecraft = direct.dot_minecraft;
    instance.linked_version_id = direct.version_id;
    instance.linked_version_json_path = direct.version_json_path;
    instance.linked_game_dir_mode = direct.game_dir_mode;
    Ok(instance)
}

/// A point a test can pause the snapshot at, between the read of its revision
/// and the read of everything else.
///
/// A test build only: the snapshot has no way to stop partway otherwise.
#[cfg(test)]
pub(crate) mod pause {
    use std::cell::RefCell;
    use std::future::Future;
    use std::pin::Pin;

    /// What a test wants to happen in the gap.
    ///
    /// `Send` so a caller that reads a snapshot from a spawned task still has a
    /// `Send` future while the pause is in place.
    pub(crate) type Between = Pin<Box<dyn Future<Output = ()> + Send>>;

    thread_local! {
        /// The pause this thread put in place, if any.
        static PAUSED: RefCell<Option<Between>> = const { RefCell::new(None) };
    }

    /// Waits for whatever a test put in place, once.
    pub(crate) async fn between_reads() {
        let paused = PAUSED.with_borrow_mut(Option::take);
        if let Some(paused) = paused {
            paused.await;
        }
    }

    /// Puts a pause in place for as long as the guard lives.
    pub(crate) fn pause(between: Between) -> Pause {
        PAUSED.with_borrow_mut(|slot| *slot = Some(between));
        Pause
    }

    /// Takes the pause back, so a test that ends early leaves none behind for
    /// the next test on this thread.
    pub(crate) struct Pause;

    impl Drop for Pause {
        fn drop(&mut self) {
            PAUSED.with_borrow_mut(|slot| *slot = None);
        }
    }
}
