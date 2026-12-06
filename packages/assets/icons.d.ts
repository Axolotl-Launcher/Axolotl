// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

declare module '*.svg?component' {
    import type { FunctionalComponent, SVGAttributes } from 'vue'

    const src: FunctionalComponent<SVGAttributes>
    export default src
}

declare module '*.webp' {
    const src: string
    export default src
}

declare module '*?url' {
    const src: string
    export default src
}
