// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { flushPromises, mount } from '@vue/test-utils'
import { IntlMessageFormat } from 'intl-messageformat'
import { afterEach, expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'

import { analyzeMeta, cancelStorageScan, cleanMeta, type MetaAnalysis } from '@/helpers/storage'

import MetaStorageCleanup from './MetaStorageCleanup.vue'

vi.mock('@/helpers/storage', () => ({
    analyzeMeta: vi.fn(),
    cancelStorageScan: vi.fn(),
    cleanMeta: vi.fn(),
}))
vi.mock('@modrinth/ui', () => ({
    Admonition: defineComponent({
        setup:
            (_, { slots }) =>
            () =>
                h('div', slots.default?.()),
    }),
    StyledInput: defineComponent({ setup: () => () => h('input') }),
    Combobox: defineComponent({ props: ['options', 'modelValue'], setup: () => () => h('select') }),
    useFormatBytes: () => (size: number) => `${size} bytes`,
    Button: defineComponent({
        setup:
            (_, { attrs, slots }) =>
            () =>
                h('button', attrs, slots.default?.()),
    }),
    Checkbox: defineComponent({
        props: ['modelValue', 'disabled', 'description'],
        emits: ['update:modelValue'],
        setup:
            (props, { emit }) =>
            () =>
                h('button', {
                    disabled: props.disabled,
                    role: 'checkbox',
                    'aria-label': props.description,
                    'aria-checked': props.modelValue,
                    onClick: () => emit('update:modelValue', !props.modelValue),
                }),
    }),
    NewModal: defineComponent({
        name: 'NewModal',
        props: ['onHide', 'disableClose'],
        setup(props, { slots, expose }) {
            const visible = ref(false)
            expose({
                show: () => {
                    visible.value = true
                },
                hide: () => {
                    if (!props.disableClose) {
                        visible.value = false
                        props.onHide?.()
                    }
                },
            })
            return () =>
                visible.value ? h('section', [slots.default?.(), slots.actions?.()]) : null
        },
    }),
    defineMessages: (messages: unknown) => messages,
    useVIntl: () => ({
        formatMessage: (message: { defaultMessage: string }, values?: Record<string, number>) =>
            new IntlMessageFormat(message.defaultMessage, 'en').format(values),
    }),
}))

const mounted: ReturnType<typeof mount>[] = []
afterEach(() => {
    mounted.splice(0).forEach((wrapper) => wrapper.unmount())
    vi.resetAllMocks()
})
function button(wrapper: ReturnType<typeof mount>, text: string) {
    return wrapper.findAll('button').find((element) => element.text() === text)!
}
it('reports scanned entries and cancels the active request', async () => {
    let finish!: (result: MetaAnalysis | null) => void
    vi.mocked(analyzeMeta).mockImplementation((_id, progress) => {
        progress(37)
        return new Promise((resolve) => {
            finish = resolve
        })
    })
    vi.mocked(cancelStorageScan).mockImplementation(async () => finish(null))
    const wrapper = mount(MetaStorageCleanup, { props: { refreshStorage: async () => true } })
    mounted.push(wrapper)

    await button(wrapper, 'Check unused files').trigger('click')
    expect(wrapper.text()).toContain('37 items checked')
    await button(wrapper, 'Cancel').trigger('click')
    await flushPromises()
    expect(cancelStorageScan).toHaveBeenCalledExactlyOnceWith(
        vi.mocked(analyzeMeta).mock.calls[0]![0],
    )
    expect(wrapper.text()).toContain('Storage scan stopped.')
})

async function analyzed() {
    vi.mocked(analyzeMeta).mockResolvedValue({
        id: 'plan',
        scanned_at: '2026-10-15T00:00:00Z',
        warnings: [],
        groups: [
            {
                id: 'libraries',
                category: 'libraries',
                name: '',
                used: 30,
                unused: 12,
                unknown: 0,
                files: 4,
            },
            {
                id: 'java_versions/java',
                category: 'java_versions',
                name: 'java',
                used: 0,
                unused: 0,
                unknown: 50,
                files: 2,
            },
        ],
    })
    const refreshStorage = vi.fn().mockResolvedValue(true)
    const wrapper = mount(MetaStorageCleanup, { props: { refreshStorage } })
    mounted.push(wrapper)
    await button(wrapper, 'Check unused files').trigger('click')
    await flushPromises()
    return { wrapper, refreshStorage }
}

it('selects only unused groups and keeps confirmation open through deletion and refresh', async () => {
    const { wrapper, refreshStorage } = await analyzed()
    expect(wrapper.findAll('[role="checkbox"]')).toHaveLength(1)
    await wrapper.get('[role="checkbox"]').trigger('click')
    await button(wrapper, 'Clean selected files').trigger('click')
    expect(cleanMeta).not.toHaveBeenCalled()
    let finish!: (result: Awaited<ReturnType<typeof cleanMeta>>) => void
    vi.mocked(cleanMeta).mockReturnValue(
        new Promise((resolve) => {
            finish = resolve
        }),
    )
    await wrapper
        .findAll('button')
        .filter((element) => element.text() === 'Clean selected files')[1]
        .trigger('click')
    await flushPromises()
    expect(cleanMeta).toHaveBeenCalledWith('plan', ['libraries'])
    expect(wrapper.getComponent({ name: 'NewModal' }).props('disableClose')).toBe(true)
    finish({
        removed_files: 2,
        removed_bytes: 12,
        removed_groups: { libraries: { files: 2, bytes: 12 } },
        skipped_files: 1,
        failures: [],
    })
    await flushPromises()
    expect(refreshStorage).toHaveBeenCalledOnce()
    expect(wrapper.find('section').exists()).toBe(false)
    expect(wrapper.text()).toContain('Freed 12 bytes by deleting 2 files')
})

it('keeps the reviewed selection and modal after a cleanup failure', async () => {
    const { wrapper } = await analyzed()
    await wrapper.get('[role="checkbox"]').trigger('click')
    await button(wrapper, 'Clean selected files').trigger('click')
    vi.mocked(cleanMeta).mockRejectedValue(new Error('references changed'))
    await wrapper
        .findAll('button')
        .filter((element) => element.text() === 'Clean selected files')[1]
        .trigger('click')
    await flushPromises()
    expect(wrapper.find('section').exists()).toBe(true)
    expect(wrapper.get('[role="checkbox"]').attributes('aria-checked')).toBe('true')
    expect(wrapper.text()).toContain('Cleanup could not finish')
    expect(wrapper.getComponent({ name: 'NewModal' }).props('disableClose')).toBe(false)
})

it('shows the message of a serialized Tauri rejection in the cleanup error', async () => {
    // A rejected `cleanMeta` invoke arrives as a plain serialized object, not an
    // `Error`; the component must surface its message instead of `[object Object]`.
    const { wrapper } = await analyzed()
    await wrapper.get('[role="checkbox"]').trigger('click')
    await button(wrapper, 'Clean selected files').trigger('click')
    vi.mocked(cleanMeta).mockRejectedValue({
        field_name: 'Theseus',
        message: 'references changed by a parallel scan',
    })
    await wrapper
        .findAll('button')
        .filter((element) => element.text() === 'Clean selected files')[1]
        .trigger('click')
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toContain('references changed by a parallel scan')
    expect(wrapper.text()).not.toContain('[object Object]')
})

it('retains structured file failure details without a message', async () => {
    const { wrapper } = await analyzed()
    await wrapper.get('[role="checkbox"]').trigger('click')
    await button(wrapper, 'Clean selected files').trigger('click')
    vi.mocked(cleanMeta).mockRejectedValue({
        path: 'libraries/example.jar',
        reason: 'file is busy',
    })
    await wrapper
        .findAll('button')
        .filter((element) => element.text() === 'Clean selected files')[1]
        .trigger('click')
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toContain('libraries/example.jar')
    expect(wrapper.get('[role="alert"]').text()).toContain('file is busy')
    expect(wrapper.text()).not.toContain('[object Object]')
})

it('closes after deletion while a slow totals refresh continues separately', async () => {
    const { wrapper, refreshStorage } = await analyzed()
    await wrapper.get('[role="checkbox"]').trigger('click')
    await button(wrapper, 'Clean selected files').trigger('click')
    let finishRefresh!: (value: boolean) => void
    refreshStorage.mockReturnValueOnce(
        new Promise<boolean>((resolve) => {
            finishRefresh = resolve
        }),
    )
    vi.mocked(cleanMeta).mockResolvedValue({
        removed_files: 2,
        removed_bytes: 12,
        removed_groups: { libraries: { files: 2, bytes: 12 } },
        skipped_files: 0,
        failures: [],
    })
    await wrapper
        .findAll('button')
        .filter((element) => element.text() === 'Clean selected files')[1]
        .trigger('click')
    await flushPromises()
    expect(wrapper.find('section').exists()).toBe(false)
    expect(wrapper.text()).toContain('Refreshing storage totals')
    expect(wrapper.text()).toContain('Freed 12 bytes')
    expect(cleanMeta).toHaveBeenCalledOnce()
    finishRefresh(false)
    await flushPromises()
    expect(wrapper.text()).toContain('storage total could not be refreshed')
    refreshStorage.mockResolvedValueOnce(true)
    await button(wrapper, 'Retry').trigger('click')
    await flushPromises()
    expect(refreshStorage).toHaveBeenCalledTimes(2)
    expect(cleanMeta).toHaveBeenCalledOnce()
    expect(wrapper.text()).not.toContain('storage total could not be refreshed')
})

it('shows unknown usage reasons without implying that every file is in use', async () => {
    vi.mocked(analyzeMeta).mockResolvedValue({
        id: 'partial',
        scanned_at: '2026-10-15T00:00:00Z',
        warnings: [
            {
                kind: 'version_unavailable',
                subject: 'missing-version',
                detail: 'local JSON is missing',
            },
        ],
        groups: [
            {
                id: 'libraries',
                category: 'libraries',
                name: '',
                used: 30,
                unused: 0,
                unknown: 12,
                files: 3,
            },
        ],
    })
    const wrapper = mount(MetaStorageCleanup, {
        props: { refreshStorage: vi.fn().mockResolvedValue(true) },
    })
    mounted.push(wrapper)
    await button(wrapper, 'Check unused files').trigger('click')
    await flushPromises()
    expect(wrapper.get('details').text()).toContain('Versions: missing-version')
    expect(wrapper.text()).not.toContain('local JSON is missing')
    expect(wrapper.text()).toContain(
        'Some installed versions are missing local version information',
    )
    expect(wrapper.text()).toContain('No files are currently available to clean.')
    expect(wrapper.findAll('[role="checkbox"]')).toHaveLength(0)
})
