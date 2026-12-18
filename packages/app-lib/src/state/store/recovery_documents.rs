// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Immutable filesystem recovery payloads selected by compact core decisions.
use futures::TryStreamExt;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use sqlx::{
    Column, Connection, Executor, Row, SqliteConnection, TypeInfo, ValueRef,
};
use std::path::{Path, PathBuf};

pub(crate) async fn install(
    connection: &mut SqliteConnection,
) -> Result<(), sqlx::Error> {
    connection.execute("CREATE TABLE IF NOT EXISTS main.operation_publications(kind TEXT NOT NULL, id TEXT NOT NULL, instance_id TEXT, revision INTEGER NOT NULL, object_path TEXT NOT NULL, sha256 TEXT NOT NULL, deleted INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(kind,id))").await?;
    connection.execute("CREATE INDEX IF NOT EXISTS main.operation_publications_owner ON operation_publications(instance_id,kind)").await?;
    connection.execute("CREATE TABLE IF NOT EXISTS main.operation_imports(kind TEXT PRIMARY KEY NOT NULL)").await?;
    connection.execute("CREATE TABLE IF NOT EXISTS main.operation_opaque(kind TEXT PRIMARY KEY NOT NULL)").await?;
    connection.execute("CREATE TABLE IF NOT EXISTS main.operation_detached_owners(instance_id TEXT PRIMARY KEY NOT NULL)").await?;
    Ok(())
}
pub(crate) async fn active(
    connection: &mut SqliteConnection,
) -> crate::Result<bool> {
    Ok(sqlx::query_scalar::<_,bool>("SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE name='operation_publications')").fetch_one(connection).await?)
}
async fn root(connection: &mut SqliteConnection) -> crate::Result<PathBuf> {
    let file: String = sqlx::query_scalar(
        "SELECT file FROM pragma_database_list WHERE name='main'",
    )
    .fetch_one(connection)
    .await?;
    Path::new(&file)
        .parent()
        .and_then(Path::parent)
        .map(Path::to_owned)
        .ok_or_else(|| {
            crate::ErrorKind::InputError(
                "Recovery persistence needs the original data directory".into(),
            )
            .into()
        })
}
fn invalid(message: &str) -> crate::Error {
    crate::ErrorKind::InputError(message.into()).into()
}

const SETTINGS_PATH: &str = "settings:";
const PROFILES_PATH: &str = "profiles:";

fn portable_path(prefix: &str, root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let parts = relative
        .components()
        .map(|part| match part {
            std::path::Component::Normal(part) => part
                .to_str()
                .filter(|part| !part.contains(['/', '\\', ':'])),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let relative = parts.join("/");
    crate::util::io::safe_relative_join(root, &relative).ok()?;
    Some(format!("{prefix}{relative}"))
}

fn resolve_path(
    path: &str,
    settings: &Path,
    content: &Path,
) -> crate::Result<PathBuf> {
    if let Some(relative) = path.strip_prefix(SETTINGS_PATH) {
        return Ok(crate::util::io::safe_relative_join(settings, relative)?);
    }
    if let Some(relative) = path.strip_prefix(PROFILES_PATH) {
        return Ok(crate::util::io::safe_relative_join(
            &content.join(crate::state::INSTANCES_FOLDER_NAME),
            relative,
        )?);
    }
    if Path::new(path).is_absolute() {
        return Ok(PathBuf::from(path));
    }
    Err(invalid("Unrecognized operation publication path"))
}

async fn check_portable_path(path: &Path, stored: &str) -> crate::Result<()> {
    let Some(relative) = stored
        .strip_prefix(SETTINGS_PATH)
        .or_else(|| stored.strip_prefix(PROFILES_PATH))
    else {
        return Ok(());
    };
    let mut root = path;
    for _ in Path::new(relative).components() {
        root = root
            .parent()
            .ok_or_else(|| invalid("Operation root is missing"))?;
    }
    let canonical_root = tokio::fs::canonicalize(root)
        .await
        .map_err(|error| crate::util::io::IOError::with_path(error, root))?;
    let expected =
        crate::util::io::safe_relative_join(&canonical_root, relative)?;
    let parent = path
        .parent()
        .ok_or_else(|| invalid("Operation envelope parent unavailable"))?;
    let canonical_parent = tokio::fs::canonicalize(parent)
        .await
        .map_err(|error| crate::util::io::IOError::with_path(error, parent))?;
    if Some(canonical_parent.as_path()) != expected.parent() {
        return Err(invalid("Operation envelope escaped its storage root"));
    }
    Ok(())
}

async fn current_path(
    connection: &mut SqliteConnection,
    path: &str,
    content_root: Option<&Path>,
) -> crate::Result<PathBuf> {
    if Path::new(path).is_absolute() {
        return Ok(PathBuf::from(path));
    }
    let settings = root(connection).await?;
    let configured_root;
    let content = match content_root {
        Some(content_root) => content_root,
        None if path.starts_with(PROFILES_PATH) => {
            configured_root =
                super::sync_documents::configured_root(&settings).await?;
            &configured_root
        }
        None => &settings,
    };
    let resolved = resolve_path(path, &settings, content)?;
    check_portable_path(&resolved, path).await?;
    Ok(resolved)
}

async fn resolve_selection(
    connection: &mut SqliteConnection,
    records: &mut [SelectedRecord],
) -> crate::Result<()> {
    if records
        .iter()
        .all(|record| Path::new(&record.object_path).is_absolute())
    {
        return Ok(());
    }
    let settings = root(connection).await?;
    let content = if records
        .iter()
        .any(|record| record.object_path.starts_with(PROFILES_PATH))
    {
        super::sync_documents::configured_root(&settings).await?
    } else {
        settings.clone()
    };
    for record in records {
        record.resolved_path =
            resolve_path(&record.object_path, &settings, &content).ok();
    }
    Ok(())
}

/// A committed publication decision detached from its SQL connection. Payloads
/// have unique immutable paths, so a later replacement or tombstone cannot
/// change what this selection reads. Online publication retains old objects.
#[derive(PartialEq, Eq, sqlx::FromRow)]
pub(crate) struct SelectedRecord {
    pub(crate) key: String,
    kind: String,
    instance_id: Option<String>,
    revision: i64,
    object_path: String,
    #[sqlx(skip)]
    resolved_path: Option<PathBuf>,
    sha256: String,
    opaque: bool,
}

impl SelectedRecord {
    pub(crate) async fn is_current(
        &self,
        pool: &sqlx::SqlitePool,
    ) -> crate::Result<bool> {
        Ok(snapshot_records(pool, &self.kind, Some(&self.key), None)
            .await?
            .and_then(|records| records.into_iter().next())
            .as_ref()
            == Some(self))
    }

    pub(crate) async fn decode_for_listing<T: DeserializeOwned>(
        &self,
    ) -> Option<T> {
        use std::collections::HashMap;
        use std::sync::{LazyLock, Mutex};
        use std::time::{Duration, Instant};
        static FAILURES: LazyLock<Mutex<HashMap<(PathBuf, String), Instant>>> =
            LazyLock::new(Mutex::default);
        let key = (
            self.resolved_path
                .clone()
                .unwrap_or_else(|| PathBuf::from(&self.object_path)),
            self.sha256.clone(),
        );
        let retry_after = Duration::from_secs(30);
        if FAILURES
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .get(&key)
            .is_some_and(|failed| failed.elapsed() < retry_after)
        {
            return None;
        }
        match self.decode().await {
            Ok(value) => Some(value),
            Err(error) => {
                let mut failed =
                    FAILURES.lock().unwrap_or_else(|error| error.into_inner());
                failed.retain(|_, at| at.elapsed() < retry_after);
                if failed.len() < 4096 {
                    failed.insert(key, Instant::now());
                }
                tracing::debug!(kind=%self.kind,key=%self.key,%error,"Recovery record unavailable; original retained");
                None
            }
        }
    }

    pub(crate) async fn decode<T: DeserializeOwned>(&self) -> crate::Result<T> {
        if self.opaque {
            return Err(invalid(
                "Legacy operation extension preserved without replay",
            ));
        }
        #[cfg(test)]
        snapshot_pause::before_payload().await;
        let path = self
            .resolved_path
            .as_deref()
            .unwrap_or_else(|| Path::new(&self.object_path));
        if !path.is_absolute() {
            return Err(invalid("Unrecognized operation publication path"));
        }
        check_portable_path(path, &self.object_path).await?;
        let value = crate::state::recovery::record::read(
            path,
            &self.sha256,
            &self.kind,
            &self.key,
            self.instance_id.as_deref(),
            self.revision,
        )
        .await?;
        validate_value(&self.kind, &value)?;
        ensure_portable_history(&self.object_path, &self.kind, &value)?;
        Ok(serde_json::from_value(value)?)
    }
}

/// Captures committed decisions and resolves their storage roots. Callers
/// can release the connection before opening immutable payloads.
pub(crate) async fn select_records(
    connection: &mut SqliteConnection,
    kind: &str,
    key: Option<&str>,
    owner: Option<&str>,
) -> crate::Result<Vec<SelectedRecord>> {
    // Legacy envelopes name their source table inside the payload; they need
    // the existing legacy reader rather than a kind-level opacity decision.
    if kind == "$legacy" {
        return Err(invalid(
            "Legacy envelopes require source-aware interpretation",
        ));
    }
    let mut records = sqlx::query_as("SELECT id AS key, kind, instance_id, revision, object_path, sha256, EXISTS(SELECT 1 FROM main.operation_opaque opaque WHERE opaque.kind=publication.kind) AS opaque FROM main.operation_publications publication WHERE kind=? AND deleted=0 AND (? IS NULL OR id=?) AND (? IS NULL OR instance_id=?) ORDER BY id")
        .bind(kind).bind(key).bind(key).bind(owner).bind(owner)
        .fetch_all(&mut *connection).await?;
    resolve_selection(connection, &mut records).await?;
    Ok(records)
}

/// `None` selects the legacy SQL reader; an empty snapshot means the current
/// file authority selected no records. The connection is gone before return.
pub(crate) async fn snapshot_records(
    pool: &sqlx::SqlitePool,
    kind: &str,
    key: Option<&str>,
    owner: Option<&str>,
) -> crate::Result<Option<Vec<SelectedRecord>>> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(None);
    }
    Ok(Some(
        select_records(&mut connection, kind, key, owner).await?,
    ))
}

/// Freeze the plan and its journals in one main-database statement. Filtering
/// by journal owner also selects the matching plans, rather than all plans.
pub(crate) async fn snapshot_resource_pairs(
    pool: &sqlx::SqlitePool,
    key: Option<&str>,
    owner: Option<&str>,
) -> crate::Result<Option<Vec<SelectedRecord>>> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(None);
    }
    let mut records = sqlx::query_as("SELECT id AS key, kind, instance_id, revision, object_path, sha256, EXISTS(SELECT 1 FROM main.operation_opaque opaque WHERE opaque.kind=publication.kind) AS opaque FROM main.operation_publications publication WHERE deleted=0 AND kind IN ('resource_operation_plans','resource_execution_journals') AND (? IS NULL OR id=?) AND (? IS NULL OR (kind='resource_execution_journals' AND instance_id=?) OR (kind='resource_operation_plans' AND id IN (SELECT id FROM main.operation_publications WHERE kind='resource_execution_journals' AND instance_id=? AND deleted=0))) ORDER BY kind,id")
        .bind(key).bind(key).bind(owner).bind(owner).bind(owner)
        .fetch_all(&mut *connection).await?;
    resolve_selection(&mut connection, &mut records).await?;
    Ok(Some(records))
}

impl SelectedRecord {
    pub(crate) fn kind(&self) -> &str {
        &self.kind
    }
}

#[cfg(test)]
pub(crate) mod snapshot_pause {
    tokio::task_local! {
        pub(crate) static PAUSE: (std::sync::Arc<tokio::sync::Notify>, std::sync::Arc<tokio::sync::Notify>);
    }

    pub(crate) async fn before_payload() {
        if let Ok(wait) = PAUSE.try_with(|(reached, resume)| {
            reached.notify_one();
            std::sync::Arc::clone(resume)
        }) {
            wait.notified().await;
        }
    }
}
pub(crate) async fn read_raw(
    connection: &mut SqliteConnection,
    kind: &str,
    key: &str,
) -> crate::Result<Option<Value>> {
    read_raw_at(connection, kind, key, None).await
}

