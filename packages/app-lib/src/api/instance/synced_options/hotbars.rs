// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::HOTBAR_FILE;
use super::files::{
    CheckpointStatus, LinkMode, MAX_PROJECTION_BYTES, begin_checkpoint,
    checkpoint, finish_checkpoint, instance_game_dir, instance_is_running,
    nbt_from_bytes, nbt_to_bytes, publish_detached_copy,
    read_detached_projection, read_nbt_file, safe_instance_id, sha1_bytes,
    sibling_wrote_file, sync_files_are_protected,
};
use super::orchestration::{
    backup_bytes, create_synced_directories, option_effective,
    seed_from_instance, synced_options_path,
};
use crate::state::store::instance_sync_checkpoints::{
    CheckpointScope, InstanceSyncCheckpoints,
};
use crate::state::store::synced_hotbar_state::{
    HotbarStateRecord, Singleton as HotbarSingleton, SyncedHotbarState,
};
use crate::state::sync_state::collection::Collection as _;
use crate::state::{InstanceMetadata, SyncedOption};
use crate::util::io;
use crate::{ErrorKind, State};
use quartz_nbt::{NbtCompound, NbtList, NbtTag};
use std::path::{Path, PathBuf};

const COMPONENTS_DATA_VERSION_FLOOR: i32 = 3837;
pub(super) const HOTBAR_SCHEMA_VERSION: i64 = 2;

pub(super) struct HotbarState {
    pub schema_version: i64,
    pub revision: i64,
    pub nbt: NbtCompound,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum HotbarFamily {
    Legacy,
    Components,
}

impl HotbarFamily {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Legacy => "legacy",
            Self::Components => "components",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Legacy => Self::Components,
            Self::Components => Self::Legacy,
        }
    }
}

pub(super) async fn hotbar_family(
    metadata: &InstanceMetadata,
    state: &State,
) -> crate::Result<HotbarFamily> {
    let (manifest, version_index) =
        crate::launcher::resolve_minecraft_manifest(
            &metadata.applied_content_set.game_version,
            state,
        )
        .await?;
    let cutoff = manifest
        .versions
        .iter()
        .find(|item| item.id == "1.20.5")
        .ok_or_else(|| {
            ErrorKind::LauncherError(
                "Minecraft 1.20.5 is missing from the version manifest"
                    .to_string(),
            )
        })?;
    Ok(
        if manifest.versions[version_index].release_time >= cutoff.release_time
        {
            HotbarFamily::Components
        } else {
            HotbarFamily::Legacy
        },
    )
}

pub(super) async fn backup_shared_hotbars(state: &State) -> crate::Result<()> {
    let sync_state = read_hotbar_state(state).await?;
    let legacy = hotbar_family_root(&sync_state.nbt, HotbarFamily::Legacy);
    let components =
        hotbar_family_root(&sync_state.nbt, HotbarFamily::Components);
    backup_bytes(
        "shared",
        "hotbar-legacy.nbt",
        &nbt_to_bytes(&legacy)?,
        state,
    )
    .await?;
    backup_bytes(
        "shared",
        "hotbar-components.nbt",
        &nbt_to_bytes(&components)?,
        state,
    )
    .await?;
    backup_bytes(
        "shared",
        "hotbars-state.nbt",
        &nbt_to_bytes(&sync_state.nbt)?,
        state,
    )
    .await
}

pub(super) async fn ensure_hotbar(
    metadata: &InstanceMetadata,
    state: &State,
) -> crate::Result<()> {
    create_synced_directories(state).await?;
    if !hotbar_state_exists(state).await? {
        seed_from_instance(metadata, SyncedOption::CreativeHotbars, state)
            .await?;
    }
    write_hotbar_projection(metadata, state, None).await
}

pub(super) async fn reconcile_hotbar(
    metadata: &InstanceMetadata,
    state: &State,
) -> crate::Result<()> {
    if sync_files_are_protected(metadata)
        || instance_is_running(metadata, state).await?
    {
        return Ok(());
    }
    if !option_effective(metadata, SyncedOption::CreativeHotbars, state).await?
    {
        return Ok(());
    }
    let game_dir = instance_game_dir(metadata, state)?;
    if !game_dir.join(HOTBAR_FILE).exists() {
        return ensure_hotbar(metadata, state).await;
    }
    let family = hotbar_family(metadata, state).await?;
    reconcile_hotbar_projection(metadata, state, family, &game_dir).await
}

