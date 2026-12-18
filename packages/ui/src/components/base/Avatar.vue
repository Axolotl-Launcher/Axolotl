<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<template>
    <img
        v-if="src && !failed"
        ref="img"
        class="avatar shrink-0"
        :style="`--_size: ${cssSize}`"
        :class="{
            'object-contain': fit === 'contain',
            'object-cover': fit === 'cover',
            circle: circle,
            'no-shadow': noShadow,
            raised: raised,
            pixelated: pixelated || autoPixelated,
            unframed: unframed || autoUnframed,
        }"
        :src="src"
        :alt="alt"
        :loading="loading"
        @load="updatePixelated"
        @error="onError"
    />
    <svg
        v-else
        class="avatar shrink-0"
        :style="`--_size: ${cssSize}${tint ? `;--_tint:oklch(50% 75% ${tint})` : ''}`"
        :class="{
            tint: tint,
            circle: circle,
            'no-shadow': noShadow,
            raised: raised,
            unframed: unframed || autoUnframed,
        }"
        xml:space="preserve"
        fill-rule="evenodd"
        stroke-linecap="round"
        stroke-linejoin="round"
        stroke-miterlimit="1.5"
        clip-rule="evenodd"
        viewBox="0 0 104 104"
        aria-hidden="true"
    >
        <path fill="none" d="M0 0h103.4v103.4H0z" />
        <path
            fill="none"
            stroke="#9a9a9a"
            stroke-width="5"
            d="M51.7 92.5V51.7L16.4 31.3l35.3 20.4L87 31.3 51.7 11 16.4 31.3v40.8l35.3 20.4L87 72V31.3L51.7 11"
        />
    </svg>
</template>

<script setup lang="ts">
import { computed, ref, useTemplateRef, watch } from 'vue'

const autoPixelated = ref(false)
const autoUnframed = ref(false)
const img = useTemplateRef<HTMLImageElement>('img')
const failed = ref(false)

const props = withDefaults(
    defineProps<{
        src?: string | null
        alt?: string
        size?: string
        fit?: 'contain' | 'cover'
        circle?: boolean
        noShadow?: boolean
        loading?: 'eager' | 'lazy'
        raised?: boolean
        tintBy?: string | null
        pixelated?: boolean
        unframed?: boolean
        unframedNaturalWidth?: number
    }>(),
    {
        src: null,
        alt: '',
        size: '2rem',
        fit: 'contain',
        circle: false,
        noShadow: false,
        loading: 'eager',
        raised: false,
        tintBy: null,
        pixelated: false,
        unframed: false,
        unframedNaturalWidth: undefined,
    },
)

const LEGACY_PRESETS: Record<string, string> = {
    xxs: '1.25rem',
    xs: '2.5rem',
    sm: '3rem',
    md: '6rem',
    lg: '9rem',
}

const cssSize = computed(() => LEGACY_PRESETS[props.size] ?? props.size)
watch(
    () => props.src,
    () => {
        failed.value = false
        autoUnframed.value = false
    },
)

function onError() {
    failed.value = true
}

function updatePixelated() {
    autoUnframed.value = Boolean(
        img.value &&
        props.unframedNaturalWidth !== undefined &&
        img.value.naturalWidth === props.unframedNaturalWidth,
    )

    if (img.value && img.value.naturalWidth && img.value.naturalWidth < 32) {
        autoPixelated.value = true
    } else {
        autoPixelated.value = false
    }
}

const tint = computed(() => {
    if (props.tintBy) {
        return hash(props.tintBy) % 360
    } else {
        return null
    }
})

function hash(str: string): number {
    let hash = 0
    for (let i = 0, len = str.length; i < len; i++) {
        const chr = str.charCodeAt(i)
        hash = (hash << 5) - hash + chr
        hash |= 0
    }
    return hash
}
</script>

<style lang="scss" scoped>
.avatar {
    --_size: 2rem;

    border: 1px solid var(--surface-5);
    background-color: var(--surface-4);
    border-radius: calc(16 / 96 * var(--_override-size, var(--_size)));
    position: relative;
    height: var(--_override-size, var(--_size));
    width: var(--_override-size, var(--_size));
    min-height: var(--_override-size, var(--_size));
    min-width: var(--_override-size, var(--_size));

    &.circle {
        border-radius: 50%;
    }

    &:not(.no-shadow) {
        box-shadow: var(--shadow-card);
    }

    &.no-shadow {
        box-shadow: none;
    }

    &.pixelated {
        image-rendering: pixelated;
        backface-visibility: hidden;
        transform: translateZ(0);
    }

    &.unframed {
        border-color: transparent;
        background-color: transparent;
        border-radius: 0;
        box-shadow: none;

        &:not(.no-shadow) {
            filter: drop-shadow(var(--shadow-card-filter));
        }
    }

    &.raised {
        background-color: var(--surface-2);
    }

    &.tint {
        background-color: color-mix(in oklch, var(--surface-4) 100%, var(--_tint) 5%);
    }
}
</style>
