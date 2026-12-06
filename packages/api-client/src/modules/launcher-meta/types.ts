// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: LGPL-3.0-only

export namespace LauncherMeta {
    export namespace Manifest {
        export namespace v0 {
            export type LoaderVersion = {
                id: string
                url: string
                stable: boolean
            }

            export type GameVersionEntry = {
                id: string
                stable: boolean
                versionGroup?: string
                loaders: LoaderVersion[]
            }

            export type VersionGroup = {
                id: string
                loaders: LoaderVersion[]
            }

            export type Manifest = {
                gameVersions: GameVersionEntry[]
                versionGroups?: VersionGroup[]
            }
        }
    }
}
