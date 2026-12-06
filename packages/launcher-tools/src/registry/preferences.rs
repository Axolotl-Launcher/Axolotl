// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::{Access, Entry, entry};
use serde_json::json;
pub(super) fn entries() -> Vec<Entry> {
    use Access::*;
    vec![
        entry(
            "settings_get",
            "Read whitelisted public global settings; omit fields for all public fields. Credentials, environment, hooks, raw JVM arguments, data migration and internal consent/update markers excluded. Use settings_get_schema for allowed fields.",
            Controlled,
            true,
            true,
            json!({"fields": {"type": "array", "items": {"type": "string", "minLength": 1, "maxLength": 256}, "minItems": 1, "maxItems": 100}}),
            &[],
        ),
        entry(
            "settings_get_schema",
            "Describe supported settings fields, current JSON types and edit rules. No secret values. Patches use current native validation and preserve untouched fields.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
        entry(
            "settings_patch",
            "Merge an explicit JSON object of whitelisted settings through native patch validation and settings event. Full access. No raw hooks/env/arguments, credential fields, internal state or data directory mutation. UI-owned presentation effects may apply on refresh/restart. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({"patch_json": {"type": "string", "minLength": 1, "maxLength": 65536, "format": "ui-text"}}),
            &["patch_json"],
        ),
        entry(
            "privacy_get",
            "Read telemetry/Discord RPC consent state using native privacy API.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
        entry(
            "privacy_set",
            "Set user-requested telemetry and Discord RPC preferences through native privacy methods; preserves existing consent version. Full access. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({"telemetry": {"type": "boolean"}, "discord_rpc": {"type": "boolean"}}),
            &["telemetry", "discord_rpc"],
        ),
        entry(
            "proxy_get",
            "Read proxy mode and credential-presence flags only. Does not expose proxy URL, username or password.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
        entry(
            "proxy_set",
            "Set native proxy mode/address. Custom URL may not include embedded username/password, query or fragment. preserve_credentials explicitly retains existing saved credentials; false clears them. Does not read/export credentials. Full access. Returns operation_id.",
            FullAccess,
            false,
            false,
            json!({"mode": {"type": "string", "enum": ["none", "system", "custom"]}, "url": {"type": "string", "minLength": 1, "maxLength": 2048}, "preserve_credentials": {"type": "boolean"}}),
            &["mode", "preserve_credentials"],
        ),
        entry(
            "proxy_test",
            "Test currently configured proxy against fixed native authentication endpoints. No caller URL or password accepted. Returns operation_id with sanitized status/latency.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
        entry(
            "network_test",
            "Run bounded native network probe to fixed service endpoint using launcher policy or direct mode. Up to native 8 MiB sample; raw transport errors omitted. Returns operation_id.",
            Controlled,
            true,
            true,
            json!({"target": {"type": "string", "enum": ["curseforge_api", "modrinth_api", "modrinth_cdn", "mojang_api", "minecraft_services"]}, "mode": {"type": "string", "enum": ["launcher", "direct"]}}),
            &["target", "mode"],
        ),
        entry(
            "network_get_environment",
            "Read metered-network status and proxy/DNS/TLS mode without addresses or credentials. Does not perform an external probe.",
            Controlled,
            true,
            true,
            json!({}),
            &[],
        ),
    ]
}
