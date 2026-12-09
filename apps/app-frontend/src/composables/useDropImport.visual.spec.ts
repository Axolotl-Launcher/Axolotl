// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { ClassificationResult } from '@modrinth/ui'
import { beforeEach, expect, it, vi } from 'vitest'
import { computed, ref } from 'vue'

import { syncConfiguredDirectLinks } from '@/helpers/direct-link-sync'
import {
    classifyDroppedItem,
    detectFileLock,
    extractModMetadata,
    resolveGamedirs,
    scanLauncherInstances,
} from '@/helpers/drop'
import { import_instance } from '@/helpers/import.js'
import { type InstallJobSnapshot, wait_for_install_job } from '@/helpers/install'
import {
    add_project_from_path,
    check_symlink_capability,
    get as getInstance,
    import_world_save,
} from '@/helpers/instance'

import { type DropImportOptions, useDropImport } from './useDropImport'

const dropCallbacks = vi.hoisted(() => ({
    onBatchStart: undefined as ((paths: string[]) => void) | undefined,
    onImportStart: undefined as
        ((type: string, classification: ClassificationResult) => void) | undefined,
}))

vi.mock('@tauri-apps/plugin-os', () => ({ type: async () => 'windows' }))
vi.mock('@modrinth/ui', () => ({
    useDebugLogger: () => vi.fn(),
    useGlobalDrop: (options: {
        onBatchStart: (paths: string[]) => void
        onImportStart: (type: string, classification: ClassificationResult) => void
    }) => {
        dropCallbacks.onBatchStart = options.onBatchStart
        dropCallbacks.onImportStart = options.onImportStart
        return { isDragging: ref(false), isProcessing: ref(false), finishBatch: vi.fn() }
    },
    useInstanceContext: () => ({ isInInstance: ref(false), instanceId: ref(null) }),
    useVIntl: () => ({
        formatMessage: (message: { defaultMessage: string }) => message.defaultMessage,
    }),
}))
vi.mock('@/helpers/direct-link-sync', () => ({ syncConfiguredDirectLinks: vi.fn() }))
vi.mock('@/helpers/drop', () => ({
    classifyDroppedItem: vi.fn(),
    classifyDroppedItemWithExtraction: vi.fn(),
    detectFileLock: vi.fn(),
    extractModMetadata: vi.fn(),
    extractZipToTemp: vi.fn(),
    lookupModHash: vi.fn(),
    removeTempDir: vi.fn(),
    resolveGamedirs: vi.fn(),
    scanLauncherInstances: vi.fn(),
}))
vi.mock('@/helpers/import.js', () => ({ import_instance: vi.fn() }))
vi.mock('@/helpers/install', () => ({
    install_create_modpack_instance: vi.fn(),
    install_job_cancel: vi.fn(),
    wait_for_install_job: vi.fn(),
}))
vi.mock('@/helpers/instance', () => ({
    add_project_from_path: vi.fn(),
    check_symlink_capability: vi.fn(),
    get: vi.fn(),
    import_world_save: vi.fn(),
    install_datapack_to_world: vi.fn(),
    list: vi.fn(),
}))
vi.mock('@/helpers/instance-icons', () => ({ getDisplayInstanceIcon: vi.fn() }))

beforeEach(() => {
    vi.resetAllMocks()
    localStorage.removeItem('axolotl-minecraft-directories')
})

function setup() {
    const addNotification = vi.fn(() => ({ id: 'notification' }))
    const installModpackFromPath = vi.fn<DropImportOptions['installModpackFromPath']>()
    const push = vi.fn()
    const flow = useDropImport({
        notificationManager: { addNotification, removeNotification: vi.fn() },
        popupNotificationManager: { addPopupNotification: vi.fn() },
        onSkinsPage: computed(() => false),
        onSchematicWorkshopPage: computed(() => false),
        onSettingsPage: computed(() => false),
        isSchematicFile: () => false,
        fileDrop: vi.fn(),
        trackEvent: vi.fn(),
        router: { push },
        contentInstall: {
            incompatibilityWarningVersions: ref([]),
            incompatibilityWarningCurrentGameVersion: ref(''),
            incompatibilityWarningCurrentLoader: ref(''),
            incompatibilityWarningProjectType: ref(''),
            incompatibilityWarningProjectName: ref(''),
            incompatibilityWarningMessage: ref(''),
            incompatibilityWarningInstalling: ref(false),
        },
        installModpackFromPath,
    } as unknown as DropImportOptions)
    const showImportMethods = vi.fn()
    flow.confirmDropModal.value = { show: vi.fn(), hide: vi.fn().mockResolvedValue(undefined) }
    flow.symlinkCardsModal.value = { show: showImportMethods, hide: vi.fn() }
    return { flow, showImportMethods, addNotification, installModpackFromPath, push }
}

