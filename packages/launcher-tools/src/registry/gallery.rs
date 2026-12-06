// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::{Access, Entry, entry};
use serde_json::json;

pub(super) fn entries() -> Vec<Entry> {
    use Access::*;
    vec![
        entry(
            "screenshot_list",
            "List game screenshots, optionally one instance/album. Includes stable IDs and source keys, no image bytes. Inaccessible instances reported when scanning all.",
            Controlled,
            true,
            true,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "group_id": {"type": "string", "minLength": 1, "maxLength": 256}, "offset": {"type": "integer", "minimum": 0, "maximum": 4294967295_u64}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}),
            &[],
        ),
        entry(
            "screenshot_get",
            "Read/downscale one game screenshot as MCP PNG image with source SHA-256. Bounds decode/input/output sizes. No arbitrary path. Requires full access because image may contain private data.",
            FullAccess,
            true,
            true,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "file_name": {"type": "string", "minLength": 1, "maxLength": 255, "format": "image-filename"}, "max_dimension": {"type": "integer", "minimum": 64, "maximum": 2048}}),
            &["instance_id", "file_name"],
        ),
        entry(
            "screenshot_save_edit",
            "Save bounded PNG edit through native screenshot flow, checking exact source hash first. create_copy preserves original; replace_edit follows native edit-chain rules. Full access. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "file_name": {"type": "string", "minLength": 1, "maxLength": 255, "format": "image-filename"}, "png_base64": {"type": "string", "minLength": 1, "maxLength": 2800000}, "mode": {"type": "string", "enum": ["create_copy", "replace_edit"]}, "expected_sha256": {"type": "string", "minLength": 1, "maxLength": 64, "format": "sha256"}}),
            &[
                "instance_id",
                "file_name",
                "png_base64",
                "mode",
                "expected_sha256",
            ],
        ),
        entry(
            "screenshot_delete",
            "Permanently delete selected game screenshots using native rules. Full access. Returns operation_id. Source selected by exact instance/file names. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "file_names": {"type": "array", "items": {"type": "string", "minLength": 1, "maxLength": 255, "format": "image-filename"}, "minItems": 1, "maxItems": 100}}),
            &["instance_id", "file_names"],
        ),
        entry(
            "screenshot_move",
            "Move selected game screenshots to another ordinary instance. Full access. Returns operation_id. Source selected by exact instance/file names. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "file_names": {"type": "array", "items": {"type": "string", "minLength": 1, "maxLength": 255, "format": "image-filename"}, "minItems": 1, "maxItems": 100}, "target_instance_id": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["instance_id", "file_names", "target_instance_id"],
        ),
        entry(
            "screenshot_export",
            "Export selected game screenshots to a NEW ZIP in a managed target directory; no overwrite. Full access. Returns operation_id. Source selected by exact instance/file names. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "file_names": {"type": "array", "items": {"type": "string", "minLength": 1, "maxLength": 255, "format": "image-filename"}, "minItems": 1, "maxItems": 100}, "target_kind": {"type": "string", "enum": ["instance", "server"]}, "target_id": {"type": "string", "minLength": 1, "maxLength": 256}, "path": {"type": "string", "minLength": 1, "maxLength": 1024, "format": "relative-path"}}),
            &[
                "instance_id",
                "file_names",
                "target_kind",
                "target_id",
                "path",
            ],
        ),
        entry(
            "screenshot_group_list",
            "List game screenshot albums and stable IDs.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
        entry(
            "screenshot_group_create",
            "Manage one game screenshot album. Deleting album leaves image files intact but requires full access. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            Controlled,
            false,
            false,
            json!({"name": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["name"],
        ),
        entry(
            "screenshot_group_rename",
            "Manage one game screenshot album. Deleting album leaves image files intact but requires full access. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            Controlled,
            false,
            false,
            json!({"group_id": {"type": "string", "minLength": 1, "maxLength": 256}, "name": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["group_id", "name"],
        ),
        entry(
            "screenshot_group_delete",
            "Manage one game screenshot album. Deleting album leaves image files intact but requires full access. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"group_id": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["group_id"],
        ),
        entry(
            "screenshot_set_group",
            "Set selected screenshot memberships to one album; omit group_id to clear memberships. Does not move/delete image files. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            Controlled,
            false,
            false,
            json!({"screenshot_ids": {"type": "array", "items": {"type": "string", "minLength": 1, "maxLength": 256}, "minItems": 1, "maxItems": 100}, "group_id": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["screenshot_ids"],
        ),
    ]
}
