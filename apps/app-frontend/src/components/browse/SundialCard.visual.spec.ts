// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { I18N_INJECTION_KEY } from '@modrinth/ui'
import { expect, it, vi } from 'vitest'
import { ref } from 'vue'

import { mountThemed } from '@/test/visual-harness'

import SundialCard from './SundialCard.vue'

it('renders the bundled project with the same destination for details and installation', async () => {
    vi.useFakeTimers({ toFake: ['Date'] })
    vi.setSystemTime(new Date(2026, 11, 18, 23, 30))
    try {
        const wrapper = await mountThemed(SundialCard, { layout: 'grid' }, 'dark', {
            global: {
                provide: {
                    [I18N_INJECTION_KEY as symbol]: {
                        locale: ref('en-US'),
                        t: (key: string) => key,
                        setLocale: () => {},
                    },
                },
                stubs: { RouterLink: true },
                directives: { tooltip: {} },
            },
        })
        try {
            const url = 'https://github.com/Axolotl-Launcher/Project-Sundial'
            expect(wrapper.get('a[aria-label="Project Sundial"]').attributes('href')).toBe(url)
            expect(
                wrapper
                    .findAll('a')
                    .find((link) => link.text() === 'Install')
                    ?.attributes('href'),
            ).toBe(url)
            expect(wrapper.get('img.object-cover').attributes('src')).toContain('sunrise.svg')
            for (const text of [
                'New Journey',
                'Axolotl',
                'Lightweight',
                'Optimization',
                'Client',
                '0',
                'In 7 days',
            ]) {
                expect(wrapper.text()).toContain(text)
            }
        } finally {
            wrapper.unmount()
        }
    } finally {
        vi.useRealTimers()
    }
})
