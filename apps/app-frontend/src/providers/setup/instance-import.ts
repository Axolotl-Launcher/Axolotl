// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { AbstractWebNotificationManager, ImportableLauncher } from '@modrinth/ui'
import { provideInstanceImport } from '@modrinth/ui'
import { open } from '@tauri-apps/plugin-dialog'

import { import_plan_listener } from '@/helpers/events.js'
import {
    cancel_import_plan,
    get_default_launcher_path,
    get_importable_instances,
    import_instance,
    start_import_plan,
} from '@/helpers/import.js'
import { wait_for_install_job } from '@/helpers/install'
import { get_loader_versions } from '@/helpers/metadata.js'
import { openPath } from '@/helpers/utils.js'

const LAUNCHER_NAMES = [
    'ModrinthApp',
    'MultiMC',
    'PCL2',
    'PCL2CE',
    'HMCL',
    'GDLauncher',
    'ATLauncher',
    'Curseforge',
    'PrismLauncher',
    'Generic',
]
const DETECTION_CONCURRENCY = 3

export function setupInstanceImportProvider(notificationManager: AbstractWebNotificationManager) {
    const { handleError } = notificationManager

    provideInstanceImport({
        async getDetectedLaunchers(onLauncher) {
            // Each launcher is checked on its own, a few at a time, so a slow or
            // failing one holds back neither the others nor their results.
            const found = new Map<string, ImportableLauncher>()
            const pending = [...LAUNCHER_NAMES]
            const detect = async () => {
                for (let name = pending.shift(); name; name = pending.shift()) {
                    try {
                        const path = await get_default_launcher_path(name)
                        if (!path) continue
                        const instances = (await get_importable_instances(name, path)) ?? []
                        if (instances.length > 0 || name === 'Generic') {
                            const launcher =
                                name === 'Generic'
                                    ? {
                                          name: 'MinecraftLauncher',
                                          launcherType: 'Generic',
                                          path,
                                          instances,
                                      }
                                    : { name, path, instances }
                            found.set(name, launcher)
                            onLauncher?.(launcher)
                        }
                    } catch {
                        // Skip launchers that fail detection
                    }
                }
            }
            await Promise.all(Array.from({ length: DETECTION_CONCURRENCY }, detect))
            return LAUNCHER_NAMES.flatMap((name) => found.get(name) ?? [])
        },
        async getImportableInstances(launcherName: string, path: string) {
            return (await get_importable_instances(launcherName, path)) ?? []
        },
        async getLoaderVersions(loader: string, gameVersion: string) {
            const manifest = await get_loader_versions(loader, gameVersion)
            type LoaderVersionEntry = {
                id?: string
                versionGroup?: string
                loaders?: Array<string | { id?: string }>
                loader_versions?: Array<string | { id?: string }>
            }
            type LoaderVersionGroup = {
                id?: string
                loaders?: Array<string | { id?: string }>
            }
            const gameVersions = (manifest?.gameVersions ??
                manifest?.game_versions ??
                []) as LoaderVersionEntry[]
            const versionGroups = (manifest?.versionGroups ??
                manifest?.version_groups ??
                []) as LoaderVersionGroup[]
            const entry = gameVersions.find(
                (version) =>
                    (version.id ?? '').replace('${modrinth.gameVersion}', gameVersion) ===
                    gameVersion,
            )
            let loaders: Array<string | { id?: string }> = []
            if (entry) {
                if (entry.versionGroup) {
                    loaders =
                        versionGroups.find((group) => group.id === entry.versionGroup)?.loaders ??
                        []
                } else {
                    loaders = entry.loaders ?? entry.loader_versions ?? []
                }
            }
            const versions = loaders.map((loaderVersion) =>
                typeof loaderVersion === 'string' ? loaderVersion : loaderVersion.id,
            )
            console.debug('[InstanceImport] loader versions', loader, gameVersion, versions.length)
            return [...new Set(versions.filter((version): version is string => !!version))]
        },
        openPath: (path) => openPath(path),
        startImportPlan: (request) => start_import_plan(request),
        cancelImportPlan: (requestId) => cancel_import_plan(requestId),
        listenImportPlan: (callback) => import_plan_listener(callback),
        async importInstances(selections) {
            for (const sel of selections) {
                for (let i = 0; i < sel.instanceNames.length; i++) {
                    const instanceName = sel.instanceNames[i]
                    const instancePath = sel.instancePaths?.[i]
                    try {
                        const job = await import_instance(
                            sel.launcherType ?? sel.launcher,
                            sel.path,
                            instanceName,
                            false,
                            instancePath,
                            sel.gameVersion ?? undefined,
                            sel.loader ?? undefined,
                            sel.loaderVersion ?? undefined,
                            null,
                        )
                        await wait_for_install_job(job.job_id)
                    } catch (error) {
                        handleError(error)
                    }
                }
            }
        },
        async selectDirectory() {
            const result = await open({ multiple: false, directory: true })
            return result?.toString() ?? null
        },
        async selectDirectories() {
            const result = await open({ multiple: true, directory: true })
            if (!result) return null
            return (Array.isArray(result) ? result : [result]).map((p) => p.toString())
        },
    })
}