it('provides localized folder guidance for file-picker imports without rewriting other reasons', () => {
    const { flow } = setup()

    expect(flow.unknownTitleMessage('folder_has_no_importable_content')).toBe(
        'Cannot import folder',
    )
    expect(flow.unknownReasonMessage('folder_has_no_importable_content')).toBe(
        'No valid game instance or supported content was found in this folder. Choose another folder.',
    )
    expect(flow.unknownTitleMessage('Unsupported file: notes.txt')).toBe('Unknown file type')
    expect(flow.unknownReasonMessage('Unsupported file: notes.txt')).toBe(
        'Unsupported file: notes.txt',
    )
    expect(flow.unknownReasonMessage('Permission denied')).toBe('Permission denied')
    expect(flow.unknownReasonMessage('Archive nesting too deep')).toBe(
        'The archive is nested too deeply to analyze. Unpack it to a folder and try again.',
    )
})

it('reports an unrecognized dropped folder without opening an import confirmation', () => {
    const { flow, addNotification } = setup()

    dropCallbacks.onImportStart!('unknown', {
        item_type: 'unknown',
        file_path: 'C:/Downloads/empty-folder',
        reason: 'folder_has_no_importable_content',
    })

    expect(addNotification).toHaveBeenCalledWith({
        title: 'Cannot import folder',
        text: 'No valid game instance or supported content was found in this folder. Choose another folder.',
        type: 'error',
    })
    expect(flow.confirmDropModal.value?.show).not.toHaveBeenCalled()
    expect(import_instance).not.toHaveBeenCalled()
})

it('explains how to recover when a launcher folder contains no valid instances', async () => {
    const { flow, showImportMethods, addNotification } = setup()
    flow.dropClassification.value = {
        item_type: 'launcher',
        launcher_type: 'Generic',
        base_path: 'C:/Downloads/.minecraft',
    }
    vi.mocked(scanLauncherInstances).mockResolvedValue([])

    await flow.handleDropConfirm('instance')

    expect(addNotification).toHaveBeenCalledWith({
        title: 'No instances found',
        text: 'No valid game instance was found in this folder. Choose a launcher folder or a .minecraft folder containing a game version.',
        type: 'warning',
    })
    expect(flow.scanningInstances.value).toBe(false)
    expect(showImportMethods).not.toHaveBeenCalled()
    expect(import_instance).not.toHaveBeenCalled()
})

it('keeps real launcher scan failures separate from empty folder guidance', async () => {
    const { flow, addNotification } = setup()
    flow.dropClassification.value = {
        item_type: 'launcher',
        launcher_type: 'Generic',
        base_path: 'C:/Downloads/.minecraft',
    }
    vi.mocked(scanLauncherInstances).mockRejectedValue(new Error('Permission denied'))

    await flow.handleDropConfirm('instance')

    expect(addNotification).toHaveBeenCalledWith({
        title: 'Failed to scan for instances',
        text: 'Permission denied',
        type: 'error',
    })
    expect(flow.scanningInstances.value).toBe(false)
    expect(import_instance).not.toHaveBeenCalled()
})

it('gives the same folder guidance for unrecognized and empty launcher folders in a batch', async () => {
    const { flow } = setup()
    const paths = ['C:/Downloads/empty-folder', 'C:/Downloads/.minecraft']
    vi.mocked(classifyDroppedItem).mockResolvedValue({
        item_type: 'unknown',
        file_path: paths[0],
        reason: 'folder_has_no_importable_content',
    })
    vi.mocked(scanLauncherInstances).mockResolvedValue([])

    dropCallbacks.onBatchStart!(paths)
    const scannedItems = flow.batchItems.value
    await vi.waitFor(() => expect(flow.batchPhase.value).toBe('idle'))

    expect(scannedItems.map((item) => item.scanState)).toEqual(['skipped', 'skipped'])
    expect(scannedItems.map((item) => item.reason)).toEqual([
        'No valid game instance or supported content was found in this folder. Choose another folder.',
        'No valid game instance was found in this folder. Choose a launcher folder or a .minecraft folder containing a game version.',
    ])
    expect(import_instance).not.toHaveBeenCalled()
})

const inspectedMod = (metadata: string | null, sha256 = 'a'.repeat(64)) => ({ metadata, sha256 })

it('waits for consent before installing a mod without metadata', async () => {
    const { flow, addNotification } = setup()
    const show = vi.fn()
    flow.unknownModModal.value = { show, hide: flow.cancelUnknownMod }
    flow.pendingInstall.value = { type: 'mod', filePath: 'C:/Downloads/Arcana.jar' }
    vi.mocked(extractModMetadata).mockResolvedValueOnce(inspectedMod(null))
    vi.mocked(detectFileLock).mockResolvedValueOnce([])

    const installation = flow.handleGenericInstall('instance')
    await vi.waitFor(() => expect(show).toHaveBeenCalledOnce())
    expect(flow.unknownModFiles.value[0]?.name).toBe('Arcana.jar')
    expect(detectFileLock).toHaveBeenCalledExactlyOnceWith('C:/Downloads/Arcana.jar')
    expect(add_project_from_path).not.toHaveBeenCalled()
    flow.confirmUnknownMod()
    await installation
    expect(add_project_from_path).toHaveBeenCalledExactlyOnceWith(
        'instance',
        'C:/Downloads/Arcana.jar',
        'mod',
        undefined,
        inspectedMod(null).sha256,
    )
    expect(addNotification).toHaveBeenCalledWith(expect.objectContaining({ type: 'success' }))
})

