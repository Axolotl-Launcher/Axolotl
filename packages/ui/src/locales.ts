// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { CrowdinMessages } from './composables/i18n'

export { default as uiEnglishMessages } from './locales/en-US/index.json'

export const uiLocaleModules = import.meta.glob<{ default: CrowdinMessages }>(
    './locales/*/index.json',
    { eager: false },
)