async fn read_raw_at(
    connection: &mut SqliteConnection,
    kind: &str,
    key: &str,
    content_root: Option<&Path>,
) -> crate::Result<Option<Value>> {
    let row:Option<(Option<String>,i64,String,String,bool)>=sqlx::query_as("SELECT instance_id,revision,object_path,sha256,deleted FROM main.operation_publications WHERE kind=? AND id=?").bind(kind).bind(key).fetch_optional(&mut *connection).await?;
    let Some((owner, revision, path, hash, deleted)) = row else {
        return Ok(None);
    };
    if deleted {
        return Ok(None);
    }
    let value = crate::state::recovery::record::read(
        &current_path(connection, &path, content_root).await?,
        &hash,
        kind,
        key,
        owner.as_deref(),
        revision,
    )
    .await?;
    ensure_portable_history(&path, kind, &value)?;
    Ok(Some(value))
}
pub(crate) async fn read<T: DeserializeOwned>(
    connection: &mut SqliteConnection,
    kind: &str,
    key: &str,
) -> crate::Result<Option<T>> {
    read_at(connection, kind, key, None).await
}

async fn read_at<T: DeserializeOwned>(
    connection: &mut SqliteConnection,
    kind: &str,
    key: &str,
    content_root: Option<&Path>,
) -> crate::Result<Option<T>> {
    let Some(value) = read_raw_at(connection, kind, key, content_root).await?
    else {
        return Ok(None);
    };
    let source_kind = if kind == "$legacy" {
        value.get("table").and_then(Value::as_str).unwrap_or(kind)
    } else {
        kind
    };
    let opaque: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM main.operation_opaque WHERE kind=?)",
    )
    .bind(source_kind)
    .fetch_one(&mut *connection)
    .await?;
    if opaque {
        return Err(invalid(
            "Legacy operation extension preserved without replay",
        ));
    }
    validate_value(kind, &value)?;
    Ok(Some(serde_json::from_value(value)?))
}
pub(crate) async fn all<T: DeserializeOwned>(
    connection: &mut SqliteConnection,
    kind: &str,
) -> crate::Result<Vec<(String, T)>> {
    if kind != "$legacy" {
        return all_for_owner(connection, kind, None).await;
    }
    let keys:Vec<String>=sqlx::query_scalar("SELECT id FROM main.operation_publications WHERE kind=? AND deleted=0 ORDER BY id").bind(kind).fetch_all(&mut *connection).await?;
    let mut records = Vec::new();
    for key in keys {
        match read(connection, kind, &key).await {
            Ok(Some(record)) => records.push((key, record)),
            Ok(None) => {}
            Err(error) => {
                tracing::debug!(%kind,%key,%error,"Recovery record unavailable; original retained and other records continue")
            }
        }
    }
    Ok(records)
}
pub(crate) async fn all_for_owner<T: DeserializeOwned>(
    connection: &mut SqliteConnection,
    kind: &str,
    owner: Option<&str>,
) -> crate::Result<Vec<(String, T)>> {
    let mut records = Vec::new();
    for selected in select_records(connection, kind, None, owner).await? {
        if let Some(value) = selected.decode_for_listing().await {
            records.push((selected.key, value));
        }
    }
    Ok(records)
}

pub(crate) async fn write<T: Serialize>(
    connection: &mut SqliteConnection,
    kind: &str,
    key: &str,
    record: Option<&T>,
) -> crate::Result<()> {
    write_inner(connection, kind, key, record, false).await
}
async fn write_imported<T: Serialize>(
    connection: &mut SqliteConnection,
    kind: &str,
    key: &str,
    record: Option<&T>,
) -> crate::Result<()> {
    write_inner(connection, kind, key, record, true).await
}
async fn write_inner<T: Serialize>(
    connection: &mut SqliteConnection,
    kind: &str,
    key: &str,
    record: Option<&T>,
    import: bool,
) -> crate::Result<()> {
    if !import {
        let opaque: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM main.operation_opaque WHERE kind=?)",
        )
        .bind(kind)
        .fetch_one(&mut *connection)
        .await?;
        if opaque {
            return Err(invalid(
                "Legacy extension retained read-only for this operation kind",
            ));
        }
    }
    let previous:Option<(Option<String>,i64,String,String,bool)>=sqlx::query_as("SELECT instance_id,revision,object_path,sha256,deleted FROM main.operation_publications WHERE kind=? AND id=?").bind(kind).bind(key).fetch_optional(&mut *connection).await?;
    let revision = previous
        .as_ref()
        .map(|(_, revision, _, _, _)| *revision)
        .unwrap_or(0)
        .checked_add(1)
        .ok_or_else(|| invalid("Operation revision overflow"))?;
    let Some(record) = record else {
        if let Some((_, _, _, _, false)) = &previous {
            let _: Value = read(connection, kind, key)
                .await?
                .ok_or_else(|| invalid("Operation record disappeared"))?;
        }
        sqlx::query("UPDATE main.operation_publications SET revision=?,deleted=1 WHERE kind=? AND id=?").bind(revision).bind(kind).bind(key).execute(connection).await?;
        return Ok(());
    };
    let mut value = serde_json::to_value(record)?;
    if let Some((owner, old_revision, path, hash, false)) = &previous {
        let mut old = crate::state::recovery::record::read(
            &current_path(connection, path, None).await?,
            hash,
            kind,
            key,
            owner.as_deref(),
            *old_revision,
        )
        .await?;
        if let (Some(old), Some(current)) =
            (old.as_object_mut(), value.as_object())
        {
            for (name, value) in current {
                let mut next = value.clone();
                if matches!(name.as_str(), "state" | "payload")
                    && let (Some(previous), Some(incoming)) =
                        (old.get(name).and_then(Value::as_str), value.as_str())
                {
                    let previous: Value = serde_json::from_str(previous)?;
                    let mut incoming: Value = serde_json::from_str(incoming)?;
                    if kind == "install_jobs" && name == "state" {
                        let known =
                            serde_json::to_value(serde_json::from_value::<
                                crate::install::model::InstallJobState,
                            >(
                                previous.clone()
                            )?)?;
                        retain_extensions(&previous, &known, &mut incoming);
                    } else {
                        retain_unknown(&previous, &mut incoming);
                    }
                    next = Value::String(serde_json::to_string(&incoming)?);
                }
                old.insert(name.clone(), next);
            }
            value = Value::Object(old.clone());
        }
    }
    // Newer inner protocols must never be silently rounded down by a typed write.
    if !import {
        if let Some((owner, old_revision, path, hash, false)) = &previous {
            let previous = crate::state::recovery::record::read(
                &current_path(connection, path, None).await?,
                hash,
                kind,
                key,
                owner.as_deref(),
                *old_revision,
            )
            .await?;
            validate_value(kind, &previous)?;
        }
        validate_value(kind, &value)?;
    }
    if !import {
        for field in ["payload", "state"] {
            if let Some(text) = value.get(field).and_then(Value::as_str) {
                let payload: Value = serde_json::from_str(text)?;
                for name in ["schema_version", "schemaVersion"] {
                    if payload
                        .get(name)
                        .is_some_and(|value| value.as_u64() != Some(1))
                    {
                        return Err(invalid(
                            "Newer operation payload retained read-only",
                        ));
                    }
                }
            }
        }
    }
    let owner = value
        .get("instance_id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| {
            if matches!(
                kind,
                "content_file_operations" | "resource_legacy_rollback_journals"
            ) {
                Some(key.into())
            } else {
                previous
                    .as_ref()
                    .and_then(|(owner, _, _, _, _)| owner.clone())
            }
        });
    let owner = if owner.is_none() && kind == "resource_entry_graphs" {
        sqlx::query_scalar::<_,String>("SELECT instance_id FROM instances.instance_content_entries WHERE id=?").bind(key).fetch_optional(&mut *connection).await?
    } else {
        owner
    };
    let owner = if owner.is_none() && kind == "resource_execution_journals" {
        read::<Value>(connection, "resource_operation_plans", key)
            .await?
            .and_then(|value| value["instance_id"].as_str().map(str::to_owned))
    } else {
        owner
    };
    let root = root(connection).await?;
    let mut boundary = root.clone();
    let mut profile_storage = None;
    let mut directory = root
        .join(crate::state::layout::EXTERNAL_OPERATIONS)
        .join(crate::state::instances::manifest::id_key(
            owner.as_deref().unwrap_or("_launcher"),
        ))
        .join("operations");
    let detached = if let Some(owner) = owner.as_deref() {
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM main.operation_detached_owners WHERE instance_id=?)")
            .bind(owner).fetch_one(&mut *connection).await?
    } else {
        false
    };
    if let Some(owner) = owner.as_deref().filter(|_| !detached) {
        let row:Option<(String,Option<String>,Option<String>,Option<String>)>=sqlx::query_as("SELECT path,symlink_target,game_dir_override,linked_dot_minecraft FROM instances.instances WHERE id=?").bind(owner).fetch_optional(&mut *connection).await?;
        if let Some((path, None, None, None)) = row {
            let content = super::sync_documents::configured_root(&root)
                .await?
                .join("profiles");
            let profile = content.join(path);
            if let (Ok(base), Ok(actual)) = (
                tokio::fs::canonicalize(&content).await,
                tokio::fs::canonicalize(&profile).await,
            ) {
                if actual.starts_with(&base)
                    && actual != base
                    && !tokio::fs::symlink_metadata(&profile)
                        .await?
                        .file_type()
                        .is_symlink()
                {
                    profile_storage = Some(base);
                    boundary = actual.clone();
                    directory = actual.join(".axolotl/operations");
                }
            }
        }
    }
    let canonical = owned_directory(&boundary, &directory).await?;
    let path = canonical.join(format!(
        "{}-{}.json",
        crate::state::recovery::record::digest(
            format!("{kind}:{key}").as_bytes()
        ),
        uuid::Uuid::new_v4()
    ));
    let publication = if portable_history(kind, &value) {
        match profile_storage.as_deref() {
            Some(profiles) => portable_path(PROFILES_PATH, profiles, &path),
            None => portable_path(
                SETTINGS_PATH,
                &tokio::fs::canonicalize(&root).await?,
                &path,
            ),
        }
    } else {
        None
    }
    .unwrap_or_else(|| path.to_string_lossy().into_owned());
    let hash = crate::state::recovery::record::write(
        &path,
        kind,
        key,
        owner.as_deref(),
        revision,
        value,
    )
    .await?;
    sqlx::query("INSERT INTO main.operation_publications(kind,id,instance_id,revision,object_path,sha256,deleted) VALUES(?,?,?,?,?,?,0) ON CONFLICT(kind,id) DO UPDATE SET instance_id=excluded.instance_id,revision=excluded.revision,object_path=excluded.object_path,sha256=excluded.sha256,deleted=0").bind(kind).bind(key).bind(owner).bind(revision).bind(publication).bind(hash).execute(connection).await?;
    Ok(())
}

type RemovalRecord = (String, String, Option<String>, i64, String, String);

/// A routing fence retains operation history even if deleting the profile
/// fails. It never marks a task complete or authorizes file recovery.
pub(crate) async fn preserve_instance_before_removal(
    pool: &sqlx::SqlitePool,
    instance_id: &str,
    removed_path: &Path,
) -> crate::Result<()> {
    preserve_instance_before_removal_with_hook(
        pool,
        instance_id,
        removed_path,
        || async {},
    )
    .await
}

pub(crate) async fn detach_instance_before_removal(
    pool: &sqlx::SqlitePool,
    instance_id: &str,
) -> crate::Result<()> {
    let mut connection = pool.acquire().await?;
    if active(&mut connection).await? {
        mark_detached_owner(&mut connection, instance_id).await?;
    }
    Ok(())
}

async fn mark_detached_owner(
    connection: &mut SqliteConnection,
    instance_id: &str,
) -> crate::Result<()> {
    sqlx::query("INSERT OR IGNORE INTO main.operation_detached_owners(instance_id) VALUES(?)")
        .bind(instance_id).execute(connection).await?;
    Ok(())
}

