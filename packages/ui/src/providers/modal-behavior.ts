// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { Ref } from 'vue'

import { createContext } from './create-context'

export interface ModalBehavior {
    noblur: Ref<boolean>
    onShow?: () => void
    onHide?: () => void
}

export const [injectModalBehavior, provideModalBehavior] = createContext<ModalBehavior>(
    'root',
    'modalBehavior',
)
