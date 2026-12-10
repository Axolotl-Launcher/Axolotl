<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { autoToHTML } from '@sfirew/minecraft-motd-parser'
import { useElementVisibility } from '@vueuse/core'
import { computed, useTemplateRef } from 'vue'

import { parseMinecraftLegacyText } from '#ui/utils/minecraft-legacy-text'

const props = defineProps<{
    text: string
    legacy?: boolean
}>()

const renderedText = computed(() => autoToHTML(props.text))
// Long names retain a full-length mask, but only short names get animated frames.
const maxAnimatedLength = 128
const glyphs = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'
function obfuscate(text: string, offset: number) {
    return Array.from(text, (character, index) =>
        character.trim()
            ? glyphs[((character.codePointAt(0) ?? 0) + index + offset) % glyphs.length]
            : character,
    ).join('')
}

const segments = computed(() =>
    props.legacy
        ? parseMinecraftLegacyText(props.text).map((segment) => ({
              ...segment,
              mask: segment.obfuscated ? obfuscate(segment.text, 0) : undefined,
              alternateMask:
                  segment.obfuscated && props.text.length <= maxAnimatedLength
                      ? obfuscate(segment.text, 13)
                      : undefined,
          }))
        : [],
)
const root = useTemplateRef<HTMLElement>('root')
const visible = useElementVisibility(() =>
    segments.value.some((segment) => segment.alternateMask) ? root.value : null,
)
</script>

<template>
    <span v-if="legacy" ref="root" :class="{ 'animate-obfuscation': visible }">
        <span v-for="(segment, index) in segments" :key="index" :style="segment.style">
            <template v-if="segment.obfuscated">
                <span class="sr-only">{{ segment.text }}</span>
                <span
                    aria-hidden="true"
                    class="obfuscated font-mono"
                    :data-mask="segment.mask"
                    :data-alternate-mask="segment.alternateMask"
                />
            </template>
            <template v-else>{{ segment.text }}</template>
        </span>
    </span>
    <!-- eslint-disable-next-line vue/no-v-html -->
    <span v-else v-html="renderedText" />
</template>

<style scoped>
.obfuscated::before {
    content: attr(data-mask);
}

@media (prefers-reduced-motion: no-preference) {
    .animate-obfuscation:not([inert] *) .obfuscated[data-alternate-mask]::before {
        animation: scramble 160ms step-end infinite;
    }
}

@keyframes scramble {
    50% {
        content: attr(data-alternate-mask);
    }
}
</style>
