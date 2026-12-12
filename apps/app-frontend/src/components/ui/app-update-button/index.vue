<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<template>
    <Button
        v-if="showUpdatePill"
        type="outlined"
        color="brand"
        class="!h-[34px] text-sm !transition-[opacity,transform,background-color,color,filter] !duration-200 ease-out [&:not(:disabled):hover]:!bg-brand [&:not(:disabled):hover]:!text-[var(--color-accent-contrast)] [&:not(:disabled):focus-visible]:!bg-brand [&:not(:disabled):focus-visible]:!text-[var(--color-accent-contrast)]"
        native-type="button"
        :class="{
            'opacity-0 scale-[0.96]': finishedDownloading && !animateReadyPill,
            'opacity-100 scale-100': finishedDownloading && animateReadyPill,
        }"
        :disabled="isUpdateDownloading"
        :aria-busy="isUpdateDownloading"
        @click="handleUpdateClick"
    >
        <RefreshCwIcon v-if="finishedDownloading" :class="{ 'animate-spin': restarting }" />
        <DownloadIcon v-else />
        <span v-if="isUpdateDownloading && downloadProgress === 0">
            {{ formatMessage(messages.preparingUpdate) }}
        </span>
        <span v-else-if="isUpdateDownloading">
            {{ formatMessage(messages.downloadingUpdate) }}
            <span class="inline-block w-[3ch] text-right tabular-nums">{{ downloadPercent }}%</span>
        </span>
        <span v-else>{{ updateLabel }}</span>
    </Button>
</template>

<script setup lang="ts">
import { DownloadIcon, RefreshCwIcon } from '@modrinth/assets'
import { Button, commonMessages, defineMessages, useVIntl } from '@modrinth/ui'
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'

import {
    appUpdateState,
    downloadAvailableAppUpdate,
    installAvailableAppUpdate,
} from '@/providers/app-update'

const props = defineProps<{ inSettings?: boolean }>()
const { formatMessage } = useVIntl()

const messages = defineMessages({
    update: {
        id: 'app.action-bar.update',
        defaultMessage: 'Update',
    },
    downloadingUpdate: {
        id: 'app.action-bar.downloading-update',
        defaultMessage: 'Downloading update',
    },
    preparingUpdate: {
        id: 'app.action-bar.preparing-update',
        defaultMessage: 'Preparing',
    },
    reloadToUpdate: {
        id: 'app.action-bar.reload-to-update',
        defaultMessage: 'Reload to update',
    },
})

const {
    downloading,
    downloadPercent,
    downloadProgress,
    finishedDownloading,
    isVisible: isUpdateVisible,
    manualInstall,
    metered,
    restarting,
} = appUpdateState

const isUpdateDownloading = computed(
    () =>
        downloading.value ||
        (downloadProgress.value > 0 && downloadProgress.value < 1 && !finishedDownloading.value),
)
const showUpdatePill = computed(
    () =>
        isUpdateVisible.value &&
        (props.inSettings ||
            isUpdateDownloading.value ||
            finishedDownloading.value ||
            metered.value ||
            manualInstall.value),
)
const animateReadyPill = ref(finishedDownloading.value)
const updateLabel = computed(() => {
    if (finishedDownloading.value) {
        return formatMessage(messages.reloadToUpdate)
    }

    return formatMessage(props.inSettings ? commonMessages.downloadButton : messages.update)
})
let readyPillAnimationFrame: number | null = null
watch([showUpdatePill, finishedDownloading], async ([show, ready], [wasShown, wasReady]) => {
    if (readyPillAnimationFrame !== null) {
        cancelAnimationFrame(readyPillAnimationFrame)
        readyPillAnimationFrame = null
    }

    if (!show || !ready) {
        animateReadyPill.value = false
        return
    }

    if (wasShown && wasReady) {
        return
    }

    animateReadyPill.value = false
    await nextTick()
    readyPillAnimationFrame = requestAnimationFrame(() => {
        animateReadyPill.value = true
        readyPillAnimationFrame = null
    })
})
async function handleUpdateClick() {
    if (isUpdateDownloading.value) {
        return
    }

    if (finishedDownloading.value) {
        await installAvailableAppUpdate()
    } else {
        await downloadAvailableAppUpdate()
    }
}

onBeforeUnmount(() => {
    if (readyPillAnimationFrame !== null) {
        cancelAnimationFrame(readyPillAnimationFrame)
    }
})
</script>
