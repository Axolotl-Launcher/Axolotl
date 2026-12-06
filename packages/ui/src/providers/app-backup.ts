// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { createContext } from './create-context'

export interface AppBackupContext {
    createBackup: () => Promise<void>
}

export const [injectAppBackup, provideAppBackup] = createContext<AppBackupContext>(
    'AppBackupContext',
    'appBackupContext',
)