it('skips a mod when the warning is dismissed', async () => {
    const { flow, addNotification } = setup()
    const show = vi.fn(flow.cancelUnknownMod)
    flow.unknownModModal.value = { show, hide: vi.fn() }
    flow.pendingInstall.value = { type: 'mod', filePath: 'C:/Downloads/mod.jar' }
    vi.mocked(extractModMetadata).mockResolvedValueOnce(inspectedMod(null))
    vi.mocked(detectFileLock).mockResolvedValueOnce([])
    await flow.handleGenericInstall('instance')
    expect(add_project_from_path).not.toHaveBeenCalled()
    expect(addNotification).not.toHaveBeenCalled()
    expect(show).toHaveBeenCalledOnce()
})

it.each(['locked', 'failed'])(
    'blocks an unverified mod when lock detection is %s',
    async (result) => {
        const { flow, addNotification } = setup()
        const show = vi.fn()
        flow.unknownModModal.value = { show, hide: vi.fn() }
        flow.pendingInstall.value = { type: 'mod', filePath: 'C:/Downloads/mod.jar' }
        vi.mocked(extractModMetadata).mockResolvedValueOnce(inspectedMod(null))
        if (result === 'locked')
            vi.mocked(detectFileLock).mockResolvedValueOnce([
                { pid: 1, name: 'java', path: 'java.exe', start_time: null },
            ])
        else vi.mocked(detectFileLock).mockRejectedValueOnce(new Error('Lock check failed'))
        await flow.handleGenericInstall('instance')
        expect(show).not.toHaveBeenCalled()
        expect(add_project_from_path).not.toHaveBeenCalled()
        expect(addNotification).toHaveBeenCalledWith(expect.objectContaining({ type: 'error' }))
    },
)

it.each([
    { loader: 'fabric' },
    { minecraft_version: 'unrecognized declaration', loader: 'fabric' },
])('imports a mod with unknown compatibility without a conflict prompt: %j', async (metadata) => {
    const { flow, addNotification } = setup()
    const show = vi.fn()
    flow.incompatibilityWarningModal.value = { show }
    flow.pendingInstall.value = { type: 'mod', filePath: 'C:/Downloads/mod.jar' }
    vi.mocked(extractModMetadata).mockResolvedValue(
        inspectedMod(metadata ? JSON.stringify(metadata) : null),
    )
    vi.mocked(getInstance).mockResolvedValue({
        id: 'instance',
        game_version: '1.21.1',
        loader: 'fabric',
    } as Awaited<ReturnType<typeof getInstance>>)

    await flow.handleGenericInstall('instance')

    expect(show).not.toHaveBeenCalled()
    expect(flow.pendingDropIncompatibility.value).toBeNull()
    expect(add_project_from_path).toHaveBeenCalledExactlyOnceWith(
        'instance',
        'C:/Downloads/mod.jar',
        'mod',
        undefined,
        inspectedMod(null).sha256,
    )
    expect(addNotification).toHaveBeenCalledWith(expect.objectContaining({ type: 'success' }))
})

it.each([{ minecraft_version: '1.20.1' }, { loader: 'forge' }])(
    'still prompts for an explicitly incompatible mod while the other dimension is unknown: %j',
    async (metadata) => {
        const { flow } = setup()
        const show = vi.fn()
        flow.incompatibilityWarningModal.value = { show }
        flow.pendingInstall.value = { type: 'mod', filePath: 'C:/Downloads/mod.jar' }
        vi.mocked(extractModMetadata).mockResolvedValue(inspectedMod(JSON.stringify(metadata)))
        vi.mocked(getInstance).mockResolvedValue({
            id: 'instance',
            game_version: '1.21.1',
            loader: 'fabric',
        } as Awaited<ReturnType<typeof getInstance>>)

        await flow.handleGenericInstall('instance')

        expect(show).toHaveBeenCalledOnce()
        expect(flow.pendingDropIncompatibility.value).toMatchObject({
            filePath: 'C:/Downloads/mod.jar',
            instId: 'instance',
        })
        expect(add_project_from_path).not.toHaveBeenCalled()
    },
)

it.each(['D:\\Minecraft\\.minecraft\\versions\\1.21.1', '/games/.minecraft/versions/1.21.1/'])(
    'opens import methods for the selected version directory %s',
    async (path) => {
        const { flow, showImportMethods, addNotification } = setup()
        flow.dropFilePath.value = path
        flow.dropClassification.value = {
            item_type: 'launcher',
            launcher_type: 'Generic',
            base_path: path,
        }
        vi.mocked(scanLauncherInstances).mockResolvedValue([
            {
                launcherType: 'Generic',
                launcherName: 'Generic',
                instances: [{ name: '1.21.1', path, version: '1.21.1', loader: 'fabric' }],
            },
        ])

        await flow.handleDropConfirm('instance')

        expect(scanLauncherInstances).toHaveBeenCalledWith('Generic', path)
        expect(resolveGamedirs).not.toHaveBeenCalled()
        expect(check_symlink_capability).not.toHaveBeenCalled()
        expect(syncConfiguredDirectLinks).not.toHaveBeenCalled()
        expect(showImportMethods).toHaveBeenCalledWith(
            expect.objectContaining({
                instances: [expect.objectContaining({ name: '1.21.1', path })],
            }),
        )
        expect(addNotification).not.toHaveBeenCalled()
        expect(flow.scanningInstances.value).toBe(false)

        vi.mocked(import_instance).mockResolvedValue({
            job_id: 'import-job',
        } as InstallJobSnapshot)
        vi.mocked(wait_for_install_job).mockResolvedValue({} as InstallJobSnapshot)
        await flow.onSymlinkMethodConfirmed(false)
        expect(import_instance).toHaveBeenCalledWith(
            'Generic',
            path,
            '1.21.1',
            false,
            path,
            undefined,
            undefined,
            undefined,
            null,
        )
        expect(wait_for_install_job).toHaveBeenCalledWith('import-job')
        expect(addNotification).toHaveBeenCalledWith(expect.objectContaining({ type: 'success' }))
    },
)

