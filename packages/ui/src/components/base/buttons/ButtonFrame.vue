<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import type { Component, CSSProperties } from 'vue'
import { computed, ref } from 'vue'

import type {
    ButtonColor,
    ButtonInteraction,
    ButtonNativeType,
    ButtonSize,
    ButtonType,
} from './types'

const baseClasses = [
    // Base
    'relative inline-flex min-w-0 shrink-0 items-center justify-center',
    // The transparent border is load-bearing, not decorative: it participates in
    // layout, so an auto-width button is 2px wider than it would be without it.
    // The ring participates in layout; dropping it would silently narrow every text button.
    'whitespace-nowrap border border-solid border-transparent no-underline',
    // Interactions
    'touch-manipulation cursor-pointer select-none transition-[background-color,color,box-shadow,filter,opacity,transform] duration-150 ease-out',
    'enabled:active:scale-[0.97]',
    // Hovering
    '[&:not(:disabled):not([aria-disabled=true]):hover]:brightness-[--hover-brightness]',
    // Accessibility
    '[&:not(:disabled):not([aria-disabled=true]):focus-visible]:brightness-[--hover-brightness] focus-visible:outline-none [&:not(:disabled):not([aria-disabled=true]):focus-visible]:ring-4 [&:not(:disabled):not([aria-disabled=true]):focus-visible]:ring-brand-shadow',
    'disabled:cursor-not-allowed disabled:opacity-50',
    '[&[aria-disabled=true]]:cursor-not-allowed [&[aria-disabled=true]]:opacity-50',
].join(' ')

const sizeClasses: Record<ButtonSize, string> = {
    '2xs': 'h-6 gap-1 rounded-lg px-1.5 text-sm font-semibold leading-5 [&>svg]:size-4 [&>svg]:min-h-4 [&>svg]:min-w-4 [&>svg]:shrink-0',
    xs: 'h-7 gap-1 rounded-lg px-1.5 text-sm font-semibold leading-5 [&>svg]:size-4 [&>svg]:min-h-4 [&>svg]:min-w-4 [&>svg]:shrink-0',
    sm: 'h-8 gap-1 rounded-[10px] px-1.5 text-sm font-semibold leading-5 [&>svg]:size-4 [&>svg]:min-h-4 [&>svg]:min-w-4 [&>svg]:shrink-0',
    md: 'h-9 gap-1.5 rounded-xl px-2.5 text-base font-semibold leading-5 [&>svg]:size-5 [&>svg]:min-h-5 [&>svg]:min-w-5 [&>svg]:shrink-0',
    lg: 'h-10 gap-2 rounded-[14px] px-4 text-base font-semibold leading-5 [&>svg]:size-5 [&>svg]:min-h-5 [&>svg]:min-w-5 [&>svg]:shrink-0',
    xl: 'h-12 gap-2 rounded-2xl px-3.5 text-base font-extrabold leading-5 [&>svg]:size-6 [&>svg]:min-h-6 [&>svg]:min-w-6 [&>svg]:shrink-0',
}

const iconOnlySizeClasses: Record<ButtonSize, string> = {
    '2xs': 'min-w-6 w-6 !px-0',
    xs: 'min-w-7 w-7 !px-0',
    sm: 'min-w-8 w-8 !px-0',
    md: 'min-w-9 w-9 !px-0',
    lg: 'min-w-10 w-10 !px-0',
    xl: 'min-w-12 w-12 !px-0',
}

const typeClasses: Record<ButtonType, string> = {
    base: 'button-frame--base bg-surface-4 text-[var(--color-text-primary)] [&>svg]:text-[var(--color-text-default)]',
    colored:
        'button-frame--colored bg-[--button-color] text-[var(--color-accent-contrast)] [&>svg]:text-inherit',
    'colored-text':
        'button-frame--colored-text bg-surface-4 text-[--button-color] [&>svg]:text-inherit',
    outlined:
        'button-frame--outlined bg-transparent text-[var(--button-color,var(--color-text-primary))] [&>svg]:text-[var(--button-color,var(--color-text-default))]',
    quiet: 'button-frame--quiet bg-transparent [&>svg]:text-inherit',
    // A 25% tint of the accent colour. All three read the same tint; they differ
    // in label colour and whether they carry the raised shadow. Without a colour
    // the tint variable is unset and the fill falls back to the raised surface,
    // which is what the legacy uncoloured chip rendered as.
    chip: 'button-frame--chip bg-[--button-highlight,var(--surface-4)] text-[var(--button-color,var(--color-text-default))] [&>svg]:text-inherit',
    'chip-text':
        'button-frame--chip-text bg-[--button-highlight,var(--surface-4)] text-[var(--button-color,var(--color-text-default))] [&>svg]:text-inherit',
    highlight:
        'button-frame--highlight bg-[--button-highlight,var(--surface-4)] text-[var(--color-text-primary)] [&>svg]:text-inherit',
}

