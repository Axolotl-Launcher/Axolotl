// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

export function createContentEventRefresh(options: {
    busy: () => boolean
    revision: () => number | undefined
    refresh: (filesystem: boolean) => void
    delay: number
}) {
    let refreshMode: 'local' | 'full' | undefined
    let timer: ReturnType<typeof setTimeout> | undefined

    function clear() {
        if (timer) clearTimeout(timer)
        timer = undefined
        refreshMode = undefined
    }

    function resume() {
        if (timer || !refreshMode || options.busy()) return
        timer = setTimeout(() => {
            timer = undefined
            if (options.busy()) return
            const scan = refreshMode === 'full'
            clear()
            options.refresh(scan)
        }, options.delay)
    }

    function enqueue(event: { event: string; revision?: number; toggle_only?: boolean }) {
        if (event.event === 'synced') refreshMode = 'full'
        else if (event.event === 'content_changed') {
            if (event.revision != null && event.revision <= (options.revision() ?? -1)) return
            if (!event.toggle_only) refreshMode = 'full'
            else refreshMode ??= 'local'
        } else return
        resume()
    }

    return { enqueue, resume, clear }
}
