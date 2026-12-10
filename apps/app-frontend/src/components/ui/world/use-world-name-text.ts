// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { stripMinecraftLegacyFormatting } from '@modrinth/ui'

import { useWorldNameFormatting } from './world-name-formatting'

export function useWorldNameText() {
    const enabled = useWorldNameFormatting()
    return (name: string) => (enabled.value ? stripMinecraftLegacyFormatting(name) : name)
}
