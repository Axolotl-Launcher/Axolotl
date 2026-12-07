<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { autoToHTML } from '@sfirew/minecraft-motd-parser'
import { useIntervalFn, usePreferredReducedMotion } from '@vueuse/core'
import { computed, ref, watch } from 'vue'

import { parseMinecraftLegacyText } from '#ui/utils/minecraft-legacy-text'

const props = defineProps<{
    text: string
    legacy?: boolean
}>()

const renderedText = computed(() => autoToHTML(props.text))
const segments = computed(() => (props.legacy ? parseMinecraftLegacyText(props.text) : []))
const hasObfuscation = computed(() => segments.value.some((segment) => segment.obfuscated))
const reducedMotion = usePreferredReducedMotion()
const frame = ref(0)
const glyphs = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'
const { pause, resume } = useIntervalFn(
    () => {
        frame.value = (frame.value + 1) % glyphs.length
    },
    80,
    { immediate: false },
)

watch(
    () => hasObfuscation.value && reducedMotion.value !== 'reduce',
    (animate) => (animate ? resume() : pause()),
    { immediate: true },
)

function obfuscate(text: string) {
    return Array.from(text, (character, index) =>
        character.trim()
            ? glyphs[((character.codePointAt(0) ?? 0) + index + frame.value) % glyphs.length]
            : character,
    ).join('')
}
</script>

<template>
    <span v-if="legacy">
        <span v-for="(segment, index) in segments" :key="index" :style="segment.style">
            <template v-if="segment.obfuscated">
                <span class="sr-only">{{ segment.text }}</span>
                <span aria-hidden="true" class="font-mono">{{ obfuscate(segment.text) }}</span>
            </template>
            <template v-else>{{ segment.text }}</template>
        </span>
    </span>
    <!-- eslint-disable-next-line vue/no-v-html -->
    <span v-else v-html="renderedText" />
</template>
