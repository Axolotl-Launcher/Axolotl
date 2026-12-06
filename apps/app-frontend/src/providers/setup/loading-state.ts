// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { LoadingStateProvider } from '@modrinth/ui'
import { createLoadingStateCore, provideLoadingState } from '@modrinth/ui'

/**
 * Source of truth for the desktop app's loading state.
 *
 * Owns the token-based ref-counter directly (no Pinia store). Consumers
 * obtain the same reactive state via `injectLoadingState()` from `@modrinth/ui`.
 *
 * Returns the provider so the call site (App.vue) can also use it directly
 * without a second injection round-trip.
 */
export function setupLoadingStateProvider(): LoadingStateProvider {
    const provider = createLoadingStateCore({ barEnabled: false })
    provideLoadingState(provider)
    return provider
}
