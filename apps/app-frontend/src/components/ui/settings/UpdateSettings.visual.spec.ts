// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, it, vi } from 'vitest'
import { defineComponent, h, ref, Suspense } from 'vue'

import {
    appUpdateState,
    checkForAppUpdate,
    downloadAvailableAppUpdate,
    installAvailableAppUpdate,
} from '@/providers/app-update'

import UpdateSettings from './UpdateSettings.vue'

const calls = vi.hoisted(() => ({ invoke: vi.fn(), handleError: vi.fn() }))
vi.mock('@tauri-apps/api/core', () => ({ invoke: calls.invoke }))
vi.mock('@tauri-apps/api/app', () => ({ getVersion: async () => '1.11.0' }))
vi.mock('@tauri-apps/plugin-http', () => ({ fetch: async () => ({ ok: false }) }))
vi.mock('@/helpers/utils.js', () => ({ isDev: async () => false, restartApp: vi.fn() }))
vi.mock(import('@/providers/app-update'), async (importOriginal) => ({
    ...(await importOriginal()),
    checkForAppUpdate: vi.fn(),
    downloadAvailableAppUpdate: vi.fn(),
    installAvailableAppUpdate: vi.fn(),
}))
vi.mock('@/components/ui/announcement/UpdateAnnouncementHistory.vue', () => ({
    default: { render: () => null },
}))
vi.mock('@modrinth/ui', () => ({
    commonMessages: { downloadButton: { defaultMessage: 'Download' } },
    defineMessages: (messages: unknown) => messages,
    injectNotificationManager: () => ({ handleError: calls.handleError }),
    useVIntl: () => ({
        formatMessage: (message: { defaultMessage: string }) => message.defaultMessage,
    }),
    Card: defineComponent({
        setup:
            (_, { slots }) =>
            () =>
                h('div', slots.default?.()),
    }),
    Button: defineComponent({
        setup:
            (_, { slots }) =>
            () =>
                h('button', slots.default?.()),
    }),
    Toggle: defineComponent({
        props: ['modelValue'],
        setup: () => () => h('input', { type: 'checkbox' }),
    }),
    NewModal: defineComponent({
        props: ['header'],
        setup(props, { slots, expose }) {
            const visible = ref(false)
            expose({
                show: () => {
                    visible.value = true
                },
                hide: () => {
                    visible.value = false
                },
            })
            return () =>
                visible.value
                    ? h('div', { role: 'dialog' }, [
                          props.header,
                          slots.default?.(),
                          slots.actions?.(),
                      ])
                    : null
        },
    }),
}))

const wrappers: ReturnType<typeof mount>[] = []
afterEach(() => {
    wrappers.splice(0).forEach((wrapper) => wrapper.unmount())
    appUpdateState.availableUpdate.value = null
    appUpdateState.metered.value = true
    appUpdateState.downloading.value = false
    appUpdateState.finishedDownloading.value = false
    appUpdateState.progress.value = 0
    vi.resetAllMocks()
})
async function render() {
    calls.invoke.mockImplementation(async (command: string) => {
        if (command === 'get_update_channel') return 'release'
        if (command === 'get_update_preferences')
            return { immediateUpdateFetch: false, updatesPaused: false }
        if (command === 'set_update_channel') return
        throw new Error(`Unexpected native command: ${command}`)
    })
    const wrapper = mount(
        defineComponent({ render: () => h(Suspense, null, { default: () => h(UpdateSettings) }) }),
        { global: { provide: { previewUpdateAnnouncement: vi.fn() } } },
    )
    wrappers.push(wrapper)
    await flushPromises()
    return wrapper
}