async fn preserve_instance_before_removal_with_hook<F, Fut>(
    pool: &sqlx::SqlitePool,
    instance_id: &str,
    removed_path: &Path,
    before_publish: F,
) -> crate::Result<()>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    let (settings_root, records) = {
        let mut transaction = pool.begin_with("BEGIN IMMEDIATE").await?;
        if !active(&mut transaction).await? {
            return Ok(());
        }
        mark_detached_owner(&mut transaction, instance_id).await?;
        let settings_root = root(&mut transaction).await?;
        let records = removal_records(&mut transaction, instance_id).await?;
        transaction.commit().await?;
        (settings_root, records)
    };
    if records.is_empty() {
        return Ok(());
    }
    let removed_path = match tokio::fs::canonicalize(removed_path).await {
        Ok(path) => path,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    };
    let content_root =
        super::sync_documents::configured_root(&settings_root).await?;
    let content_root = tokio::fs::canonicalize(&content_root)
        .await
        .unwrap_or(content_root);
    let settings_root = tokio::fs::canonicalize(&settings_root).await?;
    let mut replacements = Vec::new();
    for (kind, key, owner, revision, stored_path, hash) in &records {
        let path = resolve_path(stored_path, &settings_root, &content_root)?;
        if !path.starts_with(&removed_path) {
            continue;
        }
        check_portable_path(&path, stored_path).await?;
        let directory = settings_root
            .join(crate::state::layout::EXTERNAL_OPERATIONS)
            .join(crate::state::instances::manifest::id_key(instance_id))
            .join("operations")
            .join(uuid::Uuid::new_v4().to_string());
        if tokio::fs::canonicalize(&settings_root)
            .await?
            .starts_with(&removed_path)
        {
            return Err(invalid(
                "Operation preservation destination is inside the removal tree",
            ));
        }
        let directory = owned_directory(&settings_root, &directory).await?;
        if directory.starts_with(&removed_path) {
            return Err(invalid(
                "Operation preservation destination is inside the removal tree",
            ));
        }
        let destination = directory.join(
            path.file_name()
                .ok_or_else(|| invalid("Operation filename is missing"))?,
        );
        crate::state::recovery::record::copy_exact(
            &path,
            &destination,
            hash,
            kind,
            key,
            owner.as_deref(),
            *revision,
        )
        .await?;
        let destination = if stored_path.starts_with(PROFILES_PATH) {
            portable_path(
                SETTINGS_PATH,
                &tokio::fs::canonicalize(&settings_root).await?,
                &destination,
            )
            .ok_or_else(|| {
                invalid("Preserved operation is outside the data root")
            })?
        } else {
            destination.to_string_lossy().into_owned()
        };
        replacements.push((kind, key, destination));
    }
    before_publish().await;
    let mut transaction = pool.begin_with("BEGIN IMMEDIATE").await?;
    if removal_records(&mut transaction, instance_id).await? != records {
        return Err(invalid(
            "Operation changed while preparing instance removal; retry removal",
        ));
    }
    for (kind, key, destination) in replacements {
        sqlx::query("UPDATE main.operation_publications SET object_path=? WHERE kind=? AND id=?")
            .bind(destination).bind(kind).bind(key)
            .execute(&mut *transaction).await?;
    }
    transaction.commit().await?;
    Ok(())
}

async fn removal_records(
    connection: &mut SqliteConnection,
    instance_id: &str,
) -> crate::Result<Vec<RemovalRecord>> {
    Ok(sqlx::query_as("SELECT kind,id,instance_id,revision,object_path,sha256 FROM main.operation_publications WHERE instance_id=? AND deleted=0 ORDER BY kind,id")
        .bind(instance_id).fetch_all(connection).await?)
}

pub(crate) async fn ensure_instance_supported(
    pool: &sqlx::SqlitePool,
    instance_id: &str,
) -> crate::Result<()> {
    ensure_removal_supported(pool, instance_id, false).await
}

// Portable parent resolution attaches the path to the underlying OS error.
fn missing_record(error: &crate::Error) -> bool {
    let kind = match error.raw.as_ref() {
        crate::ErrorKind::StdIOError(error) => error.kind(),
        crate::ErrorKind::IOError(error) => error.kind(),
        _ => return false,
    };
    kind == std::io::ErrorKind::NotFound
}

pub(crate) async fn ensure_removal_supported(
    pool: &sqlx::SqlitePool,
    instance_id: &str,
    missing_managed_profile: bool,
) -> crate::Result<()> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(());
    }
    let keys:Vec<(String,String)>=sqlx::query_as("SELECT kind,id FROM main.operation_publications WHERE instance_id=? AND deleted=0").bind(instance_id).fetch_all(&mut *connection).await?;
    for (kind, key) in keys {
        ensure_known_kind(&kind)?;
        let value = match read::<Value>(&mut connection, &kind, &key).await {
            Ok(Some(value)) => value,
            Ok(None) => return Err(invalid("Missing selected operation")),
            Err(error)
                if missing_managed_profile
                    && matches!(
                        kind.as_str(),
                        "$legacy"
                            | "install_jobs"
                            | "resource_entry_graphs"
                            | "resource_operation_plans"
                    )
                    && missing_record(&error) =>
            {
                continue;
            }
            Err(error) => return Err(error),
        };
        for field in ["payload", "state"] {
            if let Some(text) = value.get(field).and_then(Value::as_str) {
                let _: Value = super::compatibility::decode_payload(text)?;
            }
        }
    }
    Ok(())
}
pub(crate) async fn can_replay_owner(
    pool: &sqlx::SqlitePool,
    owner: &str,
) -> crate::Result<bool> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(true);
    }
    Ok(sqlx::query_scalar::<_, bool>("SELECT NOT EXISTS(SELECT 1 FROM main.operation_detached_owners WHERE instance_id=?) OR EXISTS(SELECT 1 FROM instances.instances WHERE id=?)")
        .bind(owner).bind(owner).fetch_one(&mut *connection).await?)
}

pub(crate) async fn ensure_cleanup_supported(
    pool: &sqlx::SqlitePool,
) -> crate::Result<()> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(());
    }
    let opaque: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM main.operation_opaque)",
    )
    .fetch_one(&mut *connection)
    .await?;
    if opaque {
        return Err(invalid(
            "Opaque legacy operation attachments prevent destructive cleanup",
        ));
    }
    let keys: Vec<(String, String)> = sqlx::query_as(
        "SELECT kind,id FROM main.operation_publications WHERE deleted=0",
    )
    .fetch_all(&mut *connection)
    .await?;
    for (kind, key) in keys {
        ensure_known_kind(&kind)?;
        let value: Value =
            read(&mut connection, &kind, &key).await?.ok_or_else(|| {
                invalid("Missing operation authority prevents cleanup")
            })?;
        for field in ["payload", "state"] {
            if let Some(text) = value.get(field).and_then(Value::as_str) {
                let _: Value = super::compatibility::decode_payload(text)?;
            }
        }
    }
    Ok(())
}

/// Copy every selected immutable generation, including retained damaged files.
/// Read decisions from the frozen core snapshot, never the live database whose
/// selected operation may change while these immutable objects are copied.
/// A backup keeps the SQL snapshot's object-path mapping in a portable manifest.
pub(crate) async fn backup(
    snapshot: &Path,
    staging: &Path,
    settings_root: &Path,
) -> crate::Result<()> {
    backup_with_directory_hook(snapshot, staging, settings_root, |_| {}).await
}

async fn backup_with_directory_hook<F>(
    snapshot: &Path,
    staging: &Path,
    settings_root: &Path,
    mut before_directory_read: F,
) -> crate::Result<()>
where
    F: FnMut(&Path),
{
    let snapshot =
        crate::state::db_backup::sqlite_native_path(snapshot).await?;
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(snapshot.as_ref())
                .read_only(true),
        )
        .await?;
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(());
    }
    let records:Vec<(String,String,Option<String>,i64,String,String,bool)>=sqlx::query_as("SELECT kind,id,instance_id,revision,object_path,sha256,deleted FROM main.operation_publications ORDER BY kind,id").fetch_all(&mut *connection).await?;
    drop(connection);
    pool.close().await;
    let destination = staging.join("operation-records");
    let content_root =
        super::sync_documents::configured_root(settings_root).await?;
    let mut directories =
        std::collections::BTreeMap::<PathBuf, Vec<(PathBuf, &str)>>::new();
    for (_, _, _, _, stored, _, deleted) in &records {
        if *deleted {
            continue;
        }
        let path = resolve_path(stored, settings_root, &content_root)?;
        check_portable_path(&path, stored).await?;
        let parent = path
            .parent()
            .ok_or_else(|| invalid("Operation envelope parent unavailable"))?;
        directories
            .entry(parent.to_owned())
            .or_default()
            .push((path, stored));
    }
    for (parent, paths) in directories {
        // Legacy imports can put thousands of generations in one directory.
        // Index its names once, then visit only each selected stem's range.
        before_directory_read(&parent);
        let mut entries = tokio::fs::read_dir(&parent).await?;
        let mut files = std::collections::BTreeMap::new();
        while let Some(entry) = entries.next_entry().await? {
            let name = entry.file_name();
            if !name.to_string_lossy().ends_with(".lock") {
                files.insert(name, entry);
            }
        }
        for (path, stored) in paths {
            let stem =
                path.file_stem().and_then(|stem| stem.to_str()).ok_or_else(
                    || invalid("Operation envelope filename invalid"),
                )?;
            let folder = destination.join(
                crate::state::recovery::record::digest(stored.as_bytes()),
            );
            let mut envelope = None;
            let mut previous_envelope = false;
            let previous_name = format!(
                "{}.previous",
                path.file_name()
                    .expect("envelope filename")
                    .to_string_lossy()
            );
            for (name, entry) in
                files.range(std::ffi::OsString::from(stem)..).take_while(
                    |(name, _)| name.to_string_lossy().starts_with(stem),
                )
            {
                if !entry.file_type().await?.is_file() {
                    continue;
                }
                if entry.path() == path {
                    envelope = Some((entry.path(), folder.join(name)));
                    continue;
                }
                if name.to_string_lossy() == previous_name {
                    previous_envelope = true;
                }
                crate::state::persistence::document::write_blob(
                    &folder.join(name),
                    crate::state::recovery::record::bounded(
                        &entry.path(),
                        2 * 1024 * 1024,
                    )
                    .await?,
                )
                .await?;
            }
            // The live instance may be removed after the core snapshot was
            // frozen. Missing selected files must invalidate this backup.
            if envelope.is_none() && !previous_envelope {
                return Err(invalid(
                    "Selected operation envelope disappeared during backup",
                ));
            }
            if let Some((source, target)) = envelope {
                crate::state::persistence::document::write_blob(
                    &target,
                    crate::state::recovery::record::bounded(
                        &source,
                        2 * 1024 * 1024,
                    )
                    .await?,
                )
                .await?;
            }
        }
    }
    crate::state::persistence::document::write_json(
        &destination.join("references.json"),
        serde_json::to_vec(&records)?,
    )
    .await?;
    Ok(())
}

const IMPORT_KINDS: [&str; 10] = [
    "install_jobs",
    "resource_operation_plans",
    "resource_execution_journals",
    "resource_history_cleanup_plans",
    "resource_entry_graphs",
    "content_update_jobs",
    "content_file_operations",
    "pending_backup_repository_cleanups",
    "resource_legacy_rollback_journals",
    "$legacy-extra",
];

async fn completed_imports(
    connection: &mut SqliteConnection,
) -> crate::Result<std::collections::HashSet<String>> {
    let kinds: Vec<String> =
        sqlx::query_scalar("SELECT kind FROM main.operation_imports")
            .fetch_all(connection)
            .await?;
    Ok(kinds.into_iter().collect())
}

pub(crate) async fn legacy_import_pending(
    pool: &sqlx::SqlitePool,
) -> crate::Result<bool> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(false);
    }
    let completed = completed_imports(&mut connection).await?;
    Ok(IMPORT_KINDS.iter().any(|kind| !completed.contains(*kind)))
}

struct ImportProgress<'a> {
    display: Option<&'a mut crate::event::migration::MigrationProgress>,
    completed: u64,
    total: u64,
}
impl ImportProgress<'_> {
    fn advance(&mut self, count: u64) {
        self.completed = self.completed.saturating_add(count).min(self.total);
        if let Some(display) = &mut self.display {
            display.recovery(self.completed, self.total);
        }
    }
}

pub(crate) async fn import_legacy(
    pool: &sqlx::SqlitePool,
    root: &Path,
) -> crate::Result<()> {
    import_legacy_with_progress(pool, root, None).await
}

