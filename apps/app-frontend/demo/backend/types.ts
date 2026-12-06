// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

export type Handler = (args: Record<string, unknown>) => unknown

/** Tauri command name → what the demo answers in place of the Rust backend. */
export type Handlers = Record<string, Handler>
