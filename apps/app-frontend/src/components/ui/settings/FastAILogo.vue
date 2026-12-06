<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import fastaiLogo from '@/assets/external/fastai.webp'

withDefaults(defineProps<{ size?: number }>(), { size: undefined })
</script>

<template>
    <img
        :src="fastaiLogo"
        alt=""
        class="block flex-none object-contain"
        :style="size ? { height: `${size}px`, width: `${size}px` } : undefined"
        aria-hidden="true"
    />
</template>
