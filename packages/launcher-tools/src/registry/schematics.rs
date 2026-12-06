// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::{Access, Entry, entry};
use serde_json::json;
pub(super) fn entries() -> Vec<Entry> {
    use Access::*;
    vec![
        entry(
            "schematic_list_files",
            "List supported schematic files in an ordinary instance schematics directory; no external path traversal. Paginated. Returns operation_id.",
            Controlled,
            true,
            true,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "offset": {"type": "integer", "minimum": 0, "maximum": 4294967295_u64}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}),
            &["instance_id"],
        ),
        entry(
            "schematic_open",
            "Open exact hashed instance-relative .schem/.litematic into an isolated in-memory MCP document. No source file changes; native format/size validation applies. Returns operation_id then schematic_id/revision. Handles scoped to control session, 10-minute lifetime.",
            FullAccess,
            false,
            false,
            json!({"instance_id": {"type": "string", "minLength": 1, "maxLength": 256}, "path": {"type": "string", "minLength": 1, "maxLength": 1024, "format": "relative-path"}, "expected_sha256": {"type": "string", "minLength": 1, "maxLength": 64, "format": "sha256"}}),
            &["instance_id", "path", "expected_sha256"],
        ),
        entry(
            "schematic_get",
            "Read a page of current isolated schematic manifest. Region chunk arrays are omitted; source/native session IDs and absolute paths are private.",
            Controlled,
            true,
            true,
            json!({"schematic_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "revision": {"type": "integer", "minimum": 1, "maximum": 4294967295_u64}, "section": {"type": "string", "enum": ["summary", "palette", "materials", "regions"]}, "offset": {"type": "integer", "minimum": 0, "maximum": 4294967295_u64}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}),
            &["schematic_id", "revision", "section"],
        ),
        entry(
            "schematic_get_block",
            "Read block state or bounded volume (at most 1024 blocks) at coordinates inside one schematic region. Not game-world access. Returns operation_id.",
            Controlled,
            true,
            true,
            json!({"schematic_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "revision": {"type": "integer", "minimum": 1, "maximum": 4294967295_u64}, "region_id": {"type": "string", "minLength": 1, "maxLength": 256}, "x": {"type": "integer", "minimum": -30000000, "maximum": 30000000}, "y": {"type": "integer", "minimum": -30000000, "maximum": 30000000}, "z": {"type": "integer", "minimum": -30000000, "maximum": 30000000}}),
            &["schematic_id", "revision", "region_id", "x", "y", "z"],
        ),
        entry(
            "schematic_read_region",
            "Read block state or bounded volume (at most 1024 blocks) at coordinates inside one schematic region. Not game-world access. Returns operation_id.",
            Controlled,
            true,
            true,
            json!({"schematic_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "revision": {"type": "integer", "minimum": 1, "maximum": 4294967295_u64}, "region_id": {"type": "string", "minLength": 1, "maxLength": 256}, "x": {"type": "integer", "minimum": -30000000, "maximum": 30000000}, "y": {"type": "integer", "minimum": -30000000, "maximum": 30000000}, "z": {"type": "integer", "minimum": -30000000, "maximum": 30000000}, "width": {"type": "integer", "minimum": 1, "maximum": 16}, "height": {"type": "integer", "minimum": 1, "maximum": 16}, "depth": {"type": "integer", "minimum": 1, "maximum": 16}}),
            &[
                "schematic_id",
                "revision",
                "region_id",
                "x",
                "y",
                "z",
                "width",
                "height",
                "depth",
            ],
        ),
        entry(
            "schematic_apply_edits",
            "Apply at most 256 native edits in-memory; edits_json is array of {regionId,position:[x,y,z],paletteIndex}; optional target_state_json is {name,properties}. Native validation/transactional edit logic retained. Returns operation_id then replacement handle/revision. Does not save source file.",
            FullAccess,
            false,
            false,
            json!({"schematic_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "revision": {"type": "integer", "minimum": 1, "maximum": 4294967295_u64}, "edits_json": {"type": "string", "minLength": 1, "maxLength": 65536, "format": "ui-text"}, "target_state_json": {"type": "string", "minLength": 1, "maxLength": 8192, "format": "ui-text"}}),
            &["schematic_id", "revision", "edits_json"],
        ),
        entry(
            "schematic_transform",
            "Transform isolated schematic in memory; returns operation_id then replacement handle/revision. Original file is unchanged.",
            FullAccess,
            false,
            false,
            json!({"schematic_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "revision": {"type": "integer", "minimum": 1, "maximum": 4294967295_u64}, "transform": {"type": "string", "enum": ["rotate_clockwise", "rotate_counter_clockwise", "mirror_x", "mirror_z"]}}),
            &["schematic_id", "revision", "transform"],
        ),
        entry(
            "schematic_export",
            "Export isolated schematic into a NEW relative file in an idle managed target. Native Sponge v3/Litematic writer; no overwrite. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({"schematic_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "revision": {"type": "integer", "minimum": 1, "maximum": 4294967295_u64}, "format": {"type": "string", "enum": ["sponge", "litematic"]}, "target_kind": {"type": "string", "enum": ["instance", "server"]}, "target_id": {"type": "string", "minLength": 1, "maxLength": 256}, "path": {"type": "string", "minLength": 1, "maxLength": 1024, "format": "relative-path"}}),
            &[
                "schematic_id",
                "revision",
                "format",
                "target_kind",
                "target_id",
                "path",
            ],
        ),
        entry(
            "schematic_close",
            "Release isolated MCP schematic document. Does not close or save the UI editor document.",
            Controlled,
            false,
            false,
            json!({"schematic_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "revision": {"type": "integer", "minimum": 1, "maximum": 4294967295_u64}}),
            &["schematic_id", "revision"],
        ),
    ]
}
