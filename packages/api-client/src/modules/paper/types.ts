// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: LGPL-3.0-only

export namespace Paper {
    export namespace Versions {
        export namespace v3 {
            export type Project = {
                project: { id: string; name: string }
                versions: Record<string, string[]>
            }

            export type BuildChannel = 'STABLE' | 'BETA' | 'ALPHA'

            export type Build = {
                id: number
                time: string
                channel: BuildChannel | string
            }

            export type VersionBuilds = {
                builds: Build[]
            }
        }
    }
}
