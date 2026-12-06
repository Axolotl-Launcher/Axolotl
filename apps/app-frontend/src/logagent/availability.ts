// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { AnalysisSource } from './types'

// Keep the cloud integration available in code while its entry points are paused.
export const CLOUD_LOGAGENT_ENABLED = false

export function availableAnalysisSource(source: AnalysisSource): AnalysisSource {
    return CLOUD_LOGAGENT_ENABLED ? source : 'custom'
}
