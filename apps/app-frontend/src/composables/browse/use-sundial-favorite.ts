// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { createSharedComposable } from '@vueuse/core'
import { readonly, shallowRef } from 'vue'

export const sundialProject = {
    id: 'project-sundial',
    provider: 'axolotl',
    title: 'Project Sundial',
    summary: 'New Journey',
    url: 'https://github.com/Axolotl-Launcher/Project-Sundial',
    tags: ['lightweight', 'optimization'],
} as const

const storageKey = 'axolotl:favorite:project-sundial'

export const useSundialFavorite = createSharedComposable(() => {
    const savedAt = shallowRef(0)
    try {
        const timestamp = Number(localStorage.getItem(storageKey))
        if (Number.isSafeInteger(timestamp) && timestamp > 0) savedAt.value = timestamp
    } catch {
        // Browsing still works if local storage is unavailable.
    }

    function toggle() {
        const timestamp = savedAt.value ? 0 : Math.floor(Date.now() / 1000)
        if (timestamp) localStorage.setItem(storageKey, String(timestamp))
        else localStorage.removeItem(storageKey)
        savedAt.value = timestamp
    }

    return { savedAt: readonly(savedAt), toggle }
})
