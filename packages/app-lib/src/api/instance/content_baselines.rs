//! Content baselines: recorded content lists compared against an instance's
//! current content to produce a change list.
use crate::state::user_state::content_baselines;
use crate::state::{
    ContentOwnershipKind, InstanceContentSnapshotItem, LOCAL_ID_PREFIX,
    ProjectType, State,
};
pub use content_baselines::{
    BaselineSlot, ContentBaseline, ContentBaselineItem, ContentBaselines,
};
use serde::Serialize;

/// The recorded baselines of an instance and its current content, in the same
/// shape so the two can be compared.
#[derive(Serialize, Clone, Debug)]
pub struct ContentChangelogSources {
    pub baselines: ContentBaselines,
    pub current: Vec<ContentBaselineItem>,
}

async fn current_items(
    instance_id: &str,
    state: &State,
) -> crate::Result<Vec<ContentBaselineItem>> {
    let snapshot =
        crate::state::instances::commands::get_local_content_snapshot(
            instance_id,
            state,
        )
        .await?;
    Ok(baseline_items(&snapshot.items))
}

#[tracing::instrument(skip_all, level = "info")]
pub async fn get_changelog_sources(
    instance_id: &str,
) -> crate::Result<ContentChangelogSources> {
    let state = State::get().await?;
    Ok(ContentChangelogSources {
        baselines: content_baselines::get(
            &state.data.persistence(),
            instance_id,
        )
        .await?,
        current: current_items(instance_id, &state).await?,
    })
}

#[tracing::instrument(skip_all, level = "info")]
pub async fn mark_baseline(instance_id: &str) -> crate::Result<()> {
    let state = State::get().await?;
    record(instance_id, BaselineSlot::Marked, &state).await
}

async fn record(
    instance_id: &str,
    slot: BaselineSlot,
    state: &State,
) -> crate::Result<()> {
    let baseline = ContentBaseline {
        captured_at: chrono::Utc::now(),
        items: current_items(instance_id, state).await?,
    };
    content_baselines::set(
        &state.data.persistence(),
        instance_id,
        slot,
        Some(&baseline),
    )
    .await
}

/// Records the content an update is about to change. Consecutive updates
/// queued while an earlier job for the instance is unfinished keep the first
/// baseline, so they read as one change. Baselines are optional user state:
/// a failure is logged and never blocks the update.
pub(crate) async fn record_before_update(instance_id: &str) {
    let result = async {
        let state = State::get().await?;
        let busy = crate::install::store::list(false, &state)
            .await?
            .iter()
            .map(|job| job.snapshot())
            .any(|job| {
                job.instance_id.as_deref() == Some(instance_id)
                    && !job.status.is_finished()
            });
        if busy {
            return Ok(());
        }
        record(instance_id, BaselineSlot::PreUpdate, &state).await
    }
    .await;
    if let Err(error) = result {
        tracing::warn!(instance_id, %error, "Pre-update content baseline was not recorded");
    }
}

