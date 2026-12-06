// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

/**
 * Measures actual overflow. Tooltip owns observation through `onlyWhenTruncated`.
 */
export function isElementTruncated(element: HTMLElement): boolean {
    return (
        element.scrollWidth > element.clientWidth || element.scrollHeight > element.clientHeight + 1
    )
}
