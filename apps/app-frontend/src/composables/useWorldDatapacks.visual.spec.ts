// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { createApp, effectScope, ref } from 'vue'

import type { WorldWithDatapacks } from '@/helpers/datapacks'

import { mergeWorldDatapack, useWorldDatapacks } from './useWorldDatapacks'

// The spies come from `vi.hoisted` and are referenced directly: another spec
// in the same browser worker can replace the module export, and a
// `vi.mocked(...)` cast then yields a function without the mock methods
// (`mockResolvedValueOnce is not a function`).
const backend = vi.hoisted(() => ({
    listDatapacks: vi.fn(),
    setDatapackEnabled: vi.fn(),
    deleteDatapack: vi.fn(),
}))

vi.mock('@modrinth/ui', () => ({
    useDebugLogger: () => () => {},
    defineMessage: (message: unknown) => message,
    useVIntl: () => ({
        formatMessage: (message: { defaultMessage: string }) => message.defaultMessage,
    }),
}))
vi.mock('@/helpers/datapacks', () => backend)

beforeEach(() => vi.resetAllMocks())
const scopes: ReturnType<typeof effectScope>[] = []
afterEach(() => scopes.splice(0).forEach((scope) => scope.stop()))

function createState(getInstanceId: () => string, queryClient = new QueryClient()) {
    const scope = effectScope()
    scopes.push(scope)
    const app = createApp({})
    app.use(VueQueryPlugin, { queryClient })
    return app.runWithContext(() => scope.run(() => useWorldDatapacks(getInstanceId)))!
}

const { listDatapacks, setDatapackEnabled } = backend

function world(path = 'world', enabled: boolean | undefined = true): WorldWithDatapacks {
    return {
        type: 'singleplayer',
        path,
        name: path,
        game_mode: 'survival',
        hardcore: false,
        locked: false,
        display_status: 'normal',
        datapacks: [
            { file_name: 'pack.zip', display_name: 'pack', kind: 'zip', enabled, size: 10 },
        ],
    }
}

it('deletes a world datapack while its content snapshot is waiting for a hash', async () => {
    const state = createState(() => 'instance')
    listDatapacks.mockResolvedValueOnce([world()]).mockResolvedValueOnce([])
    await state.loadWorldDatapacks()
    const local = state.worldDatapackItems.value[0]!
    const item = mergeWorldDatapack(local, {
        ...local,
        instanceCapabilities: { ...local.instanceCapabilities!, canDelete: false },
    })

    expect(item.instanceCapabilities?.canDelete).toBe(true)
    await state.deleteWorldDatapackItem(item)
    expect(backend.deleteDatapack).toHaveBeenCalledExactlyOnceWith('instance', 'world', 'pack.zip')
    expect(state.worldDatapackItems.value).toEqual([])
})

it('keeps previous rows and reports failure, including on first load', async () => {
    const state = createState(() => 'instance')
    listDatapacks
        .mockRejectedValueOnce(new Error('offline'))
        .mockResolvedValueOnce([world()])
        .mockRejectedValueOnce(new Error('offline'))
    await state.loadWorldDatapacks()
    expect(state.worldDatapackErrors.value).toEqual(['offline'])
    await state.loadWorldDatapacks()
    expect(state.worldDatapackErrors.value).toEqual([])
    await state.loadWorldDatapacks()
    expect(state.worldDatapackItems.value).toHaveLength(1)
    expect(state.worldDatapackErrors.value).toEqual(['offline'])
})

it('merges successful worlds while preserving failed worlds and disabling unknown state', async () => {
    const state = createState(() => 'instance')
    listDatapacks.mockResolvedValueOnce([world(), world('second')]).mockResolvedValueOnce([
        { ...world(), datapacks: [], read_error: 'denied' },
        world('second', false),
        {
            ...world('third'),
            datapacks: [{ ...world('third').datapacks[0], enabled: undefined }],
            state_error: 'corrupt',
        },
    ])
    await state.loadWorldDatapacks()
    await state.loadWorldDatapacks()
    const items = state.worldDatapackItems.value
    expect(items).toHaveLength(3)
    expect(items[0].instanceCapabilities?.canToggle).toBe(false)
    expect(items[1].enabled).toBe(false)
    expect(items[1].instanceCapabilities?.canToggle).toBe(true)
    expect(items[2].enabled).toBeUndefined()
    expect(items[2].instanceCapabilities?.canToggle).toBe(false)
    await expect(state.toggleWorldDatapackItem(items[2], true)).rejects.toThrow()
    expect(setDatapackEnabled).not.toHaveBeenCalled()
    expect(state.worldDatapackErrors.value).toEqual(['world: denied', 'third: corrupt'])
})

it('discards responses for a different instance and rolls back failed toggles', async () => {
    const instanceId = ref('first')
    const state = createState(() => instanceId.value)
    let complete!: (value: WorldWithDatapacks[]) => void
    listDatapacks
        .mockImplementationOnce(
            () =>
                new Promise((resolve) => {
                    complete = resolve
                }),
        )
        .mockResolvedValueOnce([world('new')])
    const old = state.loadWorldDatapacks()
    instanceId.value = 'second'
    await state.loadWorldDatapacks()
    complete([world('old')])
    await old
    expect(state.worldDatapacks.value.map((entry) => entry.path)).toEqual(['new'])
    setDatapackEnabled.mockRejectedValue(new Error('world locked'))
    await expect(
        state.toggleWorldDatapackItem(state.worldDatapackItems.value[0], false),
    ).rejects.toThrow('world locked')
    expect(state.worldDatapackItems.value[0].enabled).toBe(true)
})

it('restores datapacks across visits and removes an externally deleted file on refresh', async () => {
    const client = new QueryClient()
    const initial = createState(() => 'instance', client)
    listDatapacks
        .mockResolvedValueOnce([world()])
        .mockResolvedValueOnce([{ ...world(), datapacks: [] }])
    await initial.loadWorldDatapacks()

    const returned = createState(() => 'instance', client)
    expect(returned.worldDatapackItems.value).toHaveLength(1)
    await returned.loadWorldDatapacks()
    expect(returned.worldDatapackItems.value).toEqual([])
})