it('imports a chosen instance candidate without falling through to content installation', async () => {
    const { flow, showImportMethods } = setup()
    const path = 'D:\\Minecraft\\.minecraft\\versions\\1.21.1'
    flow.dropFilePath.value = path
    flow.dropClassification.value = {
        item_type: 'multiple',
        file_path: path,
        choices: [{ itemType: 'instance' }, { itemType: 'world_save' }],
    }
    vi.mocked(scanLauncherInstances).mockResolvedValue([
        {
            launcherType: 'Generic',
            launcherName: 'Generic',
            instances: [{ name: '1.21.1', path, version: '1.21.1', loader: '' }],
        },
    ])

    await flow.handleDropConfirm('instance')

    expect(scanLauncherInstances).toHaveBeenCalledWith('Generic', path)
    expect(showImportMethods).toHaveBeenCalledOnce()
})

it('previews the chosen modpack instead of its parent folder and keeps the choices on failure', async () => {
    const { flow, installModpackFromPath, push } = setup()
    const folder = 'D:/Downloads/Packs'
    const archive = `${folder}/Example.zip`
    const classification: ClassificationResult = {
        item_type: 'multiple',
        file_path: folder,
        choices: [
            { itemType: 'modpack', filePath: archive },
            { itemType: 'world_save', filePath: `${folder}/World` },
        ],
    }
    const preview = Promise.withResolvers<boolean>()
    installModpackFromPath.mockReturnValueOnce(preview.promise).mockResolvedValueOnce(true)
    dropCallbacks.onImportStart!('content', classification)

    expect(flow.confirmDropModal.value?.show).toHaveBeenCalledOnce()
    expect(installModpackFromPath).not.toHaveBeenCalled()

    const confirmation = flow.handleConfirmDropConfirm('modpack', undefined, archive)
    expect(flow.confirmingDroppedModpack.value).toBe(true)
    await flow.handleConfirmDropConfirm('modpack', undefined, archive)
    preview.resolve(false)
    await confirmation

    expect(installModpackFromPath).toHaveBeenCalledExactlyOnceWith(archive, 'Example.zip', {
        persistUntilDone: true,
    })
    expect(flow.dropClassification.value).toEqual(classification)
    expect(flow.confirmingDroppedModpack.value).toBe(false)
    expect(flow.confirmDropModal.value?.hide).not.toHaveBeenCalled()
    expect(push).not.toHaveBeenCalled()

    await flow.handleConfirmDropConfirm('modpack', undefined, archive)

    expect(flow.dropClassification.value).toBeNull()
    expect(flow.confirmDropModal.value?.hide).toHaveBeenCalledOnce()
    expect(push).toHaveBeenCalledExactlyOnceWith('/library')
})

it('imports only the chosen shared-root version using its metadata directory', async () => {
    const { flow, showImportMethods } = setup()
    const root = 'D:/Games/.minecraft'
    const versionPath = `${root}/versions/1.20.1`
    vi.mocked(import_instance).mockResolvedValue({ job_id: 'shared-copy' } as InstallJobSnapshot)
    vi.mocked(wait_for_install_job).mockResolvedValue({} as InstallJobSnapshot)

    await flow.onImportSelected([
        {
            launcherType: 'PCL2CE',
            launcherName: 'PCL CE',
            instances: [{ name: '1.20.1', path: root, versionPath, compatibleMode: true }],
        },
    ])
    expect(showImportMethods).toHaveBeenCalledWith({
        instances: [
            expect.objectContaining({
                name: '1.20.1',
                path: versionPath,
                basePath: root,
                versionPath,
            }),
        ],
    })
    await flow.onSymlinkMethodConfirmed([
        { instanceName: '1.20.1', instancePath: versionPath, symlink: false },
    ])
    expect(import_instance).toHaveBeenCalledExactlyOnceWith(
        'PCL2CE',
        root,
        '1.20.1',
        false,
        versionPath,
        undefined,
        undefined,
        undefined,
        null,
    )
})

