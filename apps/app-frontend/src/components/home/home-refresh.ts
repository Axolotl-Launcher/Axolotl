// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

export function homeWorldsChanged(event: string) {
    return [
        'created',
        'added',
        'removed',
        'edited',
        'world_updated',
        'server_joined',
        'servers_updated',
    ].includes(event)
}