/// Converts content snapshot items into baseline entries, keeping the
/// installed content that the instance content page lists: world saves and
/// the data packs inside them are left out, as are missing files.
pub(crate) fn baseline_items(
    items: &[InstanceContentSnapshotItem],
) -> Vec<ContentBaselineItem> {
    items
        .iter()
        .filter(|item| item.project_type != ProjectType::WorldSave)
        .filter_map(|item| {
            let content = item.content.as_ref()?;
            if content.file_path.starts_with("saves/") {
                return None;
            }
            let project = content.project.as_ref();
            let mod_id = project
                .filter(|project| project.id.starts_with(LOCAL_ID_PREFIX))
                .and_then(|project| project.slug.clone());
            Some(ContentBaselineItem {
                provider: item
                    .provider
                    .map(|provider| provider.as_str().into()),
                project_id: item.provider_project_id.clone(),
                release_id: item.provider_release_id.clone(),
                mod_id,
                title: project.map_or_else(
                    || content.file_name.clone(),
                    |project| project.title.clone(),
                ),
                version: content
                    .version
                    .as_ref()
                    .map(|version| version.version_number.clone()),
                file_name: content.file_name.clone(),
                project_type: serde_json::to_value(item.project_type)
                    .ok()?
                    .as_str()?
                    .into(),
                enabled: content.enabled,
                pack_managed: item.ownership_kind
                    == ContentOwnershipKind::PackManaged,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::instances::{
        ContentItemCapabilities, PackMemberMaterializationState,
        PackMemberOverrideKind,
    };
    use crate::state::{
        ContentItem, ContentItemProject, ContentItemVersion,
        ContentOwnershipKind, ContentProvider, ProjectType,
    };

    fn content(
        path: &str,
        project_id: &str,
        slug: Option<&str>,
        title: &str,
        version: Option<&str>,
        enabled: bool,
    ) -> ContentItem {
        let file_name = path.rsplit('/').next().unwrap().to_string();
        ContentItem {
            file_name: file_name.clone(),
            file_path: path.into(),
            id: format!("sha1-{file_name}"),
            size: 1,
            enabled,
            project_type: ProjectType::Mod,
            project: Some(ContentItemProject {
                id: project_id.into(),
                slug: slug.map(Into::into),
                title: title.into(),
                icon_url: None,
                license: None,
            }),
            version: version.map(|version| ContentItemVersion {
                id: format!("version-{version}"),
                version_number: version.into(),
                file_name,
                date_published: None,
            }),
            owner: None,
            update: None,
            date_added: None,
            provider_refs: Vec::new(),
            origin_provider: None,
            rollback: None,
            environment: None,
            source_kind: None,
            external: false,
            loader: None,
        }
    }

    fn item(
        project_type: ProjectType,
        ownership_kind: ContentOwnershipKind,
        provider: Option<(ContentProvider, &str, &str)>,
        content: Option<ContentItem>,
    ) -> InstanceContentSnapshotItem {
        InstanceContentSnapshotItem {
            resource_update: None,
            artifact_ref: None,
            compatibility: None,
            resource_id: None,
            pack_resource_id: None,
            file_id: None,
            entry_id: None,
            member_id: None,
            ownership_kind,
            materialization_state: PackMemberMaterializationState::Present,
            override_kind: PackMemberOverrideKind::None,
            expected_relative_path: content.as_ref().map_or_else(
                || "mods/missing.jar".into(),
                |c| c.file_path.clone(),
            ),
            required: true,
            project_type,
            provider: provider.map(|(provider, _, _)| provider),
            provider_project_id: provider.map(|(_, project, _)| project.into()),
            provider_release_id: provider.map(|(_, _, release)| release.into()),
            content,
            capabilities: ContentItemCapabilities::default(),
            dependency: None,
        }
    }

    #[test]
    fn baseline_lists_installed_content_shown_on_the_content_page() {
        let items = [
            item(
                ProjectType::Mod,
                ContentOwnershipKind::UserAdded,
                Some((ContentProvider::Modrinth, "AANobbMI", "rAfhHfow")),
                Some(content(
                    "mods/sodium-0.6.0.jar",
                    "AANobbMI",
                    Some("sodium"),
                    "Sodium",
                    Some("0.6.0"),
                    true,
                )),
            ),
            item(
                ProjectType::Mod,
                ContentOwnershipKind::LocalDiscovered,
                None,
                Some(content(
                    "mods/mytweaks-1.1.jar",
                    "local:mytweaks",
                    Some("mytweaks"),
                    "My Tweaks",
                    Some("1.1"),
                    true,
                )),
            ),
            item(
                ProjectType::ResourcePack,
                ContentOwnershipKind::PackManaged,
                Some((ContentProvider::CurseForge, "1001", "2002")),
                Some(content(
                    "resourcepacks/faithful.zip.disabled",
                    "curseforge:1001",
                    Some("faithful"),
                    "Faithful",
                    None,
                    false,
                )),
            ),
            item(
                ProjectType::Mod,
                ContentOwnershipKind::PackManaged,
                Some((ContentProvider::Modrinth, "missing", "missing")),
                None,
            ),
            item(
                ProjectType::WorldSave,
                ContentOwnershipKind::LocalDiscovered,
                None,
                Some(content(
                    "saves/World",
                    "local:file:world",
                    None,
                    "World",
                    None,
                    true,
                )),
            ),
            item(
                ProjectType::DataPack,
                ContentOwnershipKind::LocalDiscovered,
                None,
                Some(content(
                    "saves/World/datapacks/tweaks.zip",
                    "local:file:tweaks",
                    None,
                    "Tweaks",
                    None,
                    true,
                )),
            ),
        ];

        assert_eq!(
            baseline_items(&items),
            vec![
                ContentBaselineItem {
                    provider: Some("modrinth".into()),
                    project_id: Some("AANobbMI".into()),
                    release_id: Some("rAfhHfow".into()),
                    mod_id: None,
                    title: "Sodium".into(),
                    version: Some("0.6.0".into()),
                    file_name: "sodium-0.6.0.jar".into(),
                    project_type: "mod".into(),
                    enabled: true,
                    pack_managed: false,
                },
                ContentBaselineItem {
                    provider: None,
                    project_id: None,
                    release_id: None,
                    mod_id: Some("mytweaks".into()),
                    title: "My Tweaks".into(),
                    version: Some("1.1".into()),
                    file_name: "mytweaks-1.1.jar".into(),
                    project_type: "mod".into(),
                    enabled: true,
                    pack_managed: false,
                },
                ContentBaselineItem {
                    provider: Some("curseforge".into()),
                    project_id: Some("1001".into()),
                    release_id: Some("2002".into()),
                    mod_id: None,
                    title: "Faithful".into(),
                    version: None,
                    file_name: "faithful.zip.disabled".into(),
                    project_type: "resourcepack".into(),
                    enabled: false,
                    pack_managed: true,
                },
            ]
        );
    }
}