pub(crate) async fn import_legacy_with_progress(
    pool: &sqlx::SqlitePool,
    root: &Path,
    progress: Option<&mut crate::event::migration::MigrationProgress>,
) -> crate::Result<()> {
    use super::Collection;
    let mut destination = pool.acquire().await?;
    if !active(&mut destination).await? {
        return Ok(());
    }
    let completed = completed_imports(&mut destination).await?;
    if IMPORT_KINDS.iter().all(|kind| completed.contains(*kind)) {
        return Ok(());
    }
    let source = super::operations_db::legacy(root).await?;
    if source.is_none()
        && ["app.db", "release/app.db", "beta/app.db"]
            .iter()
            .any(|path| root.join(path).is_file())
    {
        return Err(invalid(
            "Legacy operation source is unavailable; empty handover was refused",
        ));
    }
    let mut extra_tables = vec![
        "install_job_items".to_owned(),
        "scheduler_tags".to_owned(),
        "scheduler_restart_budget".to_owned(),
        "resource_legacy_rollback_journals".to_owned(),
    ];
    let mut counts = std::collections::HashMap::<String, u64>::new();
    if let Some(source) = &source {
        let frozen: Value =
            serde_json::from_str(include_str!("database_baseline.json"))?;
        // The optional task archive has no recovery or file obligations.
        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM sqlite_schema WHERE type='table' AND name COLLATE NOCASE <> 'task_history'",
        )
        .fetch_all(source)
        .await?;
        for table in tables {
            if !table.starts_with('_')
                && !table.starts_with("sqlite_")
                && !frozen["tables"].as_array().is_some_and(|known| {
                    known.iter().any(|known| known["name"] == table)
                })
                && !extra_tables.contains(&table)
            {
                extra_tables.push(table.clone());
            }
            if IMPORT_KINDS.contains(&table.as_str())
                || extra_tables.contains(&table)
            {
                let count: i64 =
                    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                        "SELECT COUNT(*) FROM \"{}\"",
                        table.replace('"', "\"\"")
                    )))
                    .fetch_one(source)
                    .await?;
                counts.insert(table, count.max(0) as u64);
            }
        }
    }
    // Include a unit for each durable receipt. Processing every row alone is
    // insufficient to report a completed, crash-safe takeover.
    let mut total = IMPORT_KINDS
        .iter()
        .filter(|kind| !completed.contains(**kind))
        .count() as u64;
    if !completed.contains("$legacy-extra") {
        total += extra_tables
            .iter()
            .map(|table| counts.get(table).copied().unwrap_or(0))
            .sum::<u64>();
    }
    for kind in IMPORT_KINDS
        .iter()
        .filter(|kind| **kind != "$legacy-extra" && !completed.contains(**kind))
    {
        total += counts.get(*kind).copied().unwrap_or(0)
            * if *kind == "resource_legacy_rollback_journals" {
                1
            } else {
                2
            };
    }
    let mut progress = ImportProgress {
        display: progress,
        completed: 0,
        total,
    };
    progress.advance(0);
    macro_rules! import {
        ($kind:literal, $collection:ty) => {{
            if !completed.contains($kind) {
                let raw_count = if let Some(source) = &source {
                    capture_legacy(&mut destination, source, $kind, &mut progress).await?
                } else { 0 };
                let rows = if let Some(source) = &source {
                    let mut connection = source.acquire().await?;
                    match <$collection as Collection>::read_all(&mut connection).await {
                        Ok(rows) => rows,
                        Err(error) => {
                            tracing::warn!(kind=$kind,%error,"Legacy operation rows retained as opaque attachments");
                            sqlx::query("INSERT OR IGNORE INTO main.operation_opaque(kind) VALUES(?)").bind($kind).execute(&mut *destination).await?;
                            Vec::new()
                        }
                    }
                } else { Vec::new() };
                if rows.len() as u64 != raw_count {
                    sqlx::query("INSERT OR IGNORE INTO main.operation_opaque(kind) VALUES(?)").bind($kind).execute(&mut *destination).await?;
                }
                let interpreted = rows.len() as u64;
                let mut transaction = destination.begin_with("BEGIN IMMEDIATE").await?;
                for (key, record) in rows {
                    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM main.operation_publications WHERE kind=? AND id=?)").bind($kind).bind(&key).fetch_one(&mut *transaction).await?;
                    if !exists { write_imported(&mut transaction, $kind, &key, Some(&record)).await?; }
                    progress.advance(1);
                }
                // Opaque rows have been preserved and examined, not discarded.
                progress.advance(raw_count.saturating_sub(interpreted));
                sqlx::query("INSERT OR IGNORE INTO main.operation_imports(kind) VALUES(?)").bind($kind).execute(&mut *transaction).await?;
                transaction.commit().await?;
                progress.advance(1);
            }
        }};
    }
    if !completed.contains("$legacy-extra") {
        if let Some(source) = &source {
            for table in &extra_tables {
                capture_legacy(&mut destination, source, table, &mut progress)
                    .await?;
            }
        }
        sqlx::query("INSERT OR IGNORE INTO main.operation_imports(kind) VALUES('$legacy-extra')").execute(&mut *destination).await?;
        progress.advance(1);
    }
    import!("install_jobs", super::install_jobs::InstallJobs);
    import!(
        "resource_operation_plans",
        super::resource_operation_plans::ResourceOperationPlans
    );
    import!(
        "resource_execution_journals",
        super::resource_execution_journals::ResourceExecutionJournals
    );
    import!(
        "resource_history_cleanup_plans",
        super::resource_history_cleanup_plans::ResourceHistoryCleanupPlans
    );
    import!(
        "resource_entry_graphs",
        super::resource_entry_graphs::ResourceEntryGraphs
    );
    import!(
        "content_update_jobs",
        super::content_update_jobs::ContentUpdateJobs
    );
    import!(
        "content_file_operations",
        super::content_file_operations::ContentFileOperations
    );
    import!("pending_backup_repository_cleanups", super::pending_backup_repository_cleanups::PendingBackupRepositoryCleanups);
    if !completed.contains("resource_legacy_rollback_journals") {
        let mut transaction = destination.begin_with("BEGIN IMMEDIATE").await?;
        if let Some(source) = &source {
            let rows: Vec<(String, String)> = sqlx::query_as("SELECT instance_id,payload FROM resource_legacy_rollback_journals").fetch_all(source).await?;
            for (key, payload) in rows {
                let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM main.operation_publications WHERE kind='resource_legacy_rollback_journals' AND id=?)").bind(&key).fetch_one(&mut *transaction).await?;
                if !exists {
                    write_imported(
                        &mut transaction,
                        "resource_legacy_rollback_journals",
                        &key,
                        Some(&serde_json::json!({"payload":payload})),
                    )
                    .await?;
                }
                progress.advance(1);
            }
        }
        sqlx::query("INSERT OR IGNORE INTO main.operation_imports(kind) VALUES('resource_legacy_rollback_journals')").execute(&mut *transaction).await?;
        transaction.commit().await?;
        progress.advance(1);
    }
    Ok(())
}

pub(crate) async fn interpret_instance(
    pool: &sqlx::SqlitePool,
    instance_id: &str,
) -> crate::Result<()> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(());
    }
    let keys:Vec<(String,String)>=sqlx::query_as("SELECT kind,id FROM main.operation_publications WHERE instance_id=? AND deleted=0").bind(instance_id).fetch_all(&mut *connection).await?;
    for (kind, key) in keys {
        ensure_known_kind(&kind)?;
        let value: Value = read(&mut connection, &kind, &key)
            .await?
            .ok_or_else(|| invalid("Selected recovery record absent"))?;
        for field in ["payload", "state"] {
            if let Some(text) = value.get(field).and_then(Value::as_str) {
                let _: Value = super::compatibility::decode_payload(text)?;
            }
        }
    }
    Ok(())
}

fn retain_unknown(previous: &Value, incoming: &mut Value) {
    if let (Some(previous), Some(incoming)) =
        (previous.as_object(), incoming.as_object_mut())
    {
        for (key, value) in previous {
            match incoming.get_mut(key) {
                Some(current) => retain_unknown(value, current),
                None => {
                    incoming.insert(key.clone(), value.clone());
                }
            }
        }
    }
}

/// Missing known optional fields represent deletion. Only fields omitted by
/// the old record's typed representation are extensions to carry forward.
fn retain_extensions(previous: &Value, known: &Value, incoming: &mut Value) {
    if let (Some(previous), Some(known), Some(incoming)) = (
        previous.as_object(),
        known.as_object(),
        incoming.as_object_mut(),
    ) {
        for (key, value) in previous {
            match (known.get(key), incoming.get_mut(key)) {
                (None, None) => {
                    incoming.insert(key.clone(), value.clone());
                }
                (Some(known), Some(current)) => {
                    retain_extensions(value, known, current);
                }
                _ => {}
            }
        }
    }
}
pub(crate) async fn strict_all<T: DeserializeOwned>(
    connection: &mut SqliteConnection,
    kind: &str,
) -> crate::Result<Vec<(String, T)>> {
    let keys: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM main.operation_publications WHERE kind=? AND deleted=0",
    )
    .bind(kind)
    .fetch_all(&mut *connection)
    .await?;
    let mut rows = Vec::new();
    for key in keys {
        let record = read(connection, kind, &key)
            .await?
            .ok_or_else(|| invalid("Selected recovery absent"))?;
        rows.push((key, record));
    }
    Ok(rows)
}

/// Recover paths copied with the data root while keeping active file work
/// fenced. A matching envelope authenticates the publication's identity, not
/// the absolute paths that may still be embedded in pending file work.
pub(crate) async fn rebind_copied_history(
    pool: &sqlx::SqlitePool,
    settings_root: &Path,
    content_root: &Path,
) -> crate::Result<()> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(());
    }
    let records: Vec<(String, String, Option<String>, i64, String, String, Option<String>)> = sqlx::query_as(
        "SELECT p.kind,p.id,p.instance_id,p.revision,p.object_path,p.sha256,i.path \
         FROM main.operation_publications p \
         LEFT JOIN instances.instances i ON i.id=p.instance_id AND i.symlink_target IS NULL \
             AND i.game_dir_override IS NULL AND i.linked_dot_minecraft IS NULL \
             AND NOT EXISTS(SELECT 1 FROM main.operation_detached_owners d WHERE d.instance_id=i.id) \
         WHERE p.deleted=0 AND p.kind IN ('install_jobs','resource_operation_plans','resource_entry_graphs') \
             AND NOT EXISTS(SELECT 1 FROM main.operation_opaque o WHERE o.kind=p.kind)",
    ).fetch_all(&mut *connection).await?;
    drop(connection);
    let settings = tokio::fs::canonicalize(settings_root).await?;
    let profiles_dir = Path::new(crate::state::INSTANCES_FOLDER_NAME);
    let profiles_root = content_root.join(profiles_dir);
    let profiles = tokio::fs::canonicalize(&profiles_root).await.ok();
    for (kind, key, owner, revision, old, hash, profile) in records {
        let old_path = Path::new(&old);
        if !old_path.is_absolute() {
            continue;
        }
        let external = Path::new(crate::state::layout::EXTERNAL_OPERATIONS)
            .join(crate::state::instances::manifest::id_key(
                owner.as_deref().unwrap_or("_launcher"),
            ))
            .join("operations");
        let Some(filename) = old_path.file_name().filter(|_| {
            old_path
                .extension()
                .is_some_and(|extension| extension == "json")
        }) else {
            continue;
        };
        let candidate = if old_path.ends_with(external.join(filename)) {
            let relative = external.join(filename);
            Some((settings_root.join(&relative), settings.join(relative)))
        } else {
            profiles.as_ref().zip(profile.as_deref()).and_then(
                |(profiles, profile)| {
                    let relative = crate::util::io::safe_relative_join(
                        Path::new(""),
                        profile,
                    )
                    .ok()?
                    .join(".axolotl/operations")
                    .join(filename);
                    old_path.ends_with(profiles_dir.join(&relative)).then(
                        || {
                            (
                                profiles_root.join(&relative),
                                profiles.join(relative),
                            )
                        },
                    )
                },
            )
        };
        let Some((candidate, canonical_candidate)) = candidate else {
            continue;
        };
        // Check the parent so a verified .previous can recover a missing
        // primary, while junctions below the current roots stay excluded.
        let Some((parent, expected)) =
            candidate.parent().zip(canonical_candidate.parent())
        else {
            continue;
        };
        if !matches!(tokio::fs::canonicalize(parent).await, Ok(path) if path == expected)
        {
            continue;
        }
        let read = |path| {
            crate::state::recovery::record::read(
                path,
                &hash,
                &kind,
                &key,
                owner.as_deref(),
                revision,
            )
        };
        let Ok(value) = read(&candidate).await else {
            continue;
        };
        if validate_value(&kind, &value).is_err()
            || !portable_history(&kind, &value)
            || (old_path != canonical_candidate
                && old_path != candidate
                && !matches!(tokio::fs::symlink_metadata(old_path).await, Err(error) if error.kind() == std::io::ErrorKind::NotFound))
        {
            continue;
        }
        let Some(relative) =
            portable_path(SETTINGS_PATH, &settings, &canonical_candidate)
                .filter(|_| {
                    canonical_candidate.starts_with(
                        settings
                            .join(crate::state::layout::EXTERNAL_OPERATIONS),
                    )
                })
                .or_else(|| {
                    profiles.as_deref().and_then(|base| {
                        portable_path(PROFILES_PATH, base, &canonical_candidate)
                    })
                })
        else {
            continue;
        };
        sqlx::query("UPDATE main.operation_publications SET object_path=? WHERE kind=? AND id=? AND revision=? AND sha256=? AND object_path=? AND deleted=0")
            .bind(relative).bind(kind).bind(key).bind(revision).bind(hash).bind(old).execute(pool).await?;
    }
    Ok(())
}