it('uses copy for new GUI imports even if an old method choice still carries link settings', async () => {
    const { flow } = setup()
    const path = 'D:\\Minecraft\\.minecraft\\versions\\1.21.1'
    flow.dropFilePath.value = path
    flow.dropClassification.value = {
        item_type: 'launcher',
        launcher_type: 'Generic',
        base_path: path,
    }
    vi.mocked(scanLauncherInstances).mockResolvedValue([
        {
            launcherType: 'Generic',
            launcherName: 'Generic',
            instances: [{ name: '1.21.1', path, version: '1.21.1', loader: '' }],
        },
    ])
    vi.mocked(import_instance).mockResolvedValue({ job_id: 'copy-job' } as InstallJobSnapshot)

    await flow.handleDropConfirm('instance')
    await flow.onSymlinkMethodConfirmed([
        { instanceName: '1.21.1', instancePath: path, symlink: true, gameDirOverride: path },
    ])

    expect(import_instance).toHaveBeenCalledWith(
        'Generic',
        path,
        '1.21.1',
        false,
        path,
        undefined,
        undefined,
        undefined,
        null,
    )
})

it('shows a scan error when the selected version cannot be read', async () => {
    const { flow, showImportMethods, addNotification } = setup()
    const path = 'D:\\Minecraft\\.minecraft\\versions\\1.21.1'
    flow.dropFilePath.value = path
    flow.dropClassification.value = {
        item_type: 'launcher',
        launcher_type: 'Generic',
        base_path: path,
    }
    vi.mocked(scanLauncherInstances).mockRejectedValue(new Error('Cannot read version directory'))

    await flow.handleDropConfirm('instance')

    expect(showImportMethods).not.toHaveBeenCalled()
    expect(addNotification).toHaveBeenCalledWith(
        expect.objectContaining({ type: 'error', text: 'Cannot read version directory' }),
    )
    expect(flow.scanningInstances.value).toBe(false)
})

it.each(['instance'])(
    'converts a Minecraft root through %s without adding a watched directory',
    async (type) => {
        const { flow, showImportMethods } = setup()
        const path = 'D:\\Minecraft\\.minecraft'
        flow.dropFilePath.value = path
        flow.dropClassification.value = {
            item_type: 'launcher',
            launcher_type: 'Generic',
            base_path: path,
        }
        vi.mocked(scanLauncherInstances).mockResolvedValue([
            {
                launcherType: 'Generic',
                launcherName: 'Generic',
                instances: [
                    {
                        name: '1.21.1',
                        path: `${path}\\versions\\1.21.1`,
                        version: '1.21.1',
                        loader: '',
                    },
                ],
            },
        ])

        await flow.handleDropConfirm(type)

        expect(scanLauncherInstances).toHaveBeenCalledWith('Generic', path)
        expect(resolveGamedirs).not.toHaveBeenCalled()
        expect(syncConfiguredDirectLinks).not.toHaveBeenCalled()
        expect(showImportMethods).toHaveBeenCalledOnce()
        vi.mocked(import_instance).mockResolvedValue({
            job_id: 'root-import-job',
        } as InstallJobSnapshot)
        await flow.onSymlinkMethodConfirmed(false)
        expect(import_instance).toHaveBeenCalledWith(
            'Generic',
            path,
            '1.21.1',
            false,
            `${path}\\versions\\1.21.1`,
            undefined,
            undefined,
            undefined,
            null,
        )
        expect(wait_for_install_job).toHaveBeenCalledWith('root-import-job')
    },
)

it('adds the root only after accepting the prompt and preserves configured root modes', async () => {
    const { flow, showImportMethods, addNotification } = setup()
    const path = 'D:\\Minecraft\\.minecraft'
    flow.dropFilePath.value = path
    flow.dropClassification.value = {
        item_type: 'launcher',
        launcher_type: 'Generic',
        base_path: path,
    }
    const existing = { path: 'D:\\Existing\\.minecraft', mode: 'shared' }
    localStorage.setItem('axolotl-minecraft-directories', JSON.stringify([existing]))
    vi.mocked(syncConfiguredDirectLinks).mockResolvedValue({
        imported: 1,
        updated: 0,
        removed: 0,
        missing: 0,
        errors: [],
    })

    await flow.handleDropConfirm('dot_minecraft')

    expect(syncConfiguredDirectLinks).toHaveBeenCalledWith([existing, { path, mode: 'automatic' }])
    expect(JSON.parse(localStorage.getItem('axolotl-minecraft-directories')!)).toEqual([
        existing,
        { path, mode: 'automatic' },
    ])
    expect(scanLauncherInstances).not.toHaveBeenCalled()
    expect(import_instance).not.toHaveBeenCalled()
    expect(showImportMethods).not.toHaveBeenCalled()
    expect(addNotification).toHaveBeenCalledWith(expect.objectContaining({ type: 'success' }))
})

it('reports failed folder additions without saving the directory or reporting success', async () => {
    const { flow, addNotification } = setup()
    flow.dropFilePath.value = 'D:\\Minecraft\\.minecraft'
    vi.mocked(syncConfiguredDirectLinks).mockRejectedValue(new Error('Cannot read game directory'))

    await flow.handleDropConfirm('dot_minecraft')

    expect(localStorage.getItem('axolotl-minecraft-directories')).toBeNull()
    expect(addNotification).toHaveBeenCalledWith(
        expect.objectContaining({ type: 'error', text: 'Cannot read game directory' }),
    )
    expect(flow.scanningInstances.value).toBe(false)
})

