// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import {
    arrow,
    autoUpdate,
    computePosition,
    flip,
    hide,
    offset,
    type Placement,
    shift,
} from '@floating-ui/vue'

import type { resolveTooltipContent } from './tooltip-value'

type Content = NonNullable<ReturnType<typeof resolveTooltipContent>>

const GROUP_GAP_MS = 80
const EXIT_MS = 140
let tooltipCounter = 0

/** A group owns one movable surface; each trigger still owns its input and observers. */
export function createTooltipLayer() {
    const positioner = document.createElement('div')
    positioner.className = 'tooltip-positioner'
    positioner.dataset.state = 'closed'
    const popper = document.createElement('div')
    popper.className = 'tooltip-popper tooltip-surface'
    popper.id = `tooltip-${++tooltipCounter}`
    popper.setAttribute('role', 'tooltip')
    const arrowElement = document.createElement('span')
    arrowElement.className = 'tooltip-popper-arrow'
    arrowElement.setAttribute('aria-hidden', 'true')
    positioner.append(popper)

    let owner: HTMLElement | null = null
    let stopAutoUpdate: (() => void) | undefined
    let hideTimer: ReturnType<typeof setTimeout> | undefined
    let removeTimer: ReturnType<typeof setTimeout> | undefined
    let revealFrame: number | undefined
    let updateFrame: number | undefined
    let generation = 0
    let activation = 0
    let positioned = false
    /** The owner and trigger box of the last applied position, to tell a move from a handoff. */
    let tracked:
        { owner: HTMLElement; left: number; top: number; width: number; height: number } | undefined

    function clearDescription() {
        if (!owner) return
        const ids = (owner.getAttribute('aria-describedby') ?? '')
            .split(/\s+/)
            .filter((id) => id && id !== popper.id)
        if (ids.length) owner.setAttribute('aria-describedby', ids.join(' '))
        else owner.removeAttribute('aria-describedby')
    }

    function cancelExit() {
        clearTimeout(hideTimer)
        clearTimeout(removeTimer)
        hideTimer = undefined
        removeTimer = undefined
    }

    function remove() {
        cancelExit()
        cancelUpdate()
        if (revealFrame !== undefined) cancelAnimationFrame(revealFrame)
        revealFrame = undefined
        generation++
        stopAutoUpdate?.()
        stopAutoUpdate = undefined
        clearDescription()
        owner = null
        tracked = undefined
        positioner.remove()
        positioner.dataset.state = 'closed'
        positioner.dataset.positioned = 'false'
        positioner.removeAttribute('data-hidden')
        positioned = false
    }

    function close() {
        generation++
        cancelUpdate()
        if (revealFrame !== undefined) cancelAnimationFrame(revealFrame)
        revealFrame = undefined
        stopAutoUpdate?.()
        stopAutoUpdate = undefined
        clearDescription()
        owner = null
        positioner.dataset.state = 'closed'
        popper.setAttribute('aria-hidden', 'true')
        if (matchMedia('(prefers-reduced-motion: reduce)').matches) remove()
        else removeTimer = setTimeout(remove, EXIT_MS)
    }

    async function updatePosition(trigger: HTMLElement, placement: Placement) {
        if (owner !== trigger) return
        const request = ++generation
        // Read the trigger's own box before awaiting: `computePosition` resolves a
        // frame later, and the movement test below has to compare like with like.
        const box = trigger.getBoundingClientRect()
        const result = await computePosition(trigger, positioner, {
            placement,
            strategy: 'fixed',
            middleware: [
                offset(5),
                flip({ padding: 8 }),
                shift({ padding: 8 }),
                arrow({ element: arrowElement, padding: 7 }),
                // `referenceHidden` measures the trigger against its own clipping
                // ancestors, which is the scroll container it lives in.
                hide(),
            ],
        })
        if (
            request !== generation ||
            owner !== trigger ||
            !trigger.isConnected ||
            !positioner.isConnected
        )
            return

        // A surface follows a trigger that moved or resized under it -- by a scroll,
        // a layout change, or a sub-pixel step -- exactly; only a handoff between
        // grouped triggers is animated. Animating a follow would leave the tooltip
        // trailing its trigger for the length of the transition, which reads as
        // drift -- and, once the trigger nears an edge, as a tooltip outside the
        // dialog it belongs to. The comparison is deliberately tight: a trigger that
        // moved by a fraction of a pixel still moved, and a resize moves its anchor
        // even when its top-left stays put.
        const tracking =
            tracked?.owner === trigger &&
            (Math.abs(box.left - tracked.left) > 0.01 ||
                Math.abs(box.top - tracked.top) > 0.01 ||
                Math.abs(box.width - tracked.width) > 0.01 ||
                Math.abs(box.height - tracked.height) > 0.01)
        tracked = {
            owner: trigger,
            left: box.left,
            top: box.top,
            width: box.width,
            height: box.height,
        }
        positioner.dataset.motion = tracking ? 'track' : 'move'

        // A handoff animates from wherever the surface currently sits, and the new
        // content can be far wider than the old one. If that starting point is now
        // outside the viewport, snap it inside first so the glide never begins off
        // screen. A tracking update needs none of this: it lands exactly, and the
        // middleware already keeps its target inside the viewport.
        if (!tracking && positioned) {
            const current = positioner.getBoundingClientRect()
            const safeX = Math.max(8, Math.min(current.left, innerWidth - current.width - 8))
            const safeY = Math.max(8, Math.min(current.top, innerHeight - current.height - 8))
            if (Math.abs(safeX - current.left) > 1 || Math.abs(safeY - current.top) > 1) {
                positioner.dataset.positioned = 'false'
                positioner.style.transform = `translate(${safeX}px, ${safeY}px)`
                positioner.getBoundingClientRect()
                positioner.dataset.positioned = 'true'
            }
        }
        positioner.style.transform = `translate(${Math.round(result.x)}px, ${Math.round(result.y)}px)`
        // A trigger scrolled out of its container keeps a stale anchor. The
        // surface must not be left floating where the trigger used to be.
        positioner.toggleAttribute(
            'data-hidden',
            result.middlewareData.hide?.referenceHidden === true,
        )
        const side = result.placement.split('-')[0] as 'top' | 'bottom' | 'left' | 'right'
        arrowElement.dataset.side = side
        const horizontal = side === 'top' || side === 'bottom'
        arrowElement.style.left =
            horizontal && result.middlewareData.arrow?.x !== undefined
                ? `${result.middlewareData.arrow.x}px`
                : ''
        arrowElement.style.top =
            !horizontal && result.middlewareData.arrow?.y !== undefined
                ? `${result.middlewareData.arrow.y}px`
                : ''
        popper.style.transformOrigin =
            {
                top: 'center bottom',
                bottom: 'center top',
                left: 'right center',
                right: 'left center',
            }[side] ?? 'center'

        if (!positioned) {
            positioned = true
            // Flush the initial position before enabling movement and entrance transitions.
            popper.getBoundingClientRect()
            positioner.dataset.positioned = 'true'
        }
        if (revealFrame === undefined) {
            revealFrame = requestAnimationFrame(() => {
                revealFrame = undefined
                if (owner && positioner.isConnected) positioner.dataset.state = 'open'
            })
        }
    }

    /**
     * Coalesces every source `autoUpdate` reports -- scroll, resize, element
     * resize, layout shift -- into one measurement per frame. A picker with
     * hundreds of triggers fires several of them for a single scroll, and each
     * one re-reads layout for a position that is already out of date.
     *
     * The first measurement of a fresh surface has nothing to coalesce with and
     * is what makes the surface visible, so it runs immediately.
     */
    function scheduleUpdate(trigger: HTMLElement, placement: Placement) {
        if (!positioned) {
            void updatePosition(trigger, placement)
            return
        }
        if (updateFrame !== undefined) return
        updateFrame = requestAnimationFrame(() => {
            updateFrame = undefined
            void updatePosition(trigger, placement)
        })
    }

    function cancelUpdate() {
        if (updateFrame === undefined) return
        cancelAnimationFrame(updateFrame)
        updateFrame = undefined
    }

    return {
        beginActivation: () => ++activation,
        isCurrentActivation: (request: number) => request === activation,
        hasOwner: () => owner !== null,
        owns: (trigger: HTMLElement) => owner === trigger,
        isVisible: () => positioner.isConnected,
        show(trigger: HTMLElement, resolved: Content, placement: Placement) {
            cancelExit()
            // A frame queued for the previous owner would swallow this one's first
            // measurement, so drop it before arming autoUpdate.
            cancelUpdate()
            // The content and placement below are new, so a measurement still in
            // flight describes the old ones. Drop it rather than let it land.
            generation++
            stopAutoUpdate?.()
            clearDescription()
            owner = trigger
            popper.removeAttribute('aria-hidden')
            popper.className = resolved.options.popperClass
                ? `tooltip-popper tooltip-surface ${resolved.options.popperClass}`
                : 'tooltip-popper tooltip-surface'
            if (resolved.options.html) popper.innerHTML = resolved.text
            else popper.textContent = resolved.text
            popper.append(arrowElement)
            if (!positioner.isConnected)
                (document.getElementById('teleports') ?? document.body).append(positioner)
            const ids = new Set(
                (trigger.getAttribute('aria-describedby') ?? '').split(/\s+/).filter(Boolean),
            )
            ids.add(popper.id)
            trigger.setAttribute('aria-describedby', [...ids].join(' '))
            stopAutoUpdate = autoUpdate(trigger, positioner, () =>
                scheduleUpdate(trigger, placement),
            )
        },
        leave(trigger: HTMLElement, immediate = false) {
            if (owner !== trigger) return
            clearTimeout(hideTimer)
            if (immediate) close()
            else hideTimer = setTimeout(close, GROUP_GAP_MS)
        },
        release(trigger: HTMLElement) {
            if (owner === trigger) remove()
        },
        destroy: remove,
    }
}

type Layer = ReturnType<typeof createTooltipLayer>
const groups = new WeakMap<Element, { layer: Layer; users: number }>()

/** Groups are DOM-local: nested toolbars and dialogs cannot borrow an outer group's surface. */
export function acquireTooltipLayer(trigger: HTMLElement) {
    const boundary = trigger.closest(
        '[data-tooltip-group], [data-tooltip-boundary], [role="dialog"]',
    )
    const group = boundary?.hasAttribute('data-tooltip-group') ? boundary : trigger
    let entry = groups.get(group)
    if (!entry) {
        entry = { layer: createTooltipLayer(), users: 0 }
        groups.set(group, entry)
    }
    entry.users++
    const acquired = entry
    return {
        layer: acquired.layer,
        release() {
            acquired.layer.release(trigger)
            if (--acquired.users === 0) {
                acquired.layer.destroy()
                groups.delete(group)
            }
        },
    }
}
