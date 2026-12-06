// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

export type RequestToken = { generation: number; key: string }

export function createRequestGeneration() {
    let generation = 0

    return {
        begin(key: string): RequestToken {
            return { generation: ++generation, key }
        },
        isCurrent(token: RequestToken, key: string): boolean {
            return token.generation === generation && token.key === key
        },
        invalidate(): void {
            generation++
        },
    }
}