it('expands batch Minecraft roots and version directories into native import candidates', async () => {
    const { flow, showImportMethods } = setup()
    const paths = ['D:\\Minecraft\\.minecraft', 'D:\\Other\\.minecraft\\versions\\1.21.1']
    vi.mocked(classifyDroppedItem).mockImplementation(async (path) => ({
        item_type: 'launcher',
        launcher_type: 'Generic',
        base_path: path,
    }))
    vi.mocked(scanLauncherInstances).mockImplementation(async (_, path) => [
        {
            launcherType: 'Generic',
            launcherName: 'Generic',
            instances: [
                {
                    name: '1.21.1',
                    path: path.endsWith('.minecraft') ? `${path}\\versions\\1.21.1` : path,
                    version: '1.21.1',
                    loader: '',
                },
            ],
        },
    ])

    dropCallbacks.onBatchStart!(paths)
    await vi.waitFor(() => expect(showImportMethods).toHaveBeenCalledOnce())

    expect(scanLauncherInstances).toHaveBeenCalledTimes(2)
    expect(resolveGamedirs).not.toHaveBeenCalled()
    expect(syncConfiguredDirectLinks).not.toHaveBeenCalled()
    expect(flow.batchItems.value.filter((item) => item.itemType === 'instance')).toHaveLength(2)
    expect(showImportMethods).toHaveBeenCalledOnce()
    flow.cancelBatchScan()
})

it.each([
    ['Metadata unavailable', 0],
    ['Network error (os error 32)', 0],
    ['I/O error: Not found (os error 2)', 0],
    ['I/O error: Sharing violation (os error 32)', 1],
    ["Failed to read 'C:/Downloads/mod.jar': Sharing violation (os error 32)", 1],
    ["Failed to inspect 'C:/Downloads/mod.jar': Access denied (os error 5)", 1],
    ['I/O error: Access denied (os error 5)\n\nFile locked by:\n  PID 123 - java.exe', 0],
] as const)('preserves the import error and limits lock checks: %s', async (message, calls) => {
    const { flow, addNotification } = setup()
    flow.pendingInstall.value = { type: 'mod', filePath: 'C:/Downloads/mod.jar' }
    vi.mocked(extractModMetadata).mockRejectedValueOnce({ field_name: 'Theseus', message })
    vi.mocked(detectFileLock).mockRejectedValueOnce(new Error('Lock check failed'))

    await flow.handleGenericInstall('instance')

    expect(detectFileLock).toHaveBeenCalledTimes(calls)
    expect(addNotification).toHaveBeenCalledWith(
        expect.objectContaining({ type: 'error', text: message }),
    )
})

it.each(['keep all', 'remove one', 'cancel'] as const)(
    'reviews all unknown mods together: %s',
    async (decision) => {
        const { flow } = setup()
        const paths = [
            'C:/Downloads/first.jar',
            'C:/Downloads/second.jar',
            'C:/Downloads/known.jar',
            'C:/Downloads/locked.jar',
        ]
        vi.mocked(classifyDroppedItem).mockImplementation(async (path) => ({
            item_type: 'mod' as const,
            file_path: path,
        }))
        vi.mocked(extractModMetadata).mockImplementation(async (path) =>
            inspectedMod(path === paths[2] ? '{}' : null, String(paths.indexOf(path)).repeat(64)),
        )
        vi.mocked(detectFileLock).mockImplementation(async (path) =>
            path === paths[3] ? [{ pid: 1, name: 'java', path: 'java.exe', start_time: null }] : [],
        )
        const show = vi.fn()
        flow.unknownModModal.value = { show, hide: flow.cancelUnknownMod }

        dropCallbacks.onBatchStart!(paths)
        const items = flow.batchItems.value
        await vi.waitFor(() => expect(flow.batchPhase.value).toBe('picking-instance'))
        await flow.handleGenericInstall('instance')
        await flow.handleConfirmDropConfirm('mod')
        await vi.waitFor(() => expect(show).toHaveBeenCalledOnce())
        expect(flow.unknownModFiles.value.map((file) => file.name)).toEqual([
            'first.jar',
            'second.jar',
        ])
        expect(add_project_from_path).not.toHaveBeenCalled()

        if (decision === 'remove one') flow.removeUnknownMod(items[0].id)
        if (decision === 'cancel') flow.cancelUnknownMod()
        else flow.confirmUnknownMod()

        await vi.waitFor(() => expect(flow.batchPhase.value).toBe('idle'))
        expect(show).toHaveBeenCalledOnce()
        expect(items.map((item) => item.installState)).toEqual([
            decision === 'keep all' ? 'success' : 'skipped',
            decision === 'cancel' ? 'skipped' : 'success',
            'success',
            'failed',
        ])
        const installed = vi.mocked(add_project_from_path).mock.calls.map(([, path]) => path)
        for (const [, path, , , hash] of vi.mocked(add_project_from_path).mock.calls) {
            expect(hash).toBe(String(paths.indexOf(path)).repeat(64))
        }
        expect(installed).toEqual(
            paths.slice(decision === 'keep all' ? 0 : decision === 'remove one' ? 1 : 2, 3),
        )
    },
)

