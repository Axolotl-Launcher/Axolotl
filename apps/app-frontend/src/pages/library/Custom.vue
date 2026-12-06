<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import GridDisplay from '@/components/GridDisplay.vue'
import type { GameInstance } from '@/helpers/types'

defineProps<{
    instances: GameInstance[]
}>()
</script>
<template>
    <GridDisplay
        v-if="instances && instances.length > 0"
        label="Instances"
        :instances="instances.filter((i) => !i.link)"
    />
</template>
