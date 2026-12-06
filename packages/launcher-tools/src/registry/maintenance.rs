// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::{Access, Entry, entry};
use serde_json::json;
pub(super) fn entries() -> Vec<Entry> {
    use Access::*;
    vec![
        entry(
            "storage_scan",
            "Scan launcher storage through native scanner and return flattened paginated category/node summaries without absolute paths. Cached unless force=true; may write derived scan cache. Returns operation_id.",
            Controlled,
            true,
            true,
            json!({"force": {"type": "boolean"}, "offset": {"type": "integer", "minimum": 0, "maximum": 4294967295_u64}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}),
            &[],
        ),
        entry(
            "storage_clear_cache",
            "Clear rebuildable downloads through native reference-aware cache rules; not instances, recovery data or backups. Full access; refuses active installation/backup jobs. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({}),
            &[],
        ),
        entry(
            "storage_analyze_metadata",
            "Analyze used/unused/unknown native metadata and return session-bound cleanup_id plus group summaries. No selected deletions yet. Returns operation_id.",
            Controlled,
            false,
            false,
            json!({}),
            &[],
        ),
        entry(
            "storage_clean_metadata",
            "Execute selected exact groups from this sessions metadata analysis. Full access; native provenance/reference/active-operation checks retained. Handle expires after 10 minutes and is single-use. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({"cleanup_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "groups": {"type": "array", "items": {"type": "string", "minLength": 1, "maxLength": 256}, "minItems": 1, "maxItems": 32}}),
            &["cleanup_id", "groups"],
        ),
        entry(
            "database_get_info",
            "Read the active shared database set: layout, null channel for shared storage, member names/roles and total bytes including existing SQLite sidecars. Reports the next update channel separately; no rows, credentials or native paths.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
        entry(
            "database_check_integrity",
            "Run read-only SQLite integrity and foreign-key checks inside the store boundary, return counts/status without row contents. Does not repair, run migrations or rewrite checksums. Returns operation_id.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
        entry(
            "database_backup",
            "Create a consistent native snapshot of the current shared storage set, or a version-labeled legacy database backup. Backup contains private data and stays in the native backup directory; only layout, filename, total bytes and timestamp metadata returned. Full access. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({}),
            &[],
        ),
        entry(
            "database_list_backups",
            "List complete shared snapshot bundles and legacy channel backup files with layout, names, recursive byte sizes and timestamps. Excludes staging/incomplete bundles; no native paths or database contents. No arbitrary external directory.",
            Controlled,
            true,
            true,
            json!({"offset": {"type": "integer", "minimum": 0, "maximum": 4294967295_u64}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}),
            &[],
        ),
        entry(
            "database_maintain_backups",
            "Run native snapshot retention maintenance; can delete old database backups. Full access. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({}),
            &[],
        ),
    ]
}