async fn reconcile_hotbar_projection(
    metadata: &InstanceMetadata,
    state: &State,
    family: HotbarFamily,
    game_dir: &Path,
) -> crate::Result<()> {
    let current_checkpoint = checkpoint(
        &metadata.instance.id,
        SyncedOption::CreativeHotbars,
        family.as_str(),
        state,
    )
    .await?;
    if current_checkpoint
        .as_ref()
        .is_some_and(|value| value.status == CheckpointStatus::Pending)
    {
        return write_hotbar_projection(metadata, state, Some(family)).await;
    }
    let Some(bytes) = read_detached_projection(
        &game_dir.join(HOTBAR_FILE),
        MAX_PROJECTION_BYTES,
    )
    .await?
    else {
        return write_hotbar_projection(metadata, state, Some(family)).await;
    };
    let actual = sha1_bytes(&bytes);
    let mut sync_state = read_hotbar_state(state).await?;
    if current_checkpoint
        .as_ref()
        .map(|value| value.expected_sha1.as_str())
        == Some(actual.as_str())
    {
        if current_checkpoint.as_ref().is_some_and(|value| {
            value.matches_projection(&actual, sync_state.revision)
        }) {
            return Ok(());
        }
        return write_hotbar_projection(metadata, state, Some(family)).await;
    }
    if sibling_wrote_file(
        &metadata.instance.id,
        game_dir,
        SyncedOption::CreativeHotbars,
        &actual,
        Some(sync_state.revision),
        state,
    )
    .await?
    {
        return Ok(());
    }

    let (changed_family, checkpoint) = if current_checkpoint.is_none() {
        let previous_family = family.other();
        let previous_checkpoint = checkpoint(
            &metadata.instance.id,
            SyncedOption::CreativeHotbars,
            previous_family.as_str(),
            state,
        )
        .await?;
        if let Some(previous_checkpoint) = previous_checkpoint {
            if previous_checkpoint.status == CheckpointStatus::Pending
                || previous_checkpoint.expected_sha1 == actual
            {
                return write_hotbar_projection(metadata, state, Some(family))
                    .await;
            }
            (previous_family, Some(previous_checkpoint))
        } else {
            (family, None)
        }
    } else {
        (family, current_checkpoint)
    };

    let changed = nbt_from_bytes(bytes)?;
    if changed == hotbar_family_root(&sync_state.nbt, family) {
        return Ok(());
    }
    let merge_base = checkpoint
        .and_then(|value| value.merge_base)
        .map(nbt_from_bytes)
        .transpose()?
        .unwrap_or_else(|| hotbar_family_root(&sync_state.nbt, changed_family));
    if merge_hotbar_family(
        &mut sync_state.nbt,
        changed_family,
        &merge_base,
        &changed,
    ) {
        increment_hotbar_revision(&mut sync_state);
        write_hotbar_state(state, &sync_state).await?;
        return regenerate_hotbars(state).await;
    }
    write_hotbar_projection(metadata, state, Some(family)).await
}

pub(super) async fn instance_hotbars_differ_from_synced(
    metadata: &InstanceMetadata,
    state: &State,
) -> crate::Result<bool> {
    let local_path = instance_game_dir(metadata, state)?.join(HOTBAR_FILE);
    if !local_path.exists() {
        return Ok(false);
    }
    let local = read_nbt_file(&local_path).await?;
    let family = hotbar_family(metadata, state).await?;
    let synced =
        hotbar_family_root(&read_hotbar_state(state).await?.nbt, family);
    Ok((0..81)
        .any(|slot| hotbar_slot(&local, slot) != hotbar_slot(&synced, slot)))
}