it('queues a second unknown mod while the first waits for confirmation', async () => {
    const { flow } = setup()
    const paths = ['C:/Downloads/first.jar', 'C:/Downloads/second.jar']
    const show = vi.fn()
    flow.unknownModModal.value = { show, hide: flow.cancelUnknownMod }
    vi.mocked(extractModMetadata).mockResolvedValue(inspectedMod(null))
    vi.mocked(detectFileLock).mockResolvedValue([])

    flow.pendingInstall.value = { type: 'mod', filePath: paths[0] }
    const first = flow.handleGenericInstall('instance')
    await vi.waitFor(() => expect(show).toHaveBeenCalledOnce())
    flow.pendingInstall.value = { type: 'mod', filePath: paths[1] }
    const second = flow.handleGenericInstall('instance')
    await vi.waitFor(() => expect(detectFileLock).toHaveBeenCalledTimes(2))
    expect(flow.unknownModFiles.value[0]?.name).toBe('first.jar')
    expect(show).toHaveBeenCalledOnce()
    flow.cancelUnknownMod()
    // The old dialog can still receive input during its close transition.
    await new Promise<void>((resolve) => queueMicrotask(resolve))
    expect(show).toHaveBeenCalledOnce()
    flow.confirmUnknownMod()
    expect(add_project_from_path).not.toHaveBeenCalled()
    flow.finishUnknownModClose()
    await vi.waitFor(() => expect(show).toHaveBeenCalledTimes(2))
    expect(flow.unknownModFiles.value[0]?.name).toBe('second.jar')
    expect(add_project_from_path).not.toHaveBeenCalled()
    flow.confirmUnknownMod()
    await Promise.all([first, second])
    expect(add_project_from_path).toHaveBeenCalledExactlyOnceWith(
        'instance',
        paths[1],
        'mod',
        undefined,
        inspectedMod(null).sha256,
    )
})

it('stops the whole batch when it is cancelled during list review', async () => {
    const { flow } = setup()
    const paths = ['C:/Downloads/first.jar', 'C:/Downloads/second.jar']
    vi.mocked(classifyDroppedItem).mockImplementation(async (path) => ({
        item_type: 'mod' as const,
        file_path: path,
    }))
    vi.mocked(extractModMetadata).mockResolvedValue(inspectedMod(null))
    vi.mocked(detectFileLock).mockResolvedValue([])
    const show = vi.fn()
    flow.unknownModModal.value = { show, hide: flow.cancelUnknownMod }
    dropCallbacks.onBatchStart!(paths)
    const items = flow.batchItems.value
    await vi.waitFor(() => expect(flow.batchPhase.value).toBe('picking-instance'))
    await flow.handleGenericInstall('instance')
    await flow.handleConfirmDropConfirm('mod')
    await vi.waitFor(() => expect(show).toHaveBeenCalledOnce())
    expect(flow.unknownModFiles.value).toHaveLength(2)

    flow.cancelBatchScan()

    await vi.waitFor(() => expect(flow.batchPhase.value).toBe('idle'))
    expect(items.every((item) => item.installState !== 'processing')).toBe(true)
    expect(show).toHaveBeenCalledOnce()
    expect(add_project_from_path).not.toHaveBeenCalled()
})

it.each(['installed', 'failed'] as const)(
    'records an in-flight write after batch cancellation: %s',
    async (outcome) => {
        const { flow } = setup()
        const paths = ['C:/Downloads/first.jar', 'C:/Downloads/second.jar']
        vi.mocked(classifyDroppedItem).mockImplementation(async (path) => ({
            item_type: 'mod' as const,
            file_path: path,
        }))
        vi.mocked(extractModMetadata).mockResolvedValue(inspectedMod('{}'))
        let finishWrite!: () => void
        vi.mocked(add_project_from_path).mockReturnValueOnce(
            new Promise((resolve, reject) => {
                finishWrite = () =>
                    outcome === 'installed' ? resolve(paths[0]) : reject(new Error('Write failed'))
            }),
        )
        dropCallbacks.onBatchStart!(paths)
        const items = flow.batchItems.value
        await vi.waitFor(() => expect(flow.batchPhase.value).toBe('picking-instance'))
        await flow.handleGenericInstall('instance')
        await flow.handleConfirmDropConfirm('mod')
        await vi.waitFor(() => expect(add_project_from_path).toHaveBeenCalledOnce())

        expect(items[0].installState).toBe('processing')
        flow.cancelBatchScan()
        finishWrite()

        await vi.waitFor(() => expect(flow.batchPhase.value).toBe('idle'))
        expect(items[0].installState).toBe(outcome === 'installed' ? 'success' : 'skipped')
        expect(add_project_from_path).toHaveBeenCalledOnce()
    },
)

