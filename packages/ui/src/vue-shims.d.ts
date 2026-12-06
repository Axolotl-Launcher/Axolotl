// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

declare module '*.vue' {
    import type { defineComponent } from 'vue'

    const component: ReturnType<typeof defineComponent>
    export default component
}

declare module '*.glsl' {
    const value: string
    export default value
}
