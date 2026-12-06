// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { Labrinth } from '@modrinth/api-client'
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { defineComponent, h, reactive, Suspense } from 'vue'

import { get_project_many } from '@/helpers/cache.js'

import Version from './Version.vue'

const route = reactive({ params: { id: 'project', version: 'initial' }, query: {} })
vi.mock('vue-router', () => ({ useRoute: () => route }))
vi.mock('@/helpers/cache.js', () => ({ get_project_many: vi.fn(), get_version_many: vi.fn() }))
vi.mock('@/store/breadcrumbs', () => ({ useBreadcrumbs: () => ({ setName: vi.fn() }) }))
vi.mock('@/components/ui/ResourceReleaseChangelog.vue', () => ({
    default: defineComponent({ setup: () => () => h('p') }),
}))
vi.mock('@modrinth/ui', () => ({
    injectNotificationManager: () => ({ handleError: vi.fn() }),
    Button: defineComponent({
        setup:
            (_, { slots }) =>
            () =>
                h('button', slots.default?.()),
    }),
    ButtonLink: defineComponent({
        setup:
            (_, { slots }) =>
            () =>
                h('a', slots.default?.()),
    }),
    OverflowMenu: defineComponent({ setup: () => () => h('span') }),
    VersionPage: defineComponent({
        props: ['version', 'enrichment', 'enrichmentLoading'],
        setup: (props) => () =>
            h(
                'p',
                JSON.stringify({
                    version: props.version.id,
                    enrichment: props.enrichment,
                    loading: props.enrichmentLoading,
                }),
            ),
    }),
    defineMessage: (value: unknown) => value,
    defineMessages: (value: unknown) => value,
    commonMessages: {},
    useVIntl: () => ({
        formatMessage: (message: { defaultMessage: string }) => message.defaultMessage,
    }),
}))

it('switching release routes preserves the new version’s dependency details when an older response arrives late', async () => {
    let complete!: (value: Labrinth.Projects.v2.Project[]) => void
    vi.mocked(get_project_many)
        .mockImplementationOnce(
            () =>
                new Promise<Labrinth.Projects.v2.Project[]>((resolve) => {
                    complete = resolve
                }),
        )
        .mockResolvedValueOnce([
            { id: 'new-dependency' } as unknown as Labrinth.Projects.v2.Project,
        ])
    const versions = [
        { id: 'initial', name: 'Initial', dependencies: [] },
        { id: 'old', name: 'Old', dependencies: [{ project_id: 'old-dependency' }] },
        { id: 'new', name: 'New', dependencies: [{ project_id: 'new-dependency' }] },
    ]
    const wrapper = mount(
        defineComponent({
            setup: () => () =>
                h(Suspense, null, {
                    default: () =>
                        h(Version, {
                            project: {
                                id: 'project',
                            } as unknown as Labrinth.Projects.v2.Project,
                            versions,
                            members: [],
                            install: () => {},
                            installed: false,
                            installing: false,
                            installedVersion: '',
                        } as never),
                }),
        }),
        { global: { stubs: { RouterLink: true }, directives: { tooltip: {} } } },
    )
    try {
        await flushPromises()
        route.params.version = 'old'
        await flushPromises()
        route.params.version = 'new'
        await flushPromises()
        expect(wrapper.text()).toContain('new-dependency')
        complete([{ id: 'old-dependency' } as unknown as Labrinth.Projects.v2.Project])
        await flushPromises()
        expect(wrapper.text()).toContain('new-dependency')
        expect(wrapper.text()).not.toContain('old-dependency')
        expect(wrapper.text()).toContain('"loading":false')
    } finally {
        wrapper.unmount()
    }
})

it('renders the version before its dependency details arrive', async () => {
    route.params.version = 'with-dependency'
    let complete!: (value: Labrinth.Projects.v2.Project[]) => void
    vi.mocked(get_project_many).mockImplementationOnce(
        () =>
            new Promise<Labrinth.Projects.v2.Project[]>((resolve) => {
                complete = resolve
            }),
    )
    const wrapper = mount(
        defineComponent({
            setup: () => () =>
                h(Suspense, null, {
                    default: () =>
                        h(Version, {
                            project: {
                                id: 'project',
                            } as unknown as Labrinth.Projects.v2.Project,
                            versions: [
                                {
                                    id: 'with-dependency',
                                    name: 'With dependency',
                                    dependencies: [{ project_id: 'slow-dependency' }],
                                },
                            ],
                            members: [],
                            install: () => {},
                            installed: false,
                            installing: false,
                            installedVersion: '',
                        } as never),
                }),
        }),
        { global: { stubs: { RouterLink: true }, directives: { tooltip: {} } } },
    )
    try {
        await flushPromises()
        expect(wrapper.text()).toContain('"version":"with-dependency"')
        expect(wrapper.text()).toContain('"loading":true')
        complete([{ id: 'slow-dependency' } as unknown as Labrinth.Projects.v2.Project])
        await flushPromises()
        expect(wrapper.text()).toContain('slow-dependency')
        expect(wrapper.text()).toContain('"loading":false')
    } finally {
        wrapper.unmount()
    }
})