pub(super) fn merge_hotbar_family(
    state: &mut NbtCompound,
    family: HotbarFamily,
    merge_base: &NbtCompound,
    changed: &NbtCompound,
) -> bool {
    let family_key = family_state_key(family);
    let mut current = state
        .get::<_, &NbtCompound>(family_key)
        .ok()
        .cloned()
        .unwrap_or_else(empty_hotbar_root);
    let other_family = match family {
        HotbarFamily::Legacy => HotbarFamily::Components,
        HotbarFamily::Components => HotbarFamily::Legacy,
    };
    let other_key = family_state_key(other_family);
    let other = state.get::<_, &NbtCompound>(other_key).ok().cloned();
    let seed_components_with_legacy =
        other.is_none() && family == HotbarFamily::Legacy;
    let mut other_root = if seed_components_with_legacy {
        (*changed).clone()
    } else {
        other.unwrap_or_else(empty_hotbar_root)
    };
    let mut revisions = state
        .get::<_, &NbtCompound>("Revisions")
        .ok()
        .cloned()
        .unwrap_or_default();
    let family_versions_key = family_data_versions_key(family);
    let other_versions_key = family_data_versions_key(other_family);
    let mut family_versions = state
        .get::<_, &NbtCompound>(family_versions_key)
        .ok()
        .cloned()
        .unwrap_or_default();
    let mut other_versions = state
        .get::<_, &NbtCompound>(other_versions_key)
        .ok()
        .cloned()
        .unwrap_or_default();
    let writer_data_version = hotbar_data_version(changed).max(match family {
        HotbarFamily::Legacy => 1,
        HotbarFamily::Components => COMPONENTS_DATA_VERSION_FLOOR,
    });
    let current_data_version = hotbar_data_version(&current);
    let other_data_version = hotbar_data_version(&other_root);
    let mut changed_any = false;

    for slot in 0..81 {
        let old_slot = hotbar_slot(merge_base, slot);
        let new_slot = hotbar_slot(changed, slot);
        if old_slot == new_slot {
            continue;
        }
        let current_origin = family_versions
            .get::<_, i32>(&slot.to_string())
            .unwrap_or(current_data_version);
        if writer_data_version > 0
            && current_origin > 0
            && writer_data_version < current_origin
        {
            continue;
        }
        set_hotbar_slot_optional(&mut current, slot, new_slot.clone());
        family_versions.insert(slot.to_string(), writer_data_version);
        let revision = revisions
            .get::<_, i64>(&slot.to_string())
            .unwrap_or(0)
            .saturating_add(1);
        revisions.insert(slot.to_string(), revision);
        if seed_components_with_legacy {
            other_versions.insert(slot.to_string(), writer_data_version);
        } else if let Some(slot_value) = new_slot
            .and_then(|value| convert_hotbar_slot(value, family, other_family))
        {
            let other_origin = other_versions
                .get::<_, i32>(&slot.to_string())
                .unwrap_or(other_data_version);
            if writer_data_version <= 0
                || other_origin <= 0
                || writer_data_version >= other_origin
            {
                set_hotbar_slot(&mut other_root, slot, slot_value);
                other_versions.insert(slot.to_string(), writer_data_version);
            }
        }
        changed_any = true;
    }

    if writer_data_version > current_data_version {
        current.insert("DataVersion", writer_data_version);
        changed_any = true;
    }
    if seed_components_with_legacy
        && writer_data_version > hotbar_data_version(&other_root)
    {
        other_root.insert("DataVersion", writer_data_version);
    }

    // Unknown native fields are still authored data. Preserve observed changes
    // without mapping them through the slot DTO or across incompatible families.
    for (key, value) in changed.inner() {
        if key == "DataVersion"
            || key.parse::<usize>().is_ok_and(|index| index < 9)
        {
            continue;
        }
        if merge_base.inner().get(key) != Some(value) {
            current.insert(key.clone(), value.clone());
            changed_any = true;
        }
    }
    state.insert(family_key, current);
    state.insert(other_key, other_root);
    state.insert("Revisions", revisions);
    state.insert(family_versions_key, family_versions);
    state.insert(other_versions_key, other_versions);
    changed_any
}

fn convert_hotbar_slot(
    value: NbtTag,
    from: HotbarFamily,
    to: HotbarFamily,
) -> Option<NbtTag> {
    if from == to {
        return Some(value);
    }
    let NbtTag::Compound(item) = value else {
        return None;
    };
    if item.is_empty() {
        return Some(NbtCompound::new().into());
    }
    let id = item.get::<_, &str>("id").ok()?.to_string();

    match (from, to) {
        (HotbarFamily::Legacy, HotbarFamily::Components) => {
            if item.contains_key("tag") {
                return None;
            }
            let count = item
                .get::<_, i8>("Count")
                .map(i32::from)
                .or_else(|_| item.get::<_, i32>("Count"))
                .unwrap_or(1);
            let mut converted = NbtCompound::new();
            converted.insert("id", id);
            converted.insert("count", count);
            Some(converted.into())
        }
        (HotbarFamily::Components, HotbarFamily::Legacy) => {
            if item
                .get::<_, &NbtCompound>("components")
                .is_ok_and(|components| !components.is_empty())
            {
                return None;
            }
            let count = item.get::<_, i32>("count").unwrap_or(1);
            let count = i8::try_from(count).ok()?;
            let mut converted = NbtCompound::new();
            converted.insert("id", id);
            converted.insert("Count", count);
            Some(converted.into())
        }
        _ => Some(item.into()),
    }
}

