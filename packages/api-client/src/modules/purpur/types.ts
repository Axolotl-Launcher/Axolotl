// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: LGPL-3.0-only

export namespace Purpur {
    export namespace Versions {
        export namespace v2 {
            export type Project = {
                project: string
                versions: string[]
            }

            export type VersionBuilds = {
                builds: {
                    all: string[]
                }
            }
        }
    }
}
