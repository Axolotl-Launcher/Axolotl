// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { I18N_INJECTION_KEY, type I18nContext } from '@modrinth/ui'
import type { App } from 'vue'

import i18n, { setAppLocale } from '@/i18n.config'

export default {
    install(app: App) {
        // Install vue-i18n as before
        app.use(i18n)

        // Wrap it in our I18nContext interface
        const context: I18nContext = {
            locale: i18n.global.locale,
            t: (key, values) => i18n.global.t(key, values ?? {}) as string,
            setLocale: setAppLocale,
        }

        // Provide the context at app-level
        app.provide(I18N_INJECTION_KEY, context)
    },
}