fn hotbar_slot(root: &NbtCompound, slot: usize) -> Option<NbtTag> {
    let toolbar = (slot / 9).to_string();
    let position = slot % 9;
    root.get::<_, &NbtList>(&toolbar)
        .ok()
        .and_then(|list| list.as_ref().get(position).cloned())
}

fn set_hotbar_slot(root: &mut NbtCompound, slot: usize, value: NbtTag) {
    let toolbar = (slot / 9).to_string();
    let position = slot % 9;
    let mut list = root
        .get::<_, &NbtList>(&toolbar)
        .ok()
        .cloned()
        .unwrap_or_default();
    while list.len() < 9 {
        list.push(NbtCompound::new());
    }
    list[position] = value;
    root.insert(toolbar, list);
}

fn set_hotbar_slot_optional(
    root: &mut NbtCompound,
    slot: usize,
    value: Option<NbtTag>,
) {
    set_hotbar_slot(
        root,
        slot,
        value.unwrap_or_else(|| NbtCompound::new().into()),
    );
}

fn hotbar_data_version(root: &NbtCompound) -> i32 {
    root.get::<_, i32>("DataVersion").unwrap_or(0)
}

fn family_data_versions_key(family: HotbarFamily) -> &'static str {
    match family {
        HotbarFamily::Legacy => "LegacyDataVersions",
        HotbarFamily::Components => "ComponentsDataVersions",
    }
}

pub(super) async fn regenerate_hotbars(state: &State) -> crate::Result<()> {
    let instances = crate::state::list_instances(&state.pool).await?;
    for metadata in instances {
        if option_effective(&metadata, SyncedOption::CreativeHotbars, state)
            .await?
        {
            write_hotbar_projection(&metadata, state, None).await?;
        }
    }
    Ok(())
}

async fn write_hotbar_projection(
    metadata: &InstanceMetadata,
    state: &State,
    family: Option<HotbarFamily>,
) -> crate::Result<()> {
    if sync_files_are_protected(metadata)
        || instance_is_running(metadata, state).await?
    {
        return Ok(());
    }
    let sync_state = read_hotbar_state(state).await?;
    let family = match family {
        Some(family) => family,
        None => hotbar_family(metadata, state).await?,
    };
    let root = hotbar_family_root(&sync_state.nbt, family);
    let bytes = nbt_to_bytes(&root)?;
    let expected = sha1_bytes(&bytes);
    let generated = generated_hotbar_path(state, family, &metadata.instance.id);
    let proof = begin_checkpoint(
        &metadata.instance.id,
        SyncedOption::CreativeHotbars,
        family.as_str(),
        &expected,
        Some(&bytes),
        sync_state.revision,
        state,
    )
    .await?;
    if let Some(parent) = generated.parent() {
        io::create_dir_all(parent).await?;
    }
    publish_detached_copy(&generated, bytes.clone()).await?;
    let local = instance_game_dir(metadata, state)?.join(HOTBAR_FILE);
    if sync_files_are_protected(metadata)
        || instance_is_running(metadata, state).await?
    {
        return Ok(());
    }
    publish_detached_copy(&local, bytes).await?;
    if sync_files_are_protected(metadata)
        || instance_is_running(metadata, state).await?
    {
        return Ok(());
    }
    finish_checkpoint(
        &metadata.instance.id,
        SyncedOption::CreativeHotbars,
        family.as_str(),
        LinkMode::Copy,
        &proof,
        state,
    )
    .await?;
    remove_other_hotbar_checkpoint(&metadata.instance.id, family, state).await
}

async fn remove_other_hotbar_checkpoint(
    instance_id: &str,
    family: HotbarFamily,
    state: &State,
) -> crate::Result<()> {
    let variant = family.as_str();
    let scope = CheckpointScope {
        instance_id: instance_id.to_string(),
        feature: "creative_hotbars".to_string(),
    };
    let kept = InstanceSyncCheckpoints::get_scoped(&state.data, &scope)
        .await?
        .into_iter()
        .filter(|(key, _)| key.variant == variant)
        .collect::<Vec<_>>();
    InstanceSyncCheckpoints::set_scoped(&state.data, &scope, &kept).await?;
    Ok(())
}

pub(super) fn empty_hotbar_root() -> NbtCompound {
    let mut root = NbtCompound::new();
    for toolbar in 0..9 {
        let mut items = NbtList::new();
        for _ in 0..9 {
            items.push(NbtCompound::new());
        }
        root.insert(toolbar.to_string(), items);
    }
    root
}

