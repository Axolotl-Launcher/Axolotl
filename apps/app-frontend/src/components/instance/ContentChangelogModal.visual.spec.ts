import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'

import type { ContentBaselineItem, ContentChangelogSources } from '@/helpers/content-changelog.ts'

import ContentChangelogModal from './ContentChangelogModal.vue'

const backend = vi.hoisted(() => ({
    sources: vi.fn(),
    mark: vi.fn(),
    save: vi.fn(),
    write: vi.fn(),
}))

vi.mock('@/helpers/instance', () => ({
    get_content_changelog_sources: backend.sources,
    mark_content_baseline: backend.mark,
}))
vi.mock('@tauri-apps/plugin-dialog', () => ({ save: backend.save }))
vi.mock('@tauri-apps/plugin-fs', () => ({ writeTextFile: backend.write }))
vi.mock('@modrinth/ui', async () => {
    const { defineComponent, h, ref } = await import('vue')
    return {
        Button: defineComponent({
            props: ['disabled'],
            emits: ['click'],
            setup:
                (props, { slots, emit }) =>
                () =>
                    h(
                        'button',
                        { disabled: props.disabled, onClick: () => emit('click') },
                        slots.default?.(),
                    ),
        }),
        Chips: defineComponent({
            props: ['modelValue', 'items', 'formatLabel'],
            emits: ['update:modelValue'],
            setup:
                (props, { emit }) =>
                () =>
                    h(
                        'div',
                        (props.items as string[]).map((item) =>
                            h(
                                'button',
                                {
                                    'aria-pressed': props.modelValue === item,
                                    onClick: () => emit('update:modelValue', item),
                                },
                                props.formatLabel(item),
                            ),
                        ),
                    ),
        }),
        Checkbox: defineComponent({
            props: ['modelValue', 'label'],
            emits: ['update:modelValue'],
            setup:
                (props, { emit }) =>
                () =>
                    h('label', [
                        h('input', {
                            type: 'checkbox',
                            checked: props.modelValue,
                            onChange: (event: Event) =>
                                emit(
                                    'update:modelValue',
                                    (event.target as HTMLInputElement).checked,
                                ),
                        }),
                        props.label,
                    ]),
        }),
        NewModal: defineComponent({
            setup: (_, { slots, expose }) => {
                const open = ref(false)
                expose({ show: () => (open.value = true), hide: () => (open.value = false) })
                return () =>
                    open.value
                        ? h('dialog', { open: true }, [slots.default?.(), slots.actions?.()])
                        : null
            },
        }),
        defineMessages: (messages: unknown) => messages,
        useVIntl: () => ({
            formatMessage: (
                message: { defaultMessage: string },
                values?: Record<string, string>,
            ) => {
                let result = message.defaultMessage
                for (const [key, value] of Object.entries(values ?? {}))
                    result = result.replace(`{${key}}`, value)
                return result
            },
        }),
    }
})

function mod(title: string, version: string, overrides: Partial<ContentBaselineItem> = {}) {
    return {
        provider: 'modrinth',
        project_id: title.toLowerCase(),
        release_id: `${title}-${version}`,
        mod_id: null,
        title,
        version,
        file_name: `${title}-${version}.jar`,
        project_type: 'mod',
        enabled: true,
        pack_managed: false,
        ...overrides,
    } satisfies ContentBaselineItem
}

function sources(
    overrides: Partial<ContentChangelogSources['baselines']> = {},
): ContentChangelogSources {
    return {
        baselines: {
            pre_update: {
                captured_at: '2026-11-29T10:00:00Z',
                items: [mod('Sodium', '0.5.11')],
            },
            marked: {
                captured_at: '2026-11-01T10:00:00Z',
                items: [mod('Sodium', '0.5.0'), mod('Lithium', '0.14')],
            },
            ...overrides,
        },
        current: [mod('Sodium', '0.6.0'), mod('Iris', '1.8.0')],
    }
}

const mounted: ReturnType<typeof mount>[] = []
afterEach(() => mounted.splice(0).forEach((wrapper) => wrapper.unmount()))
beforeEach(() => {
    vi.clearAllMocks()
})

async function openModal() {
    const wrapper = mount(ContentChangelogModal, { props: { instanceId: 'instance-a' } })
    mounted.push(wrapper)
    await wrapper.vm.show()
    await flushPromises()
    return wrapper
}

function button(wrapper: ReturnType<typeof mount>, text: string) {
    const found = wrapper.findAll('button').find((candidate) => candidate.text() === text)
    if (!found) throw new Error(`No button labelled ${text}`)
    return found
}

it('previews changes since the newest baseline as Markdown and copies them', async () => {
    backend.sources.mockResolvedValue(sources())
    const copy = vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue()
    const wrapper = await openModal()

    const expected = [
        '## Mods',
        '',
        '### Added',
        '',
        '- Iris 1.8.0',
        '',
        '### Updated',
        '',
        '- Sodium 0.5.11 → 0.6.0',
        '',
    ].join('\n')
    expect(backend.sources).toHaveBeenCalledWith('instance-a')
    expect((wrapper.get('textarea').element as HTMLTextAreaElement).value).toBe(expected)

    await button(wrapper, 'Copy').trigger('click')
    expect(copy).toHaveBeenCalledWith(expected)
})

it('compares against the marked baseline and renders plain text when chosen', async () => {
    backend.sources.mockResolvedValue(sources())
    const wrapper = await openModal()

    await button(wrapper, 'My baseline').trigger('click')
    await button(wrapper, 'Plain text').trigger('click')

    expect((wrapper.get('textarea').element as HTMLTextAreaElement).value).toBe(
        [
            'Mods',
            '  Added',
            '    Iris 1.8.0',
            '  Removed',
            '    Lithium 0.14',
            '  Updated',
            '    Sodium 0.5.0 → 0.6.0',
            '',
        ].join('\n'),
    )
})

it('saves the edited preview to the file the user picks', async () => {
    backend.sources.mockResolvedValue(sources())
    backend.save.mockResolvedValue('C:/notes/changes.md')
    const wrapper = await openModal()

    await wrapper.get('textarea').setValue('edited notes')
    await button(wrapper, 'Save to file').trigger('click')
    await flushPromises()

    expect(backend.write).toHaveBeenCalledWith('C:/notes/changes.md', 'edited notes')
})

it('marks the current content as a baseline when none exists yet', async () => {
    backend.sources.mockResolvedValueOnce(sources({ pre_update: null, marked: null }))
    backend.sources.mockResolvedValueOnce(
        sources({
            pre_update: null,
            marked: { captured_at: '2026-11-30T10:00:00Z', items: sources().current },
        }),
    )
    backend.mark.mockResolvedValue(undefined)
    const wrapper = await openModal()

    expect(wrapper.text()).toContain('No baseline has been recorded for this instance yet.')
    await button(wrapper, 'Mark current content as baseline').trigger('click')
    await flushPromises()

    expect(backend.mark).toHaveBeenCalledWith('instance-a')
    expect(backend.sources).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('No changes since this baseline.')
})
