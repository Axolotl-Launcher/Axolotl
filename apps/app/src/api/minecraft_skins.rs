// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use crate::api::Result;

use std::path::Path;
use theseus::minecraft_skins::{
    self, Bytes, Cape, MinecraftSkinVariant, Skin, UrlOrBlob,
};

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("minecraft-skins")
        .invoke_handler(tauri::generate_handler![
            get_available_capes,
            get_available_skins,
            lookup_player_skin,
            add_and_equip_custom_skin,
            equip_skin,
            remove_custom_skin,
            save_custom_skin,
            set_custom_skin_order,
            unequip_skin,
            flush_pending_skin_change,
            flush_pending_skin_change_for_profile,
            normalize_skin_texture,
            get_dragged_skin_data,
        ])
        .build()
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn lookup_player_skin(
    input: String,
) -> minecraft_skins::PlayerSkinLookup {
    minecraft_skins::lookup_player_skin(&input).await
}

/// `invoke('plugin:minecraft-skins|get_available_capes')`
///
/// See also: [minecraft_skins::get_available_capes_for_preview]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn get_available_capes(
    cached_only: Option<bool>,
) -> Result<Vec<Cape>> {
    Ok(minecraft_skins::get_available_capes_for_preview(
        cached_only.unwrap_or(false),
    )
    .await?)
}

/// `invoke('plugin:minecraft-skins|get_available_skins')`
///
/// See also: [minecraft_skins::get_available_skins]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn get_available_skins(
    cached_only: Option<bool>,
) -> Result<Vec<Skin>> {
    Ok(minecraft_skins::get_available_skins_with_cache(
        cached_only.unwrap_or(false),
    )
    .await?)
}

/// `invoke('plugin:minecraft-skins|add_and_equip_custom_skin', texture_blob, variant, cape)`
///
/// See also: [minecraft_skins::add_and_equip_custom_skin]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn add_and_equip_custom_skin(
    texture_blob: Bytes,
    variant: MinecraftSkinVariant,
    cape: Option<Cape>,
) -> Result<Skin> {
    Ok(
        minecraft_skins::add_and_equip_custom_skin(texture_blob, variant, cape)
            .await?,
    )
}

/// `invoke('plugin:minecraft-skins|equip_skin', skin)`
///
/// See also: [minecraft_skins::equip_skin]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn equip_skin(skin: Skin) -> Result<()> {
    Ok(minecraft_skins::equip_skin(skin).await?)
}

/// `invoke('plugin:minecraft-skins|remove_custom_skin', skin)`
///
/// See also: [minecraft_skins::remove_custom_skin]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn remove_custom_skin(skin: Skin) -> Result<()> {
    Ok(minecraft_skins::remove_custom_skin(skin).await?)
}

/// `invoke('plugin:minecraft-skins|save_custom_skin', skin, texture_blob, variant, cape, replace_texture)`
///
/// See also: [minecraft_skins::save_custom_skin]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn save_custom_skin(
    skin: Skin,
    texture_blob: Bytes,
    variant: MinecraftSkinVariant,
    cape: Option<Cape>,
    replace_texture: bool,
) -> Result<Skin> {
    Ok(minecraft_skins::save_custom_skin(
        skin,
        texture_blob,
        variant,
        cape,
        replace_texture,
    )
    .await?)
}

/// `invoke('plugin:minecraft-skins|set_custom_skin_order', texture_keys)`
///
/// See also: [minecraft_skins::set_custom_skin_order]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn set_custom_skin_order(texture_keys: Vec<String>) -> Result<()> {
    Ok(minecraft_skins::set_custom_skin_order(texture_keys).await?)
}

/// `invoke('plugin:minecraft-skins|unequip_skin')`
///
/// See also: [minecraft_skins::unequip_skin]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn unequip_skin() -> Result<()> {
    Ok(minecraft_skins::unequip_skin().await?)
}

/// `invoke('plugin:minecraft-skins|flush_pending_skin_change')`
///
/// See also: [minecraft_skins::flush_pending_skin_change]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn flush_pending_skin_change() -> Result<()> {
    Ok(minecraft_skins::flush_pending_skin_change().await?)
}

/// `invoke('plugin:minecraft-skins|flush_pending_skin_change_for_profile', profile_id)`
///
/// See also: [minecraft_skins::flush_pending_skin_change_for_profile]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn flush_pending_skin_change_for_profile(
    profile_id: uuid::Uuid,
) -> Result<()> {
    Ok(
        minecraft_skins::flush_pending_skin_change_for_profile(profile_id)
            .await?,
    )
}

/// `invoke('plugin:minecraft-skins|normalize_skin_texture')`
///
/// See also: [minecraft_skins::normalize_skin_texture]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn normalize_skin_texture(
    texture: UrlOrBlob,
    preserve_inner_alpha: Option<bool>,
) -> Result<Bytes> {
    if preserve_inner_alpha.unwrap_or(false) {
        Ok(
            minecraft_skins::normalize_skin_texture_for_preview(&texture)
                .await?,
        )
    } else {
        Ok(minecraft_skins::normalize_skin_texture(&texture).await?)
    }
}

/// `invoke('plugin:minecraft-skins|get_dragged_skin_data', path)`
///
/// See also: [minecraft_skins::get_dragged_skin_data]
#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn get_dragged_skin_data(path: String) -> Result<Bytes> {
    let path = Path::new(&path);
    Ok(minecraft_skins::get_dragged_skin_data(path).await?)
}