pub(crate) async fn interpret_all(
    pool: &sqlx::SqlitePool,
) -> crate::Result<usize> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(0);
    }
    let keys:Vec<(String,String,Option<String>)>=sqlx::query_as("SELECT kind,id,instance_id FROM main.operation_publications WHERE deleted=0").fetch_all(&mut *connection).await?;
    let mut unavailable = 0;
    for (kind, key, owner) in keys {
        let interpreted = async {
            let value: Value = read(&mut connection, &kind, &key)
                .await?
                .ok_or_else(|| invalid("Recovery record disappeared"))?;
            for field in ["payload", "state"] {
                if let Some(text) = value.get(field).and_then(Value::as_str) {
                    let _: Value = super::compatibility::decode_payload(text)?;
                }
            }
            Ok::<_, crate::Error>(())
        }
        .await;
        if let Err(error) = interpreted {
            unavailable += 1;
            tracing::debug!(%kind,%key,?owner,%error,"Record preserved; interpretation failed locally");
        }
    }
    Ok(unavailable)
}

/// Rebind only byte-identical immutable records after the content tree moved.
pub(crate) async fn move_authority(
    pool: &sqlx::SqlitePool,
    settings_root: &Path,
    old_content: &Path,
    new_content: &Path,
) -> crate::Result<()> {
    let old_profiles = old_content.join(crate::state::INSTANCES_FOLDER_NAME);
    let canonical_old_profiles =
        tokio::fs::canonicalize(&old_profiles).await.ok();
    let mut transaction = pool.begin_with("BEGIN IMMEDIATE").await?;
    let records:Vec<(String,String,Option<String>,i64,String,String)>=sqlx::query_as("SELECT kind,id,instance_id,revision,object_path,sha256 FROM main.operation_publications WHERE deleted=0").fetch_all(&mut *transaction).await?;
    for (kind, key, owner, revision, path, hash) in records {
        if path.starts_with(PROFILES_PATH) {
            let next = resolve_path(&path, settings_root, new_content)?;
            check_portable_path(&next, &path).await?;
            let value = crate::state::recovery::record::read(
                &next,
                &hash,
                &kind,
                &key,
                owner.as_deref(),
                revision,
            )
            .await?;
            ensure_portable_history(&path, &kind, &value)?;
            continue;
        }
        if Path::new(&path).starts_with(
            settings_root.join(crate::state::layout::EXTERNAL_OPERATIONS),
        ) {
            continue;
        }
        let absolute_path = Path::new(&path);
        let profile_relative =
            absolute_path.strip_prefix(&old_profiles).ok().or_else(|| {
                absolute_path
                    .strip_prefix(canonical_old_profiles.as_ref()?)
                    .ok()
            });
        let Some(profile_relative) = profile_relative else {
            continue;
        };
        if !profile_relative
            .components()
            .any(|component| component.as_os_str() == "operations")
        {
            continue;
        }
        let relative = Path::new("profiles").join(profile_relative);
        let next = new_content.join(relative);
        crate::state::recovery::record::read(
            &next,
            &hash,
            &kind,
            &key,
            owner.as_deref(),
            revision,
        )
        .await?;
        sqlx::query("UPDATE main.operation_publications SET object_path=? WHERE kind=? AND id=? AND revision=? AND sha256=?").bind(next.to_string_lossy().into_owned()).bind(kind).bind(key).bind(revision).bind(hash).execute(&mut *transaction).await?;
    }
    transaction.commit().await?;
    Ok(())
}

pub(crate) async fn restore_references(
    connection: &mut SqliteConnection,
    root: &Path,
    content_root: &Path,
    bundle: &Path,
) -> crate::Result<()> {
    let source = bundle.join("operation-records");
    let references = source.join("references.json");
    if !tokio::fs::try_exists(&references).await? {
        return Err(invalid("Snapshot lacks operation reference inventory"));
    }
    let mut rows: Vec<(
        String,
        String,
        Option<String>,
        i64,
        String,
        String,
        bool,
    )> = serde_json::from_slice(
        &crate::state::recovery::record::bounded(&references, 16 * 1024 * 1024)
            .await?,
    )?;
    let mut selected:Vec<(String,String,Option<String>,i64,String,String,bool)>=sqlx::query_as("SELECT kind,id,instance_id,revision,object_path,sha256,deleted FROM main.operation_publications").fetch_all(&mut *connection).await?;
    rows.sort();
    selected.sort();
    if rows != selected
        || rows
            .windows(2)
            .any(|pair| pair[0].0 == pair[1].0 && pair[0].1 == pair[1].1)
    {
        return Err(invalid(
            "Operation backup inventory does not match its core snapshot",
        ));
    }
    for (kind, key, owner, revision, path, hash, deleted) in &rows {
        if *deleted {
            continue;
        }
        ensure_known_kind(kind)?;
        let filename = Path::new(path)
            .file_name()
            .ok_or_else(|| invalid("Invalid operation filename"))?;
        let value = crate::state::recovery::record::read(
            &source
                .join(crate::state::recovery::record::digest(path.as_bytes()))
                .join(filename),
            hash,
            kind,
            key,
            owner.as_deref(),
            *revision,
        )
        .await?;
        let portable =
            path.starts_with(SETTINGS_PATH) || path.starts_with(PROFILES_PATH);
        if portable && !portable_history(kind, &value) {
            return Err(invalid(
                "Portable operation publication has pending file work",
            ));
        }
        if has_file_obligation(kind, &value)
            && !Path::new(path).starts_with(
                root.join(crate::state::layout::EXTERNAL_OPERATIONS),
            )
            && !Path::new(path).starts_with(content_root.join("profiles"))
        {
            return Err(invalid(
                "Snapshot contains path-sensitive pending recovery; restore it to its original layout after recovery completes",
            ));
        }
    }
    for (kind, key, owner, revision, path, hash, deleted) in rows {
        if deleted {
            continue;
        }
        let saved = source
            .join(crate::state::recovery::record::digest(path.as_bytes()));
        let filename = Path::new(&path)
            .file_name()
            .ok_or_else(|| invalid("Invalid backed up operation filename"))?;
        crate::state::recovery::record::read(
            &saved.join(filename),
            &hash,
            &kind,
            &key,
            owner.as_deref(),
            revision,
        )
        .await?;
        let mut boundary = root.to_owned();
        let mut destination = root
            .join(crate::state::layout::EXTERNAL_OPERATIONS)
            .join(crate::state::instances::manifest::id_key(
                owner.as_deref().unwrap_or("_launcher"),
            ))
            .join("operations");
        if let Some(owner) = owner.as_deref() {
            let row:Option<(String,Option<String>,Option<String>,Option<String>)>=sqlx::query_as("SELECT path,symlink_target,game_dir_override,linked_dot_minecraft FROM instances.instances WHERE id=?").bind(owner).fetch_optional(&mut *connection).await?;
            if let Some((path, None, None, None)) = row {
                let profiles = content_root.join("profiles");
                let profile =
                    crate::util::io::safe_relative_join(&profiles, &path)?;
                if let (Ok(base), Ok(actual)) = (
                    tokio::fs::canonicalize(&profiles).await,
                    tokio::fs::canonicalize(&profile).await,
                ) {
                    if actual.starts_with(&base)
                        && actual != base
                        && !tokio::fs::symlink_metadata(&profile)
                            .await?
                            .file_type()
                            .is_symlink()
                    {
                        boundary = actual.clone();
                        destination = actual.join(".axolotl/operations");
                    }
                }
            }
        }
        let destination =
            destination.join(format!("restored-{}", uuid::Uuid::new_v4()));
        let destination = owned_directory(&boundary, &destination).await?;
        let mut entries = tokio::fs::read_dir(&saved).await?;
        while let Some(entry) = entries.next_entry().await? {
            if !entry.file_type().await?.is_file() {
                return Err(invalid("Unexpected object in operation backup"));
            }
            crate::state::persistence::document::write_blob(
                &destination.join(entry.file_name()),
                crate::state::recovery::record::bounded(
                    &entry.path(),
                    2 * 1024 * 1024,
                )
                .await?,
            )
            .await?;
        }
        let restored = destination.join(filename);
        crate::state::recovery::record::read(
            &restored,
            &hash,
            &kind,
            &key,
            owner.as_deref(),
            revision,
        )
        .await?;
        let publication = if path.starts_with(SETTINGS_PATH)
            || path.starts_with(PROFILES_PATH)
        {
            let settings = tokio::fs::canonicalize(root).await?;
            if boundary == root {
                portable_path(SETTINGS_PATH, &settings, &restored)
            } else {
                let profiles =
                    tokio::fs::canonicalize(content_root.join("profiles"))
                        .await?;
                portable_path(PROFILES_PATH, &profiles, &restored)
            }
            .ok_or_else(|| {
                invalid("Restored operation is outside its storage root")
            })?
        } else {
            restored.to_string_lossy().into_owned()
        };
        let updated=sqlx::query("UPDATE main.operation_publications SET object_path=? WHERE kind=? AND id=? AND revision=? AND sha256=?").bind(publication).bind(kind).bind(key).bind(revision).bind(hash).execute(&mut *connection).await?;
        if updated.rows_affected() != 1 {
            return Err(invalid(
                "Restored operation reference changed during publication",
            ));
        }
    }
    Ok(())
}

fn validate_value(kind: &str, value: &Value) -> crate::Result<()> {
    for field in ["payload", "state"] {
        if let Some(text) = value.get(field).and_then(Value::as_str) {
            let payload: Value = super::compatibility::decode_payload(text)?;
            if payload
                .pointer("/plan/schemaVersion")
                .is_some_and(|version| version.as_u64() != Some(1))
            {
                return Err(invalid("Newer operation plan retained read-only"));
            }
        }
    }
    if kind == "resource_entry_graphs" {
        for field in ["nodes", "edges"] {
            let text = value[field]
                .as_str()
                .ok_or_else(|| invalid("Dependency graph is unreadable"))?;
            let _: Value = serde_json::from_str(text)?;
        }
    }
    if kind == "install_jobs" {
        let kind = value["kind"]
            .as_str()
            .ok_or_else(|| invalid("Install kind unavailable"))?;
        let status = value["status"]
            .as_str()
            .ok_or_else(|| invalid("Install status unavailable"))?;
        if crate::install::model::InstallJobKind::from_stored_str(kind).as_str()
            != kind
            || crate::install::model::InstallJobStatus::from_stored_str(status)
                .as_str()
                != status
        {
            return Err(invalid("Future install operation retained read-only"));
        }
    }
    Ok(())
}

