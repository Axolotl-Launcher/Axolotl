// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { expect, it, vi } from 'vitest'
import { ref } from 'vue'

import PopupNotificationPanel from '../components/nav/PopupNotificationPanel.vue'
import { I18N_INJECTION_KEY } from '../providers/i18n'
import { mountThemed } from './visual-harness'

it('announces error popup notifications assertively', async () => {
    const manager = {
        getNotifications: () => [
            {
                id: 2,
                type: 'error' as const,
                title: 'Import failed',
                text: 'The archive is incomplete',
                collapsed: false,
            },
        ],
        stopNotificationTimer: () => {},
        setNotificationTimer: () => {},
        removeNotification: () => {},
    }
    const panel = await mountThemed(PopupNotificationPanel, { hasSidebar: false }, 'dark', {
        attachTo: document.body,
        global: {
            provide: {
                [I18N_INJECTION_KEY as symbol]: {
                    locale: ref('en-US'),
                    t: (key: string) => key,
                    setLocale: () => {},
                },
                [Symbol.for('modrinth:popupNotificationManager')]: manager,
            },
            directives: { tooltip: {} },
        },
    })

    try {
        const group = panel.get<HTMLElement>('.popup-notification-group').element
        expect(group.getAttribute('aria-live')).toBe('polite')
        expect(panel.get('[role="alert"]').attributes('aria-live')).toBe('assertive')
        await vi.waitFor(() =>
            expect(panel.get('[role="alert"]').text()).toContain('Import failed'),
        )
    } finally {
        panel.unmount()
    }
})

it('announces popup notifications through a polite live region', async () => {
    const manager = {
        getNotifications: () => [
            {
                id: 1,
                type: 'success' as const,
                title: 'World imported',
                text: 'Ready to play',
                collapsed: false,
            },
        ],
        stopNotificationTimer: () => {},
        setNotificationTimer: () => {},
        removeNotification: () => {},
    }
    const panel = await mountThemed(PopupNotificationPanel, { hasSidebar: false }, 'dark', {
        attachTo: document.body,
        global: {
            provide: {
                [I18N_INJECTION_KEY as symbol]: {
                    locale: ref('en-US'),
                    t: (key: string) => key,
                    setLocale: () => {},
                },
                [Symbol.for('modrinth:popupNotificationManager')]: manager,
            },
            directives: { tooltip: {} },
        },
    })

    try {
        const group = panel.get<HTMLElement>('.popup-notification-group').element
        expect(group.getAttribute('role')).toBe('log')
        expect(group.getAttribute('aria-live')).toBe('polite')
        expect(group.getAttribute('aria-relevant')).toBe('additions text')
        expect(group.querySelectorAll('.popup-notification-wrapper')).toHaveLength(1)
        expect(group.textContent).toContain('World imported')
    } finally {
        panel.unmount()
    }
})