it('finishes a cancelled batch before its pending metadata check returns', async () => {
    const { flow } = setup()
    const paths = ['C:/Downloads/first.jar', 'C:/Downloads/second.jar']
    vi.mocked(classifyDroppedItem).mockImplementation(async (path) => ({
        item_type: 'mod' as const,
        file_path: path,
    }))
    let finishInspection!: () => void
    vi.mocked(extractModMetadata).mockReturnValueOnce(
        new Promise((resolve) => {
            finishInspection = () => resolve(inspectedMod('{}'))
        }),
    )
    const show = vi.fn()
    flow.unknownModModal.value = { show, hide: vi.fn() }
    dropCallbacks.onBatchStart!(paths)
    await vi.waitFor(() => expect(flow.batchPhase.value).toBe('picking-instance'))
    await flow.handleGenericInstall('instance')
    await flow.handleConfirmDropConfirm('mod')
    await vi.waitFor(() => expect(extractModMetadata).toHaveBeenCalledOnce())

    flow.cancelBatchScan()

    await vi.waitFor(() => expect(flow.batchPhase.value).toBe('idle'))
    finishInspection()
    await Promise.resolve()
    expect(extractModMetadata).toHaveBeenCalledOnce()
    expect(show).not.toHaveBeenCalled()
    expect(add_project_from_path).not.toHaveBeenCalled()
})

it('keeps a completed world import successful when a batch is cancelled during its write', async () => {
    const { flow } = setup()
    const paths = ['C:/Downloads/first.zip', 'C:/Downloads/second.zip']
    vi.mocked(classifyDroppedItem).mockImplementation(async (path) => ({
        item_type: 'world_save' as const,
        file_path: path,
    }))
    let finishImport!: () => void
    vi.mocked(import_world_save).mockReturnValueOnce(
        new Promise((resolve) => {
            finishImport = () => resolve()
        }),
    )
    dropCallbacks.onBatchStart!(paths)
    const items = flow.batchItems.value
    await vi.waitFor(() => expect(flow.batchPhase.value).toBe('picking-instance'))
    await flow.handleGenericInstall('instance')
    await flow.handleConfirmDropConfirm('world_save')
    await vi.waitFor(() => expect(import_world_save).toHaveBeenCalledOnce())
    expect(items[0].installState).toBe('processing')
    flow.cancelBatchScan()
    finishImport()
    await vi.waitFor(() => expect(flow.batchPhase.value).toBe('idle'))

    expect(items[0].installState).toBe('success')
    expect(import_world_save).toHaveBeenCalledOnce()
})

it.each([
    [
        'ModFileChanged',
        'The mod file changed after inspection',
        'The mod file changed after inspection. Drop it again to review the current file.',
    ],
    [
        'ModSnapshotFailed',
        'Failed to write temporary snapshot',
        'The launcher could not prepare the mod file for installation. Check that the file is accessible and try again.',
    ],
])('shows a user-facing message for the native %s error', async (field_name, message, expected) => {
    const { flow, addNotification } = setup()
    flow.pendingInstall.value = { type: 'mod', filePath: 'C:/Downloads/mod.jar' }
    vi.mocked(extractModMetadata).mockResolvedValueOnce(inspectedMod('{}'))
    vi.mocked(add_project_from_path).mockRejectedValueOnce({ field_name, message })

    await flow.handleGenericInstall('instance')

    expect(addNotification).toHaveBeenCalledWith(
        expect.objectContaining({ type: 'error', text: expected }),
    )
})

it('shows the same file-changed message when proceeding after a compatibility warning', async () => {
    const { flow, addNotification } = setup()
    flow.pendingDropIncompatibility.value = {
        filePath: 'C:/Downloads/mod.jar',
        instId: 'instance',
        type: 'mod',
        instVersion: '1.21.1',
        instLoader: 'fabric',
        meta: null,
        modrinthLookup: null,
        expectedSha256: inspectedMod(null).sha256,
    }
    vi.mocked(add_project_from_path).mockRejectedValueOnce({
        field_name: 'ModFileChanged',
        message: 'Technical details',
    })

    await flow.handleIncompatibilityWarningUpdate(
        { id: '', project_id: '' },
        new MouseEvent('click'),
    )

    expect(addNotification).toHaveBeenCalledWith(
        expect.objectContaining({
            type: 'error',
            text: 'The mod file changed after inspection. Drop it again to review the current file.',
        }),
    )
})

it('shows process details alongside the localized snapshot preparation error', async () => {
    const { flow, addNotification } = setup()
    const filePath = 'C:/Downloads/mod.jar'
    flow.pendingInstall.value = { type: 'mod', filePath }
    vi.mocked(extractModMetadata).mockResolvedValueOnce(inspectedMod('{}'))
    vi.mocked(add_project_from_path).mockRejectedValueOnce({
        field_name: 'ModSnapshotFailed',
        message: "Failed to read 'C:/Downloads/mod.jar': Sharing violation (os error 32)",
    })
    vi.mocked(detectFileLock).mockResolvedValueOnce([
        { pid: 123, name: 'java.exe', path: 'C:/Java/java.exe', start_time: null },
    ])

    await flow.handleGenericInstall('instance')

    expect(detectFileLock).toHaveBeenCalledExactlyOnceWith(filePath)
    expect(addNotification).toHaveBeenCalledWith(
        expect.objectContaining({
            type: 'error',
            text: 'The launcher could not prepare the mod file for installation. Check that the file is accessible and try again.\n\nProcesses using the file\n  PID 123: java.exe (C:/Java/java.exe)',
        }),
    )
})
