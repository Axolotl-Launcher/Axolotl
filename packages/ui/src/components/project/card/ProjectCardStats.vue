<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { DownloadIcon } from '@modrinth/assets'
import { capitalizeString } from '@modrinth/utils'

import { useCompactNumber, useVIntl } from '../../../composables'
import { commonMessages } from '../../../utils'

const { formatMessage } = useVIntl()
const { formatCompactNumber } = useCompactNumber()

defineProps<{
    downloads?: number
}>()
</script>

<template>
    <div
        v-if="downloads !== undefined"
        v-tooltip="
            capitalizeString(
                formatMessage(commonMessages.projectDownloads, {
                    count: downloads,
                }),
            )
        "
        class="flex items-center gap-2 trim-text-box smart-clickable:allow-pointer-events"
    >
        <DownloadIcon class="size-5 shrink-0" />
        <span class="font-medium">
            {{ formatCompactNumber(downloads) }}
        </span>
    </div>
</template>
<style scoped>
.trim-text-box {
    text-box-trim: trim-both;
}
</style>
