// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { invoke } from '@/helpers/invoke'

export function installTelemetryHandlers(): void {
    window.addEventListener('online', () => {
        void invoke('plugin:telemetry|notify_online').catch(() => undefined)
    })
}
