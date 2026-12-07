// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type { CSSProperties } from 'vue'

const formatCode = /§(?:x(?:§[0-9a-f]){6}|#[0-9a-f]{6}|[0-9a-fk-or])/gi
const colors = [
    '#000000',
    '#0000AA',
    '#00AA00',
    '#00AAAA',
    '#AA0000',
    '#AA00AA',
    '#FFAA00',
    '#AAAAAA',
    '#555555',
    '#5555FF',
    '#55FF55',
    '#55FFFF',
    '#FF5555',
    '#FF55FF',
    '#FFFF55',
    '#FFFFFF',
]

export function stripMinecraftLegacyFormatting(text: string): string {
    return text.replace(formatCode, '')
}

type Segment = { text: string; style: CSSProperties; obfuscated: boolean }

export function parseMinecraftLegacyText(text: string): Segment[] {
    const segments: Segment[] = []
    let start = 0
    let color: string | undefined
    const formats = new Set<string>()

    function appendSegment(end: number) {
        if (end <= start) return
        const decorations = []
        if (formats.has('m')) decorations.push('line-through')
        if (formats.has('n')) decorations.push('underline')
        segments.push({
            text: text.slice(start, end),
            style: {
                color,
                fontWeight: formats.has('l') ? 'bold' : undefined,
                fontStyle: formats.has('o') ? 'italic' : undefined,
                textDecorationLine: decorations.join(' ') || undefined,
            },
            obfuscated: formats.has('k'),
        })
    }

    for (const match of text.matchAll(formatCode)) {
        appendSegment(match.index)
        start = match.index + match[0].length
        const code = match[0].slice(1).toLowerCase()
        const legacyColor = colors[Number.parseInt(code, 16)]
        if (code === 'r' || code.length > 1 || legacyColor) {
            formats.clear()
            color = code.startsWith('x')
                ? `#${code.slice(1).replaceAll('§', '')}`
                : code.startsWith('#')
                  ? code
                  : legacyColor
        } else {
            formats.add(code)
        }
    }

    appendSegment(text.length)
    return segments
}
