// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { readonly, ref } from 'vue'

const revision = ref(0)
export const accountSelectionRevision = readonly(revision)
export function notifyAccountSelectionChanged() {
    revision.value++
}
