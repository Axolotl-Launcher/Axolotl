// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

export function joinDisplayPath(basePath: string | undefined, itemPath: string) {
    if (!basePath) return itemPath

    const separator = basePath.includes('\\') ? '\\' : '/'
    const path = itemPath.replace(/^[\\/]+/, '').replace(/[\\/]+/g, separator)
    const base = basePath.replace(/[\\/]+$/, '')

    return path ? `${base}${separator}${path}` : basePath
}
