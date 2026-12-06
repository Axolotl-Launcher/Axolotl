<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import ScreenshotsPage from '@/components/ui/screenshots-page/index.vue'

defineOptions({ name: 'ScreenshotsPage' })
</script>

<template>
    <div class="box-border h-full p-6">
        <ScreenshotsPage show-heading />
    </div>
</template>
