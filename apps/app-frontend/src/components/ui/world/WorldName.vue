<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { MinecraftFormattedText } from '@modrinth/ui'

import { useWorldNameFormatting } from './world-name-formatting'

defineProps<{ text: string }>()
const enabled = useWorldNameFormatting()
</script>

<template>
    <MinecraftFormattedText v-if="enabled" :text="text" legacy />
    <span v-else>{{ text }}</span>
</template>
