// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'

import ShareModal from '../components/modal/ShareModal.vue'
import zh from '../locales/zh-CN/index.json'
import { I18N_INJECTION_KEY } from '../providers/i18n'
import { mountThemed } from './visual-harness'

it('reports copying modpack text in the active locale', async () => {
    const addNotification = vi.fn()
    const writeText = vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue(undefined)
    const wrapper = await mountThemed(ShareModal, { socialButtons: false }, 'dark', {
        global: {
            provide: {
                [Symbol.for('modrinth:notificationManager')]: { addNotification },
                [I18N_INJECTION_KEY as symbol]: {
                    locale: ref('zh-CN'),
                    t: (key: string) =>
                        (zh as Record<string, { defaultMessage?: string }>)[key]?.defaultMessage ??
                        key,
                },
            },
            stubs: {
                NewModal: defineComponent({
                    setup(_, { slots, expose }) {
                        expose({ show: vi.fn() })
                        return () => h('div', slots.default?.())
                    },
                }),
                StyledInput: defineComponent({
                    setup:
                        (_, { slots }) =>
                        () =>
                            h('div', slots.right?.()),
                }),
            },
        },
    })
    try {
        await (wrapper.vm as unknown as { show(value: string): Promise<void> }).show('Sodium')
        await wrapper.get('[aria-label="复制文本"]').trigger('click')
        expect(writeText).toHaveBeenCalledWith('Sodium')
        await vi.waitFor(() =>
            expect(addNotification).toHaveBeenCalledWith({
                type: 'success',
                title: '文本已复制到剪贴板',
            }),
        )
    } finally {
        wrapper.unmount()
        writeText.mockRestore()
    }
})
