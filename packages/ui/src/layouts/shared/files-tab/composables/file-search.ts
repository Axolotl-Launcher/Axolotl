// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { Ref } from 'vue'
import { computed, ref } from 'vue'

import type { FileItem } from '../types'

export function useFileSearch(items: Ref<FileItem[]>) {
    const searchQuery = ref('')

    const searchedItems = computed(() => {
        if (!searchQuery.value) return items.value

        const query = searchQuery.value.toLowerCase()
        return items.value.filter((item) => item.name.toLowerCase().includes(query))
    })

    return {
        searchQuery,
        searchedItems,
    }
}
