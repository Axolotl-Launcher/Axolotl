// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { invoke } from '@/helpers/invoke'

/// Gets the game versions from daedalus
// Returns a VersionManifest
export async function get_game_versions() {
    return await invoke('plugin:metadata|metadata_get_game_versions')
}

// Gets the given loader versions from daedalus
// Returns Manifest
export async function get_loader_versions(loader, gameVersion) {
    return await invoke('plugin:metadata|metadata_get_loader_versions', { loader, gameVersion })
}
