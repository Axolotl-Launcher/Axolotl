// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use sqlx::{QueryBuilder, Row, Sqlite, SqlitePool};

use crate::api::instance::BackupSnapshot;

pub(crate) async fn snapshots(
    pool: &SqlitePool,
    instance_id: Option<&str>,
) -> crate::Result<Vec<BackupSnapshot>> {
    let mut query = QueryBuilder::<Sqlite>::new(
        "SELECT id, instance_id, instance_name, created_at, file_count,
                symlink_count, logical_size, added_size
         FROM backup_snapshots",
    );
    if let Some(instance_id) = instance_id {
        query.push(" WHERE instance_id = ").push_bind(instance_id);
    }
    let rows = query
        .push(" ORDER BY created_at DESC, id DESC")
        .build()
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| BackupSnapshot {
            id: row.get("id"),
            instance_id: row.get("instance_id"),
            instance_name: row.get("instance_name"),
            created_at: row.get("created_at"),
            file_count: row.get::<i64, _>("file_count").max(0) as u64,
            symlink_count: row.get::<i64, _>("symlink_count").max(0) as u64,
            logical_size: row.get::<i64, _>("logical_size").max(0) as u64,
            added_size: row.get::<i64, _>("added_size").max(0) as u64,
        })
        .collect())
}

pub(crate) async fn snapshot_metadata(
    pool: &SqlitePool,
    snapshot_id: &str,
) -> crate::Result<Option<(String, u64)>> {
    let row: Option<(String, i64)> = sqlx::query_as(
        "SELECT instance_id, logical_size FROM backup_snapshots WHERE id = ?",
    )
    .bind(snapshot_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(instance_id, size)| (instance_id, size.max(0) as u64)))
}

#[derive(sqlx::FromRow)]
pub(crate) struct SnapshotEntry {
    pub(crate) path: String,
    pub(crate) kind: String,
    pub(crate) object_hash: Option<String>,
    pub(crate) size: i64,
    pub(crate) unix_mode: Option<i64>,
    pub(crate) link_target: Option<String>,
    pub(crate) link_is_directory: Option<bool>,
}

pub(crate) async fn snapshot_entries(
    pool: &SqlitePool,
    snapshot_id: &str,
) -> crate::Result<Vec<SnapshotEntry>> {
    Ok(sqlx::query_as(
        "SELECT path, kind, object_hash, size, unix_mode, link_target,
                link_is_directory
         FROM snapshot_entries WHERE snapshot_id = ? ORDER BY length(path), path",
    )
    .bind(snapshot_id)
    .fetch_all(pool)
    .await?)
}

pub(crate) async fn forget_instance_configuration(
    pool: &SqlitePool,
    instance_id: &str,
) -> crate::Result<()> {
    sqlx::query("DELETE FROM instance_backup_configs WHERE instance_id = ?")
        .bind(instance_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub(crate) async fn clear_pending_instance_deletion(
    pool: &SqlitePool,
    instance_id: &str,
) -> crate::Result<()> {
    sqlx::query("DELETE FROM pending_instance_deletions WHERE instance_id = ?")
        .bind(instance_id)
        .execute(pool)
        .await?;
    Ok(())
}
