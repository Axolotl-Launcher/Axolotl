<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<template>
    <AutoLink
        :to="to"
        class="flex mb-3 leading-none items-center gap-1 text-[var(--color-text-default)] text-lg font-bold hover:underline group w-fit"
    >
        <slot />
        <ChevronRightIcon
            class="h-5 w-5 stroke-[3px] group-hover:translate-x-1 transition-transform group-hover:text-brand"
        />
    </AutoLink>
</template>

<script setup lang="ts">
import { ChevronRightIcon } from '@modrinth/assets'

import AutoLink from './AutoLink.vue'

defineProps<{
    to: unknown
}>()
</script>
