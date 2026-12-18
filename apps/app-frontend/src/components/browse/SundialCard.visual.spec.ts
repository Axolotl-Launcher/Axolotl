// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { I18N_INJECTION_KEY, provideNotificationManager } from '@modrinth/ui'
import { expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'

import { mountThemed } from '@/test/visual-harness'

import SundialCard from './SundialCard.vue'

const storageKey = 'axolotl:favorite:project-sundial'

function mountCard(layout: 'grid' | 'list', handleError = vi.fn()) {
    const Host = defineComponent({
        setup() {
            provideNotificationManager({ handleError } as Parameters<
                typeof provideNotificationManager
            >[0])
            return () => h(SundialCard, { layout })
        },
    })
    return mountThemed(Host, {}, 'dark', {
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
}

it('renders the bundled project with the same destination for details and installation', async () => {
    vi.useFakeTimers({ toFake: ['Date'] })
    vi.setSystemTime(new Date(2026, 11, 18, 23, 30))
    try {
        const wrapper = await mountCard('grid')
        try {
            const url = 'https://github.com/Axolotl-Launcher/Project-Sundial'
            expect(wrapper.get('a[aria-label="Project Sundial"]').attributes('href')).toBe(url)
            const install = wrapper.findAll('a').find((link) => link.text() === 'Install')
            expect(install?.attributes('href')).toBe(url)
            expect(install?.classes()).toContain('button-frame--outlined')
            expect(wrapper.get('img.object-cover:not(.avatar)').attributes('src')).toContain(
                'sunrise.svg',
            )
            expect(getComputedStyle(wrapper.get('img.avatar').element).objectFit).toBe('cover')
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

it('persists the bookmark across card mounts and removes it without following the project link', async () => {
    localStorage.removeItem(storageKey)
    let card = await mountCard('list')
    try {
        expect(getComputedStyle(card.get('img.avatar').element).objectFit).toBe('cover')
        await card.get('button[aria-label="Add to favorites"]').trigger('click')
        expect(Number(localStorage.getItem(storageKey))).toBeGreaterThan(0)
        card.unmount()

        card = await mountCard('list')
        const remove = card.get('button[aria-label="Remove from favorites"]')
        expect(remove.attributes('aria-pressed')).toBe('true')
        await remove.trigger('click')
        expect(localStorage.getItem(storageKey)).toBeNull()
        expect(card.get('button[aria-label="Add to favorites"]').attributes('aria-pressed')).toBe(
            'false',
        )
    } finally {
        card.unmount()
        localStorage.removeItem(storageKey)
    }
})

it('keeps the bookmark unselected when saving fails', async () => {
    const handleError = vi.fn()
    const card = await mountCard('list', handleError)
    const error = new DOMException('Storage is full', 'QuotaExceededError')
    const write = vi.spyOn(Storage.prototype, 'setItem').mockImplementationOnce(() => {
        throw error
    })
    try {
        const button = card.get('button[aria-label="Add to favorites"]')
        await button.trigger('click')
        expect(handleError).toHaveBeenCalledWith(error)
        expect(button.attributes('aria-pressed')).toBe('false')
    } finally {
        write.mockRestore()
        card.unmount()
    }
})