const interactionClasses: Record<ButtonInteraction, string> = {
    surface:
        '[&:not(:disabled):not([aria-disabled=true]):hover]:bg-surface-4 [&:not(:disabled):not([aria-disabled=true]):focus-visible]:bg-surface-4',
    filled: '[&:not(:disabled):not([aria-disabled=true]):hover]:!bg-[--button-color] [&:not(:disabled):not([aria-disabled=true]):focus-visible]:!bg-[--button-color] [&:not(:disabled):not([aria-disabled=true]):hover]:!text-[var(--color-accent-contrast)] [&:not(:disabled):not([aria-disabled=true]):focus-visible]:!text-[var(--color-accent-contrast)]',
    none: '[&:not(:disabled):not([aria-disabled=true]):hover]:!brightness-100 [&:not(:disabled):not([aria-disabled=true]):focus-visible]:!brightness-100',
}

const colorVariables: Record<ButtonColor, string> = {
    brand: 'var(--color-brand)',
    red: 'var(--color-red)',
    orange: 'var(--color-orange)',
    green: 'var(--color-green)',
    blue: 'var(--color-blue)',
    purple: 'var(--color-purple)',
}

// The 25%-opacity tint behind `chip`/`highlight`. Each accent has its own
// token, so the tint must be looked up rather than derived.
const highlightVariables: Record<ButtonColor, string> = {
    brand: 'var(--color-brand-highlight)',
    red: 'var(--color-red-highlight)',
    orange: 'var(--color-orange-highlight)',
    green: 'var(--color-green-highlight)',
    blue: 'var(--color-blue-highlight)',
    purple: 'var(--color-purple-highlight)',
}

const props = withDefaults(
    defineProps<{
        as: string | Component
        type?: ButtonType
        color?: ButtonColor
        size?: ButtonSize
        interaction?: ButtonInteraction
        iconOnly?: boolean
        circular?: boolean
        nativeType?: ButtonNativeType
    }>(),
    {
        type: 'base',
        size: 'md',
        interaction: 'surface',
        iconOnly: false,
        circular: false,
        nativeType: undefined,
    },
)

const element = ref<HTMLElement | null>(null)
const classes = computed(() => [
    baseClasses,
    typeClasses[props.type],
    props.type === 'quiet' ? interactionClasses[props.interaction] : '',
    sizeClasses[props.size],
    props.iconOnly ? iconOnlySizeClasses[props.size] : '',
    props.circular ? '!rounded-full' : '',
])
const style = computed((): CSSProperties | undefined => {
    // `outlined` and `quiet` deliberately publish nothing without an explicit
    // colour, so their own `var(--button-color, <default>)` fallbacks apply —
    // that is what reproduces the legacy default ring and text colours.
    if ((props.type === 'outlined' || props.type === 'quiet') && !props.color) return undefined
    if (props.type === 'chip' || props.type === 'chip-text' || props.type === 'highlight') {
        // Without an accent these fall back to the page surface and the default
        // label, matching the legacy behaviour for an uncoloured chip.
        const accent = props.color
        if (!accent) return undefined
        return {
            '--button-color': colorVariables[accent],
            '--button-highlight': highlightVariables[accent],
        } as CSSProperties
    }
    if (
        props.type !== 'colored' &&
        props.type !== 'colored-text' &&
        props.type !== 'outlined' &&
        props.type !== 'quiet'
    )
        return undefined

    return {
        '--button-color': colorVariables[props.color ?? 'brand'],
    } as CSSProperties
})

defineExpose({ element })
</script>

<template>
    <component
        :is="as"
        ref="element"
        data-button
        :type="props.nativeType"
        :class="classes"
        :style="style"
    >
        <slot />
    </component>
</template>

<style scoped>
.button-frame--base,
.button-frame--colored-text {
    box-shadow:
        inset 0 0 0 1px var(--surface-5),
        0 1px 1px rgba(0, 0, 0, 0.12);
}

.button-frame--colored {
    box-shadow:
        0 0 0 1px color-mix(in srgb, var(--button-color) 30%, transparent),
        0 2px 4px rgba(0, 0, 0, 0.04),
        0 5px 8px rgba(0, 0, 0, 0.04),
        0 10px 18px rgba(0, 0, 0, 0.03),
        0 24px 48px rgba(0, 0, 0, 0.03);
}

.button-frame--colored::before {
    position: absolute;
    inset: 0;
    padding: 1px;
    pointer-events: none;
    content: '';
    border-radius: inherit;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.3), rgba(255, 255, 255, 0));
    -webkit-mask:
        linear-gradient(#000 0 0) content-box,
        linear-gradient(#000 0 0);
    -webkit-mask-composite: xor;
    mask-composite: exclude;
}

/* The ring is a real border so it participates in layout. Set here rather
 * than as a utility because it has to beat the transparent border colour in
 * `baseClasses`. */
.button-frame--outlined {
    border-color: var(--button-color, var(--surface-5));
}

.button-frame--quiet {
    color: var(--button-color, var(--color-text-default));
}

/* `chip` and `highlight` are tinted fills rather than transparent ones, so they
 * keep the raised-button shadow. `chip-text` is the same tint without it --
 * the legacy `highlight-colored-text`, which never had a shadow. */
.button-frame--chip,
.button-frame--highlight {
    box-shadow:
        inset 0 0 0 1px var(--surface-5),
        0 1px 1px rgba(0, 0, 0, 0.12);
}
</style>
