// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { createContext } from '@modrinth/ui'
import type { ComputedRef, Ref } from 'vue'

import type { GameInstance } from '@/helpers/types'

export interface InstanceSettingsContext {
    instance: ComputedRef<GameInstance>
    offline?: boolean
    isMinecraftServer: Ref<boolean>
    onUnlinked: () => void
    onInstanceUpdated: (instance: GameInstance) => void
    closeModal?: (onAfterClose?: () => void) => void
}

export const [injectInstanceSettings, provideInstanceSettings] =
    createContext<InstanceSettingsContext>('InstanceSettingsModal', 'instanceSettings')