/// Preserve every original cell before typed import; future columns stay opaque.
async fn capture_legacy(
    destination: &mut SqliteConnection,
    source: &sqlx::SqlitePool,
    table: &str,
    progress: &mut ImportProgress<'_>,
) -> crate::Result<u64> {
    let baseline: Value =
        serde_json::from_str(include_str!("database_baseline.json"))?;
    let expected = baseline["tables"]
        .as_array()
        .and_then(|tables| tables.iter().find(|value| value["name"] == table));
    let mut connection = source.acquire().await?;
    let columns: Vec<String> =
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT name FROM pragma_table_info('{}') ORDER BY cid",
            table.replace('\'', "''")
        )))
        .fetch_all(&mut *connection)
        .await?;
    if columns.is_empty() {
        return Ok(0);
    }
    let expected_columns =
        expected.and_then(|expected| expected["columns"].as_array());
    if expected_columns.is_none_or(|expected_columns| {
        columns.iter().any(|column| {
            !expected_columns
                .iter()
                .any(|expected| expected.as_str() == Some(column))
        })
    }) {
        sqlx::query(
            "INSERT OR IGNORE INTO main.operation_opaque(kind) VALUES(?)",
        )
        .bind(table)
        .execute(&mut *destination)
        .await?;
    }
    let quoted_table = format!("\"{}\"", table.replace('"', "\"\""));
    let mut rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT * FROM {quoted_table}"
    )))
    .fetch(&mut *connection);
    let mut index = 0u64;
    while let Some(row) = rows.try_next().await? {
        let mut cells = serde_json::Map::new();
        for (column_index, column) in row.columns().iter().enumerate() {
            let raw = row.try_get_raw(column_index)?;
            let value = if raw.is_null() {
                Value::Null
            } else {
                match raw.type_info().name() {
                    "INTEGER" => {
                        Value::from(row.try_get::<i64, _>(column_index)?)
                    }
                    "REAL" => Value::from(row.try_get::<f64, _>(column_index)?),
                    "BLOB" => {
                        serde_json::json!({"sqlite_blob":row.try_get::<Vec<u8>,_>(column_index)?})
                    }
                    _ => Value::from(row.try_get::<String, _>(column_index)?),
                }
            };
            cells.insert(column.name().into(), value);
        }
        let key = format!("{table}:{index}");
        index += 1;
        let exists:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM main.operation_publications WHERE kind='$legacy' AND id=?)").bind(&key).fetch_one(&mut *destination).await?;
        if !exists {
            let owner = cells
                .get("instance_id")
                .and_then(Value::as_str)
                .map(str::to_owned);
            write_imported(destination,"$legacy",&key,Some(&serde_json::json!({"table":table,"instance_id":owner,"cells":cells}))).await?;
        }
        progress.advance(1);
    }
    Ok(index)
}

/// Resolve existing ancestors before creating each child, rejecting links before
/// they could direct even a directory creation outside the owned boundary.
pub(crate) async fn owned_directory(
    boundary: &Path,
    requested: &Path,
) -> crate::Result<PathBuf> {
    use std::path::Component;
    let relative = requested
        .strip_prefix(boundary)
        .map_err(|_| invalid("Operation directory is outside its owner"))?;
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(invalid("Operation path is not a contained relative path"));
    }
    let canonical = tokio::fs::canonicalize(boundary).await?;
    let mut current = canonical.clone();
    for component in relative.components() {
        current.push(component.as_os_str());
        let metadata = match tokio::fs::symlink_metadata(&current).await {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if let Err(error) = tokio::fs::create_dir(&current).await
                    && error.kind() != std::io::ErrorKind::AlreadyExists
                {
                    return Err(error.into());
                }
                tokio::fs::symlink_metadata(&current).await?
            }
            Err(error) => return Err(error.into()),
        };
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(invalid(
                "Operation directory has a link or non-directory ancestor",
            ));
        }
        let actual = tokio::fs::canonicalize(&current).await?;
        if !actual.starts_with(&canonical) {
            return Err(invalid("Operation directory escaped its owner"));
        }
        current = actual;
    }
    Ok(current)
}