pub(super) async fn read_hotbar_state(
    state: &State,
) -> crate::Result<HotbarState> {
    let row = SyncedHotbarState::get(&state.data, &HotbarSingleton).await?;
    if let Some(row) = row {
        return Ok(HotbarState {
            schema_version: row.schema_version,
            revision: row.revision,
            nbt: nbt_from_bytes(row.nbt)?,
        });
    }
    Ok(HotbarState {
        schema_version: HOTBAR_SCHEMA_VERSION,
        revision: 0,
        nbt: NbtCompound::new(),
    })
}

pub(super) async fn hotbar_state_exists(state: &State) -> crate::Result<bool> {
    Ok(SyncedHotbarState::get(&state.data, &HotbarSingleton)
        .await?
        .is_some())
}

pub(super) fn hotbar_family_root(
    state: &NbtCompound,
    family: HotbarFamily,
) -> NbtCompound {
    let legacy = state
        .get::<_, &NbtCompound>("Legacy")
        .ok()
        .cloned()
        .unwrap_or_else(empty_hotbar_root);
    match family {
        HotbarFamily::Legacy => legacy,
        HotbarFamily::Components => state
            .get::<_, &NbtCompound>("Components")
            .ok()
            .cloned()
            .unwrap_or(legacy),
    }
}

pub(super) fn increment_hotbar_revision(state: &mut HotbarState) {
    state.schema_version = HOTBAR_SCHEMA_VERSION;
    state.revision = state.revision.saturating_add(1);
}

pub(super) async fn write_hotbar_state(
    state: &State,
    hotbar_state: &HotbarState,
) -> crate::Result<()> {
    let bytes = nbt_to_bytes(&hotbar_state.nbt)?;
    SyncedHotbarState::set(
        &state.data,
        &HotbarSingleton,
        Some(&HotbarStateRecord {
            schema_version: hotbar_state.schema_version,
            revision: hotbar_state.revision,
            nbt: bytes,
        }),
    )
    .await?;
    Ok(())
}

fn family_state_key(family: HotbarFamily) -> &'static str {
    match family {
        HotbarFamily::Legacy => "Legacy",
        HotbarFamily::Components => "Components",
    }
}

pub(super) fn generated_hotbar_path(
    state: &State,
    family: HotbarFamily,
    instance_id: &str,
) -> PathBuf {
    synced_options_path(state)
        .join("hotbars/generated")
        .join(family.as_str())
        .join(safe_instance_id(instance_id))
        .join(HOTBAR_FILE)
}

#[cfg(test)]
mod native_preservation_tests {
    use super::*;

