// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

/**
 * Checks if any modifier key (Ctrl, Alt, Meta, or Shift) is held down during an event.
 */
export function isModifierKeyDown(
    e: Pick<KeyboardEvent, 'ctrlKey' | 'altKey' | 'metaKey' | 'shiftKey'>,
): boolean {
    return e.ctrlKey || e.altKey || e.metaKey || e.shiftKey
}