it('offers a download after a manual check and follows the shared download state', async () => {
    appUpdateState.availableUpdate.value = { rid: 1, version: '1.12.0' }
    vi.mocked(checkForAppUpdate).mockResolvedValue('available')
    const wrapper = await render()
    const panel = wrapper.get('.update-check-panel')
    expect(panel.findAll('button')).toHaveLength(1)
    await panel.get('button').trigger('click')
    await flushPromises()

    const download = panel.get('button[aria-busy]')
    expect(download.text()).toBe('Download')
    await download.trigger('click')
    expect(downloadAvailableAppUpdate).toHaveBeenCalledOnce()

    appUpdateState.downloading.value = true
    appUpdateState.progress.value = 0.42
    await flushPromises()
    expect(download.text()).toContain('42%')
    expect(download.attributes('disabled')).toBeDefined()

    // An automatic download can fail even on an unmetered network.
    appUpdateState.metered.value = false
    appUpdateState.downloading.value = false
    appUpdateState.progress.value = 0
    await flushPromises()
    await panel.get('button[aria-busy="false"]').trigger('click')
    expect(downloadAvailableAppUpdate).toHaveBeenCalledTimes(2)
})

it('shows the reload action when the update was already downloaded before checking', async () => {
    appUpdateState.availableUpdate.value = { rid: 1, version: '1.12.0' }
    appUpdateState.finishedDownloading.value = true
    vi.mocked(checkForAppUpdate).mockResolvedValue('available')
    const wrapper = await render()
    await wrapper.get('.update-check-panel button').trigger('click')
    await flushPromises()

    const reload = wrapper.get('.update-check-panel button[aria-busy]')
    expect(reload.text()).toBe('Reload to update')
    expect(reload.classes()).not.toContain('opacity-0')
    await reload.trigger('click')
    expect(installAvailableAppUpdate).toHaveBeenCalledOnce()
    expect(downloadAvailableAppUpdate).not.toHaveBeenCalled()
})

it('removes a previous download action when the next check reports paused updates', async () => {
    appUpdateState.availableUpdate.value = { rid: 1, version: '1.12.0', installMethod: 'manual' }
    vi.mocked(checkForAppUpdate).mockResolvedValueOnce('available').mockResolvedValueOnce('paused')
    const wrapper = await render()
    const panel = wrapper.get('.update-check-panel')
    await panel.get('button').trigger('click')
    await flushPromises()
    await panel.get('button[aria-busy]').trigger('click')
    expect(downloadAvailableAppUpdate).toHaveBeenCalledOnce()

    await panel.get('button').trigger('click')
    await flushPromises()
    expect(panel.get('[role="status"]').text()).toBe('Updates are paused.')
    expect(panel.findAll('button')).toHaveLength(1)
})

it('ignores an available update returned after switching channels', async () => {
    const check = Promise.withResolvers<'available'>()
    vi.mocked(checkForAppUpdate).mockReturnValue(check.promise)
    const wrapper = await render()
    const panel = wrapper.get('.update-check-panel')
    await panel.get('button').trigger('click')
    await wrapper.get('[role="radio"][aria-checked="false"]').trigger('click')
    await flushPromises()

    appUpdateState.availableUpdate.value = { rid: 1, version: '1.12.0' }
    check.resolve('available')
    await flushPromises()
    expect(panel.find('[role="status"]').exists()).toBe(false)
    expect(panel.findAll('button')).toHaveLength(1)
})

it('changes update channels directly and offers restart without database choices', async () => {
    const wrapper = await render()
    await wrapper.get('[role="radio"][aria-checked="false"]').trigger('click')
    await flushPromises()
    expect(calls.invoke).toHaveBeenCalledWith('set_update_channel', { channel: 'beta' })
    expect(calls.invoke.mock.calls.map(([command]) => command)).toEqual([
        'get_update_channel',
        'get_update_preferences',
        'set_update_channel',
    ])
    expect(wrapper.get('[role="dialog"]').text()).toContain('Restart required')
    expect(wrapper.text()).toContain('Restart now')
    expect(wrapper.text()).not.toContain('Copy database')
    expect(wrapper.text()).not.toContain('Database isolation')
    expect(wrapper.text()).not.toContain('Start with empty database')
})
it('restores the selected channel when saving the change fails', async () => {
    const wrapper = await render()
    calls.invoke.mockRejectedValueOnce(new Error('cannot save channel'))
    await wrapper.get('[role="radio"][aria-checked="false"]').trigger('click')
    await flushPromises()
    expect(wrapper.findAll('[role="radio"]')[0].attributes('aria-checked')).toBe('true')
    expect(wrapper.find('[role="dialog"]').exists()).toBe(false)
    expect(calls.handleError).toHaveBeenCalledOnce()
})