    #[tokio::test]
    async fn synced_hotbars_converge_when_instances_share_one_game_directory() {
        use crate::state::store::instance_sync_preferences::{
            InstancePreferenceKey, InstancePreferenceRecord,
            InstanceSyncPreferences,
        };
        use crate::state::sync_state::{manifest, root};

        let temp = tempfile::tempdir().unwrap();
        let dirs = crate::state::DirectoryInfo {
            settings_dir: temp.path().join("settings"),
            config_dir: temp.path().join("content"),
            app_identifier: "hotbar-sync-test".into(),
        };
        let shared_game_dir = dirs.instances_dir().join("a");
        tokio::fs::create_dir_all(&shared_game_dir).await.unwrap();
        let pool = crate::state::store::databases::open(&dirs.settings_dir)
            .await
            .unwrap();
        for id in ["a", "b"] {
            let content_set = format!("set-{id}");
            sqlx::query("INSERT INTO instances(id, path, install_stage, launcher_feature_version, name, created, modified, game_dir_override) VALUES (?, ?, 'installed', 'none', ?, 1, 1, ?)")
                .bind(id).bind(id).bind(id).bind(shared_game_dir.to_str().unwrap()).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO instance_content_sets(id, instance_id, name, source_kind, status, game_version, loader, created, modified) VALUES (?, ?, 'Default', 'local', 'available', '1.21', 'vanilla', 1, 1)")
                .bind(&content_set).bind(id).execute(&pool).await.unwrap();
            sqlx::query(
                "UPDATE instances SET applied_content_set_id = ? WHERE id = ?",
            )
            .bind(content_set)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        }
        let state = crate::state::test_state(dirs, pool).await.unwrap();
        let mut instances =
            crate::state::list_instances(&state.pool).await.unwrap();
        instances.sort_by(|a, b| a.instance.id.cmp(&b.instance.id));
        let [a, b] = instances.as_slice() else {
            panic!("expected the two shared instances")
        };
        let game_dir = instance_game_dir(a, &state).unwrap();
        assert_eq!(instance_game_dir(b, &state).unwrap(), game_dir);
        for metadata in [a, b] {
            InstanceSyncPreferences::set(
                &state.data,
                &InstancePreferenceKey {
                    instance_id: metadata.instance.id.clone(),
                    feature: SyncedOption::CreativeHotbars.as_str().into(),
                },
                Some(&InstancePreferenceRecord { enabled: true }),
            )
            .await
            .unwrap();
        }

        let mut legacy = empty_hotbar_root();
        legacy.insert("DataVersion", 3465_i32);
        let mut components = empty_hotbar_root();
        components.insert("DataVersion", COMPONENTS_DATA_VERSION_FLOOR);
        let mut nbt = NbtCompound::new();
        nbt.insert("Legacy", legacy.clone());
        nbt.insert("Components", components);
        write_hotbar_state(
            &state,
            &HotbarState {
                schema_version: HOTBAR_SCHEMA_VERSION,
                revision: 7,
                nbt,
            },
        )
        .await
        .unwrap();
        write_hotbar_projection(a, &state, Some(HotbarFamily::Legacy))
            .await
            .unwrap();
        write_hotbar_projection(b, &state, Some(HotbarFamily::Components))
            .await
            .unwrap();

        let root = root(&state.persistence).await.unwrap();
        let path = game_dir.join(HOTBAR_FILE);
        let a_bytes = tokio::fs::read(generated_hotbar_path(
            &state,
            HotbarFamily::Legacy,
            "a",
        ))
        .await
        .unwrap();
        let b_bytes = tokio::fs::read(&path).await.unwrap();
        assert_ne!(a_bytes, b_bytes);
        let published = manifest::load(&root).await.unwrap().0.transaction;
        let modified = tokio::fs::metadata(&path)
            .await
            .unwrap()
            .modified()
            .unwrap();
        for _ in 0..4 {
            reconcile_hotbar_projection(
                a,
                &state,
                HotbarFamily::Legacy,
                &game_dir,
            )
            .await
            .unwrap();
            reconcile_hotbar_projection(
                b,
                &state,
                HotbarFamily::Components,
                &game_dir,
            )
            .await
            .unwrap();
        }
        assert_eq!(
            manifest::load(&root).await.unwrap().0.transaction,
            published
        );
        assert_eq!(tokio::fs::read(&path).await.unwrap(), b_bytes);
        assert_eq!(
            tokio::fs::metadata(&path)
                .await
                .unwrap()
                .modified()
                .unwrap(),
            modified
        );

        // Reordering NBT keys is also a no-op on a stable projection,
        // even when its hash matches neither instance checkpoint.
        let reordered = (0..64)
            .map(|_| {
                nbt_to_bytes(&nbt_from_bytes(a_bytes.clone()).unwrap()).unwrap()
            })
            .find(|bytes| bytes != &a_bytes)
            .expect("find a different encoding of the same NBT compound");
        assert_eq!(nbt_from_bytes(reordered.clone()).unwrap(), legacy);
        tokio::fs::write(&path, &reordered).await.unwrap();
        reconcile_hotbar_projection(a, &state, HotbarFamily::Legacy, &game_dir)
            .await
            .unwrap();
        assert_eq!(tokio::fs::read(&path).await.unwrap(), reordered);
        assert_eq!(
            manifest::load(&root).await.unwrap().0.transaction,
            published
        );
    }

    #[test]
    fn family_merge_preserves_unknown_authored_tags_and_opposite_family() {
        let base = empty_hotbar_root();
        let mut changed = base.clone();
        changed.insert("FutureTag", "authored");
        let mut other = empty_hotbar_root();
        other.insert("OtherFuture", 7_i32);
        let mut state = NbtCompound::new();
        state.insert("Legacy", base.clone());
        state.insert("Components", other);
        assert!(merge_hotbar_family(
            &mut state,
            HotbarFamily::Legacy,
            &base,
            &changed
        ));
        let legacy = state.get::<_, &NbtCompound>("Legacy").unwrap();
        assert_eq!(legacy.get::<_, &str>("FutureTag").unwrap(), "authored");
        let components = state.get::<_, &NbtCompound>("Components").unwrap();
        assert_eq!(components.get::<_, i32>("OtherFuture").unwrap(), 7);
    }
}
