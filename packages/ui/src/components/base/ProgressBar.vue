<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import SpinnerIcon from '@modrinth/assets/icons/spinner.svg'
import { computed } from 'vue'

import { progressRatio } from './progress-bar.ts'

const props = withDefaults(
    defineProps<{
        /** Current progress in the same units as `max`. */
        progress: number
        /** Positive total in any natural unit. Non-finite or non-positive totals render as zero. */
        max?: number
        color?: 'brand' | 'green' | 'red' | 'orange' | 'blue' | 'purple' | 'gray'
        /** Renders an indeterminate bar and omits determinate values from the UI and accessibility tree. */
        waiting?: boolean
        fullWidth?: boolean
        striped?: boolean
        gradientBorder?: boolean
        /** Optional visible text. Also names the progressbar unless `ariaLabel` is provided. */
        label?: string
        /** Accessible name when the visible label is absent or does not fully describe the task. */
        ariaLabel?: string
        labelClass?: string
        showProgress?: boolean
    }>(),
    {
        max: 1,
        color: 'brand',
        waiting: false,
        fullWidth: false,
        striped: false,
        gradientBorder: true,
        showProgress: false,
    },
)

const colors = {
    brand: {
        fg: 'bg-brand',
        bg: 'bg-brand-highlight',
    },
    green: {
        fg: 'bg-green',
        bg: 'bg-bg-green',
    },
    red: {
        fg: 'bg-red',
        bg: 'bg-bg-red',
    },
    orange: {
        fg: 'bg-orange',
        bg: 'bg-bg-orange',
    },
    blue: {
        fg: 'bg-blue',
        bg: 'bg-bg-blue',
    },
    purple: {
        fg: 'bg-purple',
        bg: 'bg-bg-purple',
    },
    gray: {
        fg: 'bg-gray',
        bg: 'bg-bg-gray',
    },
}

const normalizedRatio = computed(() => progressRatio(props.progress, props.max))
const fillPercentage = computed(() => normalizedRatio.value * 100)
const roundedPercentage = computed(() => Math.round(fillPercentage.value))
</script>
<template>
    <div class="flex w-full flex-col gap-2" :class="fullWidth ? '' : 'max-w-[15rem]'">
        <div v-if="label || (showProgress && !waiting)" class="flex items-center justify-between">
            <span v-if="label" :class="labelClass">{{ label }}</span>
            <div
                v-if="showProgress && !waiting"
                class="flex items-center gap-1 text-sm text-[var(--color-text-tertiary)]"
            >
                <span>{{ roundedPercentage }}%</span>
                <slot name="progress-icon">
                    <SpinnerIcon class="size-5 animate-spin" aria-hidden="true" />
                </slot>
            </div>
        </div>
        <div
            role="progressbar"
            :aria-valuenow="waiting ? undefined : roundedPercentage"
            aria-valuemin="0"
            aria-valuemax="100"
            :aria-label="ariaLabel || label || undefined"
            class="flex h-2 w-full overflow-hidden rounded-full"
            :class="[colors[props.color].bg]"
        >
            <div
                class="rounded-full progress-bar"
                :class="[
                    colors[props.color].fg,
                    { 'progress-bar--waiting': waiting },
                    { 'progress-bar--gradient-border': gradientBorder },
                    striped ? `progress-bar--striped--${color}` : '',
                ]"
                :style="!waiting ? { width: `${fillPercentage}%` } : {}"
            ></div>
        </div>
    </div>
</template>
<style scoped lang="scss">
.progress-bar {
    transition: width 0.2s ease-in-out;
}

.progress-bar--waiting {
    animation: progress-bar-waiting 1s linear infinite;
    position: relative;
}

@keyframes progress-bar-waiting {
    0% {
        left: -50%;
        width: 20%;
    }
    50% {
        width: 60%;
    }
    100% {
        left: 100%;
        width: 20%;
    }
}

.progress-bar--gradient-border {
    position: relative;

    &::after {
        content: '';
        position: absolute;
        inset: 0;
        background: linear-gradient(to bottom, rgba(255, 255, 255, 0.3), transparent);
        border-radius: inherit;
        mask:
            linear-gradient(#fff 0 0) content-box,
            linear-gradient(#fff 0 0);
        mask-composite: xor;
        padding: 2px;
        pointer-events: none;
    }
}

%progress-bar--striped-common {
    background-attachment: scroll;
    background-position: 0 0;
    background-size: 9.38px 9.38px;
}

@mixin striped-background($color-variable) {
    background-image: linear-gradient(
        135deg,
        $color-variable 11.54%,
        transparent 11.54%,
        transparent 50%,
        $color-variable 50%,
        $color-variable 61.54%,
        transparent 61.54%,
        transparent 100%
    );
}

.progress-bar--striped--brand {
    @include striped-background(var(--color-brand));
    @extend %progress-bar--striped-common;
}

.progress-bar--striped--green {
    @include striped-background(var(--color-green));
    @extend %progress-bar--striped-common;
}

.progress-bar--striped--red {
    @include striped-background(var(--color-red));
    @extend %progress-bar--striped-common;
}

.progress-bar--striped--orange {
    @include striped-background(var(--color-orange));
    @extend %progress-bar--striped-common;
}

.progress-bar--striped--blue {
    @include striped-background(var(--color-blue));
    @extend %progress-bar--striped-common;
}

.progress-bar--striped--purple {
    @include striped-background(var(--color-purple));
    @extend %progress-bar--striped-common;
}

.progress-bar--striped--gray {
    @include striped-background(var(--color-divider-dark));
    @extend %progress-bar--striped-common;
}
</style>
