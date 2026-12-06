// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::{Access, Entry, entry};
use serde_json::json;

pub(super) fn entries() -> Vec<Entry> {
    use Access::*;
    vec![
        entry(
            "skin_list",
            "List active account saved/default skins or owned capes. Cached by default; refresh explicitly retrieves profile. Returns IDs and metadata without texture URLs/credentials. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            Controlled,
            true,
            true,
            json!({"refresh": {"type": "boolean"}, "offset": {"type": "integer", "minimum": 0, "maximum": 4294967295_u64}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}),
            &[],
        ),
        entry(
            "cape_list",
            "List active account saved/default skins or owned capes. Cached by default; refresh explicitly retrieves profile. Returns IDs and metadata without texture URLs/credentials. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            Controlled,
            true,
            true,
            json!({"refresh": {"type": "boolean"}, "offset": {"type": "integer", "minimum": 0, "maximum": 4294967295_u64}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}),
            &[],
        ),
        entry(
            "skin_get_texture",
            "Read existing skin texture by exact texture key as normalized MCP PNG. No caller URL accepted. Active account only. Returns operation_id with image result metadata; use operations_get. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            true,
            true,
            json!({"skin_id": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["skin_id"],
        ),
        entry(
            "skin_import",
            "Import a 64x32/64x64 PNG and equip it for the active Minecraft account. Full access: account mutation. Honors offline/third-party restrictions; no caller URL/credentials. Returns operation_id; online skin selection is flushed before success. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"png_base64": {"type": "string", "minLength": 1, "maxLength": 350000}, "variant": {"type": "string", "enum": ["classic", "slim"]}, "cape_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}}),
            &["png_base64", "variant"],
        ),
        entry(
            "skin_save",
            "Save a custom skin from bounded PNG via native rules. Omitted cape_id means no cape. Full access because replacement can remove old saved texture entry. Returns operation_id; does not automatically equip. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"skin_id": {"type": "string", "minLength": 1, "maxLength": 256}, "png_base64": {"type": "string", "minLength": 1, "maxLength": 350000}, "variant": {"type": "string", "enum": ["classic", "slim"]}, "cape_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}, "replace_texture": {"type": "boolean"}}),
            &["skin_id", "png_base64", "variant", "replace_texture"],
        ),
        entry(
            "skin_equip",
            "Equip/remove one existing skin selected by exact texture key for the active account. Full access. Uses native pending-change/profile rules. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"skin_id": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["skin_id"],
        ),
        entry(
            "skin_delete",
            "Equip/remove one existing skin selected by exact texture key for the active account. Full access. Uses native pending-change/profile rules. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"skin_id": {"type": "string", "minLength": 1, "maxLength": 256}}),
            &["skin_id"],
        ),
        entry(
            "skin_unequip",
            "Reset active account skin to default and unequip cape using native rules; flush queued online skin change. Full access. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({}),
            &[],
        ),
        entry(
            "skin_set_order",
            "Set native saved custom skin ordering from exact active-account keys. Full access. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"skin_ids": {"type": "array", "items": {"type": "string", "minLength": 1, "maxLength": 256}, "minItems": 1, "maxItems": 100}}),
            &["skin_ids"],
        ),
        entry(
            "cape_equip",
            "Equip an owned cape or unequip active cape for selected online Minecraft profile, through native Mojang API. Full access. No credential export; offline and third-party accounts rejected. Flushes prior pending skin changes. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({"cape_id": {"type": "string", "minLength": 1, "maxLength": 256, "format": "uuid"}}),
            &["cape_id"],
        ),
        entry(
            "cape_unequip",
            "Equip an owned cape or unequip active cape for selected online Minecraft profile, through native Mojang API. Full access. No credential export; offline and third-party accounts rejected. Flushes prior pending skin changes. Returns operation_id. Deferred: poll operations_get. Admitted work continues after session end.",
            FullAccess,
            false,
            false,
            json!({}),
            &[],
        ),
    ]
}