pub(crate) async fn strict_owner<T: DeserializeOwned>(
    connection: &mut SqliteConnection,
    kind: &str,
    owner: &str,
) -> crate::Result<Vec<(String, T)>> {
    let keys:Vec<String>=sqlx::query_scalar("SELECT id FROM main.operation_publications WHERE kind=? AND instance_id=? AND deleted=0").bind(kind).bind(owner).fetch_all(&mut *connection).await?;
    let mut records = Vec::new();
    for key in keys {
        records.push((
            key.clone(),
            read(connection, kind, &key)
                .await?
                .ok_or_else(|| invalid("Selected operation absent"))?,
        ));
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    async fn removal_fixture() -> (tempfile::TempDir, sqlx::SqlitePool, PathBuf)
    {
        let root = tempfile::tempdir().unwrap();
        let profile = root.path().join("profiles/first");
        tokio::fs::create_dir_all(&profile).await.unwrap();
        let pool = super::super::databases::open(root.path()).await.unwrap();
        sqlx::query("INSERT INTO instances.instances(id,path,name,install_stage,launcher_feature_version,created,modified) VALUES ('first','first','First','installed','none',1,1),('other','other','Other','installed','none',1,1)")
            .execute(&pool).await.unwrap();
        pool.close().await;
        drop(pool);
        let instance_database = root.path().join("data/instances.db");
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .after_connect(move |connection, _| {
                let instance_database = instance_database.clone();
                Box::pin(async move {
                    sqlx::query("ATTACH DATABASE ? AS instances")
                        .bind(instance_database.to_string_lossy().into_owned())
                        .execute(connection)
                        .await?;
                    Ok(())
                })
            })
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(root.path().join("data/system.db")),
            )
            .await
            .unwrap();
        (root, pool, profile)
    }

    async fn removal_record(
        pool: &sqlx::SqlitePool,
        key: &str,
        owner: &str,
        dismissed: bool,
    ) -> RemovalRecord {
        let mut transaction = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        write_imported(&mut transaction, "example", key, Some(&json!({"instance_id":owner,"dismissed":dismissed,"future":{"retain":true}}))).await.unwrap();
        transaction.commit().await.unwrap();
        removal_records(&mut *pool.acquire().await.unwrap(), owner)
            .await
            .unwrap()
            .into_iter()
            .find(|record| record.1 == key)
            .unwrap()
    }

    #[tokio::test]
    async fn startup_reports_unreadable_publications_without_tombstoning_them()
    {
        let (root, pool, _) = removal_fixture().await;
        let missing = root.path().join("does-not-exist.json");
        sqlx::query("INSERT INTO main.operation_publications(kind,id,revision,object_path,sha256) VALUES('install_jobs','missing',1,?,'unavailable')")
            .bind(missing.to_string_lossy().as_ref()).execute(&pool).await.unwrap();
        assert_eq!(interpret_all(&pool).await.unwrap(), 1);
        let deleted: bool = sqlx::query_scalar("SELECT deleted FROM main.operation_publications WHERE id='missing'")
            .fetch_one(&pool).await.unwrap();
        assert!(!deleted);
    }

    #[tokio::test]
    async fn copied_history_rebinds_only_verified_records_without_pending_file_work()
     {
        let (root, pool, profile) = removal_fixture().await;
        let previous = tempfile::tempdir().unwrap();
        let managed = profile.join(".axolotl/operations");
        let external = Path::new(crate::state::layout::EXTERNAL_OPERATIONS)
            .join(crate::state::instances::manifest::id_key("other"))
            .join("operations");
        tokio::fs::create_dir_all(&managed).await.unwrap();
        tokio::fs::create_dir_all(root.path().join(&external))
            .await
            .unwrap();

        for (id, owner, relative, queued, corrupt) in [
            (
                "managed",
                "first",
                PathBuf::from("profiles/first/.axolotl/operations"),
                false,
                false,
            ),
            ("external", "other", external, false, false),
            (
                "pending",
                "first",
                PathBuf::from("profiles/first/.axolotl/operations"),
                true,
                false,
            ),
            (
                "corrupt",
                "first",
                PathBuf::from("profiles/first/.axolotl/operations"),
                false,
                true,
            ),
        ] {
            let kind = "resource_operation_plans";
            let relative = relative.join(format!("{id}.json"));
            let candidate = root.path().join(&relative);
            let hash = crate::state::recovery::record::write(
                &candidate, kind, id, Some(owner), 1,
                json!({"instance_id": owner, "payload": "{}", "queued": queued, "completed": false}),
            ).await.unwrap();
            sqlx::query("INSERT INTO main.operation_publications(kind,id,instance_id,revision,object_path,sha256) VALUES(?,?,?,1,?,?)")
                .bind(kind).bind(id).bind(owner).bind(previous.path().join(&relative).to_string_lossy().as_ref())
                .bind(if corrupt { "bad-hash" } else { &hash }).execute(&pool).await.unwrap();
        }

        rebind_copied_history(&pool, root.path(), root.path())
            .await
            .unwrap();

        for id in ["managed", "external", "pending", "corrupt"] {
            let path: String = sqlx::query_scalar("SELECT object_path FROM main.operation_publications WHERE id=?")
                .bind(id).fetch_one(&pool).await.unwrap();
            let mut connection = pool.acquire().await.unwrap();
            let value =
                read::<Value>(&mut connection, "resource_operation_plans", id)
                    .await;
            if matches!(id, "pending" | "corrupt") {
                assert!(Path::new(&path).starts_with(previous.path()));
                assert!(value.is_err());
            } else {
                assert!(path.starts_with(if id == "managed" {
                    PROFILES_PATH
                } else {
                    SETTINGS_PATH
                }));
                assert!(value.unwrap().is_some());
            }
        }

        let next = tempfile::tempdir().unwrap();
        let relative =
            Path::new("profiles/first/.axolotl/operations/managed.json");
        let next_path = next.path().join(relative);
        let hash: String = sqlx::query_scalar(
            "SELECT sha256 FROM main.operation_publications WHERE id='managed'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        crate::state::recovery::record::copy_exact(
            &root.path().join(relative),
            &next_path,
            &hash,
            "resource_operation_plans",
            "managed",
            Some("first"),
            1,
        )
        .await
        .unwrap();
        move_authority(&pool, root.path(), root.path(), next.path())
            .await
            .unwrap();
        let path: String = sqlx::query_scalar("SELECT object_path FROM main.operation_publications WHERE id='managed'")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(
            resolve_path(&path, root.path(), next.path()).unwrap(),
            next_path
        );
    }

    #[tokio::test]
    async fn completed_history_can_move_and_only_portable_history_can_be_dismissed()
     {
        let (root, pool, _) = removal_fixture().await;
        let plan = json!({"instance_id":"first", "payload":"{}", "queued":false, "completed":true});
        let mut connection = pool.acquire().await.unwrap();
        write(
            &mut connection,
            "resource_operation_plans",
            "history",
            Some(&plan),
        )
        .await
        .unwrap();
        let path: String = sqlx::query_scalar(
            "SELECT object_path FROM operation_publications WHERE id='history'",
        )
        .fetch_one(&mut *connection)
        .await
        .unwrap();
        assert!(path.starts_with(PROFILES_PATH));
        let original = resolve_path(&path, root.path(), root.path()).unwrap();
        assert_eq!(
            read::<Value>(
                &mut connection,
                "resource_operation_plans",
                "history"
            )
            .await
            .unwrap(),
            Some(plan)
        );
        sqlx::query("INSERT INTO operation_publications(kind,id,instance_id,revision,object_path,sha256) VALUES('resource_execution_journals','pending','first',1,?,'missing')")
            .bind(root.path().join("missing.json").to_string_lossy().as_ref()).execute(&mut *connection).await.unwrap();
        drop(connection);
        tokio::fs::remove_file(&original).await.unwrap();
        assert!(
            review_unavailable_history(&pool, &[])
                .await
                .unwrap()
                .dismissible
                .is_empty()
        );
        let previous =
            PathBuf::from(format!("{}.previous", original.display()));
        tokio::fs::remove_file(previous).await.unwrap();
        let report = review_unavailable_history(&pool, &[]).await.unwrap();
        assert_eq!(report.unavailable, 2);
        assert_eq!(report.dismissible.len(), 1);
        let report = review_unavailable_history(&pool, &report.dismissible)
            .await
            .unwrap();
        assert_eq!(report.dismissed, 1);
        assert_eq!(report.unavailable, 1);
        let kept: bool = sqlx::query_scalar(
            "SELECT NOT deleted FROM operation_publications WHERE id='pending'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(kept);
        pool.close().await;
    }

    #[cfg(not(feature = "tauri"))]
    #[tokio::test]
    async fn directory_move_reads_portable_history_at_the_source_until_commit()
    {
        use crate::state::{DirectoryInfo, Settings, persistence::Persistence};
        use crate::util::fetch::IoSemaphore;

        let source = tempfile::tempdir().unwrap();
        let destination = tempfile::tempdir().unwrap();
        let profile = source.path().join("profiles/first");
        tokio::fs::create_dir_all(&profile).await.unwrap();
        let pool = super::super::databases::open(source.path()).await.unwrap();
        let handle = super::super::Handle::with_persistence(
            pool.clone(),
            &Persistence::new(source.path()),
        );
        let plan = json!({"instance_id":"first", "payload":"{}", "queued":false, "completed":true});
        let kind = "resource_operation_plans";
        let mut connection = pool.acquire().await.unwrap();
        sqlx::query("INSERT INTO instances.instances(id,path,name,install_stage,launcher_feature_version,created,modified) VALUES ('first','first','First','installed','none',1,1)")
            .execute(&mut *connection).await.unwrap();
        write(&mut connection, kind, "history", Some(&plan))
            .await
            .unwrap();
        let portable: String = sqlx::query_scalar(
            "SELECT object_path FROM main.operation_publications WHERE kind=? AND id='history'",
        ).bind(kind).fetch_one(&mut *connection).await.unwrap();
        assert!(portable.starts_with(PROFILES_PATH));
        let old_file =
            resolve_path(&portable, source.path(), source.path()).unwrap();
        let new_file =
            resolve_path(&portable, source.path(), destination.path()).unwrap();
        let legacy =
            tokio::fs::canonicalize(profile.join(".axolotl/operations"))
                .await
                .unwrap()
                .join("legacy.json");
        let legacy_hash = crate::state::recovery::record::write(
            &legacy,
            kind,
            "legacy",
            Some("first"),
            1,
            plan.clone(),
        )
        .await
        .unwrap();
        sqlx::query("INSERT INTO main.operation_publications(kind,id,instance_id,revision,object_path,sha256) VALUES(?,'legacy','first',1,?,?)")
            .bind(kind).bind(legacy.to_string_lossy().as_ref()).bind(legacy_hash)
            .execute(&mut *connection).await.unwrap();
        let pending_kind = "resource_execution_journals";
        write(
            &mut connection,
            pending_kind,
            "pending",
            Some(&json!({"instance_id":"first", "payload":"{}"})),
        )
        .await
        .unwrap();
        drop(connection);

        let mut settings = Settings::get(&handle).await.unwrap();
        settings.prev_custom_dir =
            Some(source.path().to_string_lossy().into_owned());
        settings.custom_dir =
            Some(destination.path().to_string_lossy().into_owned());
        settings.update_launcher_directory(&handle).await.unwrap();
        assert!(
            ensure_directory_move_supported(&pool, source.path())
                .await
                .unwrap_err()
                .to_string()
                .contains("Complete pending file recovery")
        );
        let mut connection = pool.acquire().await.unwrap();
        write::<Value>(&mut connection, pending_kind, "pending", None)
            .await
            .unwrap();
        drop(connection);

        assert!(
            move_authority(
                &pool,
                source.path(),
                source.path(),
                destination.path()
            )
            .await
            .is_err()
        );
        assert!(old_file.is_file());
        tokio::fs::create_dir_all(new_file.parent().unwrap())
            .await
            .unwrap();
        tokio::fs::write(
            &new_file,
            b"partial destination from an interrupted attempt",
        )
        .await
        .unwrap();
        crate::EventState::init().await.unwrap();
        DirectoryInfo::move_launcher_directory_at(
            &mut settings,
            &handle,
            &pool,
            &IoSemaphore(tokio::sync::Semaphore::new(4)),
            source.path().to_path_buf(),
        )
        .await
        .unwrap();

        let persisted = Settings::get(&handle).await.unwrap();
        assert_eq!(persisted.prev_custom_dir, settings.custom_dir);
        assert!(new_file.is_file());
        assert!(!old_file.exists());
        assert!(!legacy.exists());
        let mut connection = pool.acquire().await.unwrap();
        for key in ["history", "legacy"] {
            assert_eq!(
                read::<Value>(&mut connection, kind, key).await.unwrap(),
                Some(plan.clone())
            );
        }
        drop(connection);
        pool.close().await;
    }

    #[tokio::test]
    async fn removal_preserves_exact_generations_and_routes_later_writes_outside_profile()
     {
        let (root, pool, profile) = removal_fixture().await;
        let active = removal_record(&pool, "active", "first", false).await;
        let dismissed = removal_record(&pool, "dismissed", "first", true).await;
        let foreign = removal_record(&pool, "foreign", "other", false).await;
        tokio::fs::write(&dismissed.4, b"broken original")
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO main.operation_opaque(kind) VALUES('example')",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert!(
            Path::new(&active.4)
                .starts_with(tokio::fs::canonicalize(&profile).await.unwrap())
        );

        preserve_instance_before_removal(&pool, "first", &profile)
            .await
            .unwrap();
        let selected =
            removal_records(&mut *pool.acquire().await.unwrap(), "first")
                .await
                .unwrap();
        for before in [&active, &dismissed] {
            let after =
                selected.iter().find(|record| record.1 == before.1).unwrap();
            assert_eq!(
                (&after.0, &after.1, &after.2, after.3, &after.5),
                (&before.0, &before.1, &before.2, before.3, &before.5)
            );
            assert!(
                Path::new(&after.4).starts_with(
                    tokio::fs::canonicalize(
                        root.path()
                            .join(crate::state::layout::EXTERNAL_OPERATIONS)
                    )
                    .await
                    .unwrap()
                )
            );
            assert_eq!(
                crate::state::recovery::record::read(
                    Path::new(&after.4),
                    &after.5,
                    &after.0,
                    &after.1,
                    after.2.as_deref(),
                    after.3
                )
                .await
                .unwrap()["future"]["retain"],
                true
            );
        }
        assert_eq!(
            removal_records(&mut *pool.acquire().await.unwrap(), "other")
                .await
                .unwrap(),
            vec![foreign]
        );
        assert_eq!(
            tokio::fs::read(&dismissed.4).await.unwrap(),
            b"broken original"
        );
        // A retry after a failed filesystem deletion does not repoint a record
        // into the still-existing profile or rewrite an already selected copy.
        preserve_instance_before_removal(&pool, "first", &profile)
            .await
            .unwrap();
        assert_eq!(
            removal_records(&mut *pool.acquire().await.unwrap(), "first")
                .await
                .unwrap(),
            selected
        );
        sqlx::query("DELETE FROM main.operation_opaque WHERE kind='example'")
            .execute(&pool)
            .await
            .unwrap();
        let later = removal_record(&pool, "later", "first", false).await;
        assert!(
            !Path::new(&later.4)
                .starts_with(tokio::fs::canonicalize(&profile).await.unwrap())
        );
        tokio::fs::remove_dir_all(&profile).await.unwrap();
        for row in selected.into_iter().chain([later]) {
            assert!(
                crate::state::recovery::record::read(
                    Path::new(&row.4),
                    &row.5,
                    &row.0,
                    &row.1,
                    row.2.as_deref(),
                    row.3
                )
                .await
                .is_ok()
            );
        }
        pool.close().await;
    }

    #[tokio::test]
    async fn removal_rejects_a_changed_generation_without_overwriting_its_new_decision()
     {
        let (_root, pool, profile) = removal_fixture().await;
        removal_record(&pool, "active", "first", false).await;
        let result = preserve_instance_before_removal_with_hook(&pool, "first", &profile, || async {
            tokio::time::timeout(std::time::Duration::from_secs(2), async {
                let mut tx = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
                write_imported(&mut tx, "example", "active", Some(&json!({"instance_id":"first","future":"new generation"}))).await.unwrap();
                tx.commit().await.unwrap();
            }).await.expect("record copying must release the sole connection and core writer");
        }).await;
        assert!(result.is_err());
        assert!(profile.is_dir());
        let row = removal_records(&mut *pool.acquire().await.unwrap(), "first")
            .await
            .unwrap()
            .pop()
            .unwrap();
        assert_eq!(row.3, 2);
        assert_eq!(
            crate::state::recovery::record::read(
                Path::new(&row.4),
                &row.5,
                &row.0,
                &row.1,
                row.2.as_deref(),
                row.3
            )
            .await
            .unwrap()["future"],
            "new generation"
        );
        preserve_instance_before_removal(&pool, "first", &profile)
            .await
            .unwrap();
        pool.close().await;
    }

    #[tokio::test]
    async fn removal_refuses_unrecoverable_or_future_envelopes_without_deleting_sources()
     {
        for future in [false, true] {
            let (_root, pool, profile) = removal_fixture().await;
            let row = removal_record(&pool, "active", "first", false).await;
            if future {
                let mut envelope: Value = serde_json::from_slice(
                    &tokio::fs::read(&row.4).await.unwrap(),
                )
                .unwrap();
                envelope["schema_version"] = json!(99);
                let bytes = serde_json::to_vec(&envelope).unwrap();
                tokio::fs::write(&row.4, &bytes).await.unwrap();
                sqlx::query("UPDATE main.operation_publications SET sha256=? WHERE id='active'").bind(crate::state::recovery::record::digest(&bytes)).execute(&pool).await.unwrap();
            } else {
                tokio::fs::write(&row.4, b"broken primary").await.unwrap();
                tokio::fs::write(
                    format!("{}.previous", row.4),
                    b"broken fallback",
                )
                .await
                .unwrap();
            }
            assert!(
                preserve_instance_before_removal(&pool, "first", &profile)
                    .await
                    .is_err()
            );
            assert!(profile.is_dir());
            assert!(Path::new(&row.4).is_file());
            let after =
                removal_records(&mut *pool.acquire().await.unwrap(), "first")
                    .await
                    .unwrap()
                    .pop()
                    .unwrap();
            assert_eq!(after.4, row.4);
            assert_eq!(after.3, row.3);
            pool.close().await;
        }
    }

    #[test]
    fn clearing_known_optional_recovery_data_preserves_only_extensions() {
        let previous = json!({"rollback":{"content":{"files":["old"]},"future":{"retain":true}}});
        let known = json!({"rollback":{"content":{"files":["old"]}}});
        let mut incoming = json!({"rollback":{}});
        retain_extensions(&previous, &known, &mut incoming);
        assert!(incoming["rollback"].get("content").is_none());
        assert_eq!(incoming["rollback"]["future"], json!({"retain":true}));
    }
    async fn fixture() -> (tempfile::TempDir, sqlx::SqlitePool) {
        let root = tempfile::tempdir().unwrap();
        tokio::fs::create_dir(root.path().join("data"))
            .await
            .unwrap();
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(2)
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(root.path().join("data/system.db"))
                    .create_if_missing(true),
            )
            .await
            .unwrap();
        install(&mut *pool.acquire().await.unwrap()).await.unwrap();
        (root, pool)
    }

    async fn backup_record(
        pool: &sqlx::SqlitePool,
        key: &str,
        path: &Path,
    ) -> String {
        let hash = crate::state::recovery::record::write(
            path,
            "$legacy",
            key,
            None,
            1,
            json!({"key":key,"future":{"retained":true}}),
        )
        .await
        .unwrap();
        sqlx::query("INSERT INTO main.operation_publications(kind,id,revision,object_path,sha256) VALUES('$legacy',?,1,?,?)")
            .bind(key).bind(path.to_string_lossy().as_ref()).bind(&hash)
            .execute(pool).await.unwrap();
        hash
    }

    fn backed_up_record(staging: &Path, path: &Path) -> PathBuf {
        staging
            .join("operation-records")
            .join(crate::state::recovery::record::digest(
                path.to_string_lossy().as_bytes(),
            ))
            .join(path.file_name().unwrap())
    }

    #[tokio::test]
    async fn backup_scans_each_parent_once_and_preserves_exact_generations() {
        let (root, pool) = fixture().await;
        let parents =
            [root.path().join("operations"), root.path().join("other")];
        for parent in &parents {
            tokio::fs::create_dir(parent).await.unwrap();
        }
        let mut records = Vec::new();
        for index in 0..26 {
            let key = format!("record-{index:02}");
            let path =
                parents[usize::from(index >= 24)].join(format!("{key}.json"));
            let hash = backup_record(&pool, &key, &path).await;
            records.push((key, path, hash));
        }
        // An unknown attachment and an overlapping prefix must survive without
        // making the backup interpret a damaged or future record format.
        let extension = parents[0].join("record-00-extension.bin");
        tokio::fs::write(&extension, b"opaque extension")
            .await
            .unwrap();
        tokio::fs::write(parents[0].join("record-00.writer.lock"), b"lock")
            .await
            .unwrap();
        tokio::fs::create_dir(parents[0].join("record-00-directory"))
            .await
            .unwrap();
        tokio::fs::write(&records[0].1, b"damaged original")
            .await
            .unwrap();
        tokio::fs::remove_file(&records[1].1).await.unwrap();
        sqlx::query("INSERT INTO main.operation_publications(kind,id,revision,object_path,sha256,deleted) VALUES('$legacy','deleted',2,?,'retained',1)")
            .bind(root.path().join("missing/deleted.json").to_string_lossy().as_ref())
            .execute(&pool).await.unwrap();
        pool.close().await;

        let staging = root.path().join("backup");
        let mut scanned = Vec::new();
        backup_with_directory_hook(
            &root.path().join("data/system.db"),
            &staging,
            root.path(),
            |parent| scanned.push(parent.to_owned()),
        )
        .await
        .unwrap();
        let mut expected = parents.to_vec();
        expected.sort();
        assert_eq!(scanned, expected);
        for (key, path, hash) in &records {
            let saved = backed_up_record(&staging, path);
            let payload = crate::state::recovery::record::read(
                &saved, hash, "$legacy", key, None, 1,
            )
            .await
            .unwrap();
            assert_eq!(payload, json!({"key":key,"future":{"retained":true}}));
        }
        let saved = backed_up_record(&staging, &records[0].1);
        assert_eq!(tokio::fs::read(&saved).await.unwrap(), b"damaged original");
        let folder = saved.parent().unwrap();
        assert_eq!(
            tokio::fs::read(folder.join("record-00-extension.bin"))
                .await
                .unwrap(),
            b"opaque extension"
        );
        assert!(!folder.join("record-00.writer.lock").exists());
        assert!(!folder.join("record-00-directory").exists());
        assert!(!backed_up_record(&staging, &records[1].1).exists());
        let inventory: Value = serde_json::from_slice(
            &tokio::fs::read(staging.join("operation-records/references.json"))
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(inventory.as_array().unwrap().len(), 27);
        let deleted = inventory
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row[1] == "deleted")
            .unwrap();
        assert_eq!(deleted[6], true);
        for (key, path, hash) in &records {
            let row = inventory
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row[1] == *key)
                .unwrap();
            assert_eq!(row[4], path.to_string_lossy().as_ref());
            assert_eq!(row[5], *hash);
        }
    }

    #[tokio::test]
    async fn backup_rejects_missing_selected_generation_without_publishing_inventory()
     {
        let (root, pool) = fixture().await;
        let parent = root.path().join("operations");
        tokio::fs::create_dir(&parent).await.unwrap();
        let path = parent.join("selected.json");
        backup_record(&pool, "selected", &path).await;
        tokio::fs::remove_file(&path).await.unwrap();
        tokio::fs::remove_file(parent.join("selected.json.previous"))
            .await
            .unwrap();
        pool.close().await;
        let staging = root.path().join("backup");
        let error =
            backup(&root.path().join("data/system.db"), &staging, root.path())
                .await
                .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Selected operation envelope disappeared")
        );
        assert!(!staging.join("operation-records/references.json").exists());
        assert!(parent.join("selected-0.part").is_file());
    }

    #[tokio::test]
    async fn immutable_payload_is_invisible_until_its_core_decision_commits() {
        let (_root, pool) = fixture().await;
        {
            let mut tx = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
            write(&mut tx, "example", "one", Some(&json!({"count":1})))
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
        let mut tx = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        write(&mut tx, "example", "one", Some(&json!({"count":2})))
            .await
            .unwrap();
        assert_eq!(
            read::<Value>(
                &mut *pool.acquire().await.unwrap(),
                "example",
                "one"
            )
            .await
            .unwrap()
            .unwrap()["count"],
            1
        );
        tx.rollback().await.unwrap();
        assert_eq!(
            read::<Value>(
                &mut *pool.acquire().await.unwrap(),
                "example",
                "one"
            )
            .await
            .unwrap()
            .unwrap()["count"],
            1
        );
    }
    #[tokio::test]
    async fn failed_record_is_local_and_cannot_be_consumed_as_an_empty_collection()
     {
        let (_root, pool) = fixture().await;
        let mut connection = pool.acquire().await.unwrap();
        write(&mut connection, "example", "bad", Some(&json!({"count":1})))
            .await
            .unwrap();
        write(
            &mut connection,
            "example",
            "good",
            Some(&json!({"count":2})),
        )
        .await
        .unwrap();
        let path:String=sqlx::query_scalar("SELECT object_path FROM main.operation_publications WHERE id='bad'").fetch_one(&mut *connection).await.unwrap();
        tokio::fs::write(&path, b"broken original").await.unwrap();
        tokio::fs::write(format!("{path}.previous"), b"broken backup")
            .await
            .unwrap();
        assert_eq!(
            all::<Value>(&mut connection, "example")
                .await
                .unwrap()
                .len(),
            1
        );
        assert!(
            strict_all::<Value>(&mut connection, "example")
                .await
                .is_err()
        );
        assert!(
            write::<Value>(&mut connection, "example", "bad", None)
                .await
                .is_err()
        );
        assert_eq!(tokio::fs::read(path).await.unwrap(), b"broken original");
        assert_eq!(
            read::<Value>(&mut connection, "example", "good")
                .await
                .unwrap()
                .unwrap()["count"],
            2
        );
    }
    #[tokio::test]
    async fn future_payload_is_preserved_without_replay_or_deletion() {
        let (_root, pool) = fixture().await;
        let mut connection = pool.acquire().await.unwrap();
        write_imported(
            &mut connection,
            "example",
            "future",
            Some(&json!({"payload":"{\"schema_version\":2,\"future\":true}"})),
        )
        .await
        .unwrap();
        assert!(
            read::<Value>(&mut connection, "example", "future")
                .await
                .is_err()
        );
        assert!(
            write::<Value>(&mut connection, "example", "future", None)
                .await
                .is_err()
        );
        let deleted: bool = sqlx::query_scalar(
            "SELECT deleted FROM main.operation_publications WHERE id='future'",
        )
        .fetch_one(&mut *connection)
        .await
        .unwrap();
        assert!(!deleted);
    }
    #[tokio::test]
    async fn external_instance_journal_never_creates_a_file_in_the_external_root()
     {
        let (root, pool) = fixture().await;
        let external = tempfile::tempdir().unwrap();
        let mut connection = pool.acquire().await.unwrap();
        connection
            .execute("ATTACH DATABASE ':memory:' AS instances")
            .await
            .unwrap();
        connection.execute("CREATE TABLE instances.instances(id TEXT,path TEXT,symlink_target TEXT,game_dir_override TEXT,linked_dot_minecraft TEXT)").await.unwrap();
        sqlx::query("INSERT INTO instances.instances VALUES('external','external',NULL,?,NULL)").bind(external.path().to_string_lossy().into_owned()).execute(&mut *connection).await.unwrap();
        write(
            &mut connection,
            "content_file_operations",
            "external",
            Some(&json!({"payload":"{}","committed":false})),
        )
        .await
        .unwrap();
        let path:String=sqlx::query_scalar("SELECT object_path FROM main.operation_publications WHERE id='external'").fetch_one(&mut *connection).await.unwrap();
        assert!(
            Path::new(&path).starts_with(
                tokio::fs::canonicalize(root.path())
                    .await
                    .unwrap()
                    .join(crate::state::layout::EXTERNAL_OPERATIONS)
            )
        );
        assert!(!external.path().join(".axolotl").exists());
    }
}

