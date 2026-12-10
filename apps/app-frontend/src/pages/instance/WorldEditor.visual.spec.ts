// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, ref, Suspense } from 'vue'

import { worldNameFormattingKey } from '@/components/ui/world/world-name-formatting'
import type { GameInstance } from '@/helpers/types'
import { get_world_level_data, update_world_settings, type WorldLevelData } from '@/helpers/worlds'

import { I18N_INJECTION_KEY } from '../../../../../packages/ui/src/providers/i18n'
import WorldEditor from './WorldEditor.vue'

vi.mock('vue-router', () => ({
    onBeforeRouteLeave: vi.fn(),
    useRoute: () => ({ params: { world: 'world' } }),
    useRouter: () => ({}),
}))
vi.mock('@tanstack/vue-query', () => ({
    useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}))
vi.mock('@/helpers/worlds', () => ({
    get_world_level_data: vi.fn(),
    reset_world_icon: vi.fn(),
    update_world_settings: vi.fn(),
}))
vi.mock('@/components/ui/SymlinkInstanceWarning.vue', () => ({
    default: { render: () => null },
}))
vi.mock('@modrinth/ui', async () => {
    const empty = { render: () => null }
    return {
        Accordion: empty,
        Admonition: empty,
        Avatar: empty,
        Button: (await import('../../../../../packages/ui/src/components/base/buttons/Button.vue'))
            .default,
        Combobox: empty,
        commonMessages: { saveChangesButton: { defaultMessage: 'Save changes' } },
        defineMessages: (messages: unknown) => messages,
        EmptyState: empty,
        GAME_MODES: {
            survival: { message: { defaultMessage: 'Survival' } },
            creative: { message: { defaultMessage: 'Creative' } },
            adventure: { message: { defaultMessage: 'Adventure' } },
            spectator: { message: { defaultMessage: 'Spectator' } },
        },
        injectNotificationManager: () => ({ addNotification: vi.fn(), handleError: vi.fn() }),
        MinecraftFormattedText: (
            await import('../../../../../packages/ui/src/components/base/MinecraftFormattedText.vue')
        ).default,
        NewModal: empty,
        stripMinecraftLegacyFormatting: (
            await import('../../../../../packages/ui/src/utils/minecraft-legacy-text')
        ).stripMinecraftLegacyFormatting,
        StyledInput: (
            await import('../../../../../packages/ui/src/components/base/StyledInput.vue')
        ).default,
        useRelativeTime: () => () => '',
        useVIntl: () => ({
            formatMessage: (message: { defaultMessage: string }) => message.defaultMessage,
        }),
    }
})

it('keeps raw formatting codes editable and saves them with the world name', async () => {
    const level: WorldLevelData = {
        name: '§aOriginal',
        game_mode: 'survival',
        difficulty_locked: false,
        hardcore: false,
        game_rules: [],
        modded: false,
        locked: false,
    }
    const updatedName = '§#123456§oRenamed'
    vi.mocked(get_world_level_data)
        .mockResolvedValueOnce(level)
        .mockResolvedValueOnce({ ...level, name: updatedName })

    const formatting = ref(true)
    const wrapper = mount(
        defineComponent({
            setup: () => () =>
                h(Suspense, null, () =>
                    h(WorldEditor, { instance: { id: 'instance' } as GameInstance }),
                ),
        }),
        {
            global: {
                directives: { tooltip: () => {} },
                provide: {
                    [worldNameFormattingKey]: formatting,
                    [I18N_INJECTION_KEY]: {
                        locale: ref('en-US'),
                        t: (key: string) => key,
                        setLocale: vi.fn(),
                    },
                },
            },
        },
    )
    try {
        await flushPromises()
        const input = wrapper.get<HTMLInputElement>('#world-name')
        expect(input.element.value).toBe('§aOriginal')
        expect(wrapper.get('h1').text()).toBe('Original')

        formatting.value = false
        await nextTick()
        expect(wrapper.get('h1').text()).toBe(level.name)
        expect(input.element.value).toBe(level.name)

        await input.setValue(' §a§l §#123456§r ')
        const save = wrapper.findAll('button').find((button) => button.text() === 'Save changes')
        expect(wrapper.text()).toContain('The world name cannot be empty')
        expect(save?.element.disabled).toBe(true)
        await save?.trigger('click')
        expect(update_world_settings).not.toHaveBeenCalled()

        await input.setValue(updatedName)
        expect(save?.element.disabled).toBe(false)
        await save?.trigger('click')
        expect(update_world_settings).toHaveBeenCalledWith('instance', 'world', {
            name: updatedName,
        })
        await flushPromises()

        expect(input.element.value).toBe(updatedName)
        expect(wrapper.get('h1').text()).toBe(updatedName)
        formatting.value = true
        await nextTick()
        expect(wrapper.get('h1').text()).toBe('Renamed')
        const formatted = wrapper.get<HTMLElement>('h1 span span')
        expect(formatted.element.style.color).toBe('rgb(18, 52, 86)')
        expect(formatted.element.style.fontStyle).toBe('italic')
    } finally {
        wrapper.unmount()
    }
})