fn ensure_portable_history(
    path: &str,
    kind: &str,
    value: &Value,
) -> crate::Result<()> {
    if (path.starts_with(SETTINGS_PATH) || path.starts_with(PROFILES_PATH))
        && !portable_history(kind, value)
    {
        return Err(invalid(
            "Portable operation publication has pending file work",
        ));
    }
    Ok(())
}

fn portable_history(kind: &str, value: &Value) -> bool {
    match kind {
        "resource_entry_graphs" => true,
        "install_jobs" => {
            !has_file_obligation(kind, value)
                && (value["status"] == "succeeded"
                    || value["dismissed"].as_bool() == Some(true))
        }
        "resource_operation_plans" => {
            value["queued"].as_bool() == Some(false)
                || value["completed"].as_bool() == Some(true)
        }
        _ => false,
    }
}

#[derive(Serialize)]
pub struct RecoveryHistoryReport {
    pub unavailable: usize,
    pub dismissible: Vec<String>,
    pub dismissed: usize,
}

pub(crate) async fn review_unavailable_history(
    pool: &sqlx::SqlitePool,
    approved: &[String],
) -> crate::Result<RecoveryHistoryReport> {
    let mut report = RecoveryHistoryReport {
        unavailable: 0,
        dismissible: Vec::new(),
        dismissed: 0,
    };
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(report);
    }
    let mut records = sqlx::query_as::<_, SelectedRecord>(
        "SELECT id AS key,kind,instance_id,revision,object_path,sha256,
         EXISTS(SELECT 1 FROM main.operation_opaque opaque WHERE opaque.kind=publication.kind) AS opaque
         FROM main.operation_publications publication WHERE deleted=0 ORDER BY kind,id",
    ).fetch_all(&mut *connection).await?;
    resolve_selection(&mut connection, &mut records).await?;
    drop(connection);
    let approved = approved.iter().collect::<std::collections::HashSet<_>>();
    for record in records {
        let Err(error) = record.decode::<Value>().await else {
            continue;
        };
        let missing = if missing_record(&error)
            && let Some(path) = record.resolved_path.as_ref()
        {
            matches!(tokio::fs::symlink_metadata(path).await, Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        } else {
            false
        };
        let portable = record.object_path.starts_with(SETTINGS_PATH)
            || record.object_path.starts_with(PROFILES_PATH);
        if portable
            && missing
            && !record.opaque
            && matches!(
                record.kind.as_str(),
                "install_jobs"
                    | "resource_operation_plans"
                    | "resource_entry_graphs"
            )
        {
            let identity = serde_json::to_vec(&(
                &record.kind,
                &record.key,
                record.revision,
                &record.object_path,
                &record.sha256,
            ))?;
            let token = crate::state::recovery::record::digest(&identity);
            if approved.contains(&token) {
                let updated = sqlx::query("UPDATE main.operation_publications SET deleted=1, revision=revision+1
                    WHERE kind=? AND id=? AND revision=? AND object_path=? AND sha256=? AND deleted=0
                      AND NOT EXISTS(SELECT 1 FROM main.operation_opaque WHERE kind=?)")
                    .bind(&record.kind).bind(&record.key).bind(record.revision).bind(&record.object_path)
                    .bind(&record.sha256).bind(&record.kind).execute(pool).await?;
                report.dismissed += updated.rows_affected() as usize;
                continue;
            }
            report.dismissible.push(token);
        }
        report.unavailable += 1;
    }
    Ok(report)
}

fn has_file_obligation(kind: &str, value: &Value) -> bool {
    match kind {
        "content_file_operations"
        | "resource_legacy_rollback_journals"
        | "resource_execution_journals" => true,
        "install_jobs" => {
            let pending = !matches!(
                value["status"].as_str(),
                Some("succeeded" | "failed" | "interrupted" | "canceled")
            );
            let state = value["state"]
                .as_str()
                .and_then(|state| serde_json::from_str::<Value>(state).ok());
            pending
                || state.is_none_or(|state| {
                    !state["rollback"]["content"].is_null()
                        || (!state["rollback"].is_null()
                            && !state["rollback_error"].is_null())
                })
        }
        "resource_history_cleanup_plans" => value["payload"]
            .as_str()
            .and_then(|payload| serde_json::from_str::<Value>(payload).ok())
            .is_none_or(|payload| {
                payload["moves"]
                    .as_array()
                    .is_some_and(|moves| !moves.is_empty())
            }),
        _ => false,
    }
}
/// A directory move may not strand a recovery payload with absolute paths.
/// This preflight runs before the first file transfer; retry the move after
/// pending recovery has completed. Old immutable generations remain retained.
pub(crate) async fn ensure_directory_move_supported(
    pool: &sqlx::SqlitePool,
    old_content: &Path,
) -> crate::Result<()> {
    let mut connection = pool.acquire().await?;
    if !active(&mut connection).await? {
        return Ok(());
    }
    let keys: Vec<(String, String)> = sqlx::query_as(
        "SELECT kind,id FROM main.operation_publications WHERE deleted=0",
    )
    .fetch_all(&mut *connection)
    .await?;
    for (kind, key) in keys {
        ensure_known_kind(&kind)?;
        let value: Value =
            read_at(&mut connection, &kind, &key, Some(old_content))
                .await?
                .ok_or_else(|| {
                    invalid("Missing operation record prevents directory move")
                })?;
        if has_file_obligation(&kind, &value) {
            return Err(invalid(
                "Complete pending file recovery before moving the launcher directory",
            ));
        }
    }
    Ok(())
}

fn ensure_known_kind(kind: &str) -> crate::Result<()> {
    if !matches!(
        kind,
        "install_jobs"
            | "resource_operation_plans"
            | "resource_execution_journals"
            | "resource_history_cleanup_plans"
            | "resource_entry_graphs"
            | "content_update_jobs"
            | "content_file_operations"
            | "pending_backup_repository_cleanups"
            | "resource_legacy_rollback_journals"
            | "$legacy"
    ) {
        return Err(invalid(
            "Future operation kind preserved; reference cleanup is paused",
        ));
    }
    Ok(())
}
