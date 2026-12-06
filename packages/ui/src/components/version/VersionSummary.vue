<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<template>
    <div
        class="grid grid-cols-[min-content_auto_min-content_min-content] items-center gap-2 rounded-2xl border-[1px] border-divider bg-bg p-2"
    >
        <VersionChannelIndicator :channel="version.version_type" />
        <div class="flex min-w-0 flex-col gap-1">
            <h1
                class="my-0 truncate text-nowrap text-base font-extrabold leading-none text-[var(--color-text-primary)]"
            >
                {{ version.version_number }}
            </h1>
            <p
                class="m-0 truncate text-nowrap text-xs font-semibold text-[var(--color-text-tertiary)]"
            >
                {{ version.name }}
            </p>
        </div>
        <ButtonLink
            type="colored"
            color="brand"
            :href="downloadUrl"
            :download="primaryFilename"
            class="min-w-0"
            @click="emit('onDownload')"
        >
            <DownloadIcon aria-hidden="true" />
            {{ formatMessage(commonMessages.downloadButton) }}
        </ButtonLink>
        <Button
            circular
            icon-only
            class="min-w-0"
            :aria-label="formatMessage(messages.viewVersion)"
            @click="
                emit(
                    'onNavigate',
                    `/project/${props.version.project_id}/version/${props.version.id}`,
                )
            "
            ><ExternalIcon aria-hidden="true" />
        </Button>
    </div>
</template>

<script setup lang="ts">
import { DownloadIcon, ExternalIcon } from '@modrinth/assets'
import type { Version, VersionFile } from '@modrinth/utils'
import { computed } from 'vue'

import Button from '#ui/components/base/buttons/Button.vue'
import ButtonLink from '#ui/components/base/buttons/ButtonLink.vue'
import { commonMessages } from '#ui/utils/common-messages'

import { defineMessages, useVIntl } from '../../composables/i18n'
import { VersionChannelIndicator } from '../index'

const { formatMessage } = useVIntl()

const messages = defineMessages({
    viewVersion: {
        id: 'version.summary.view-version',
        defaultMessage: 'View version',
    },
})

const props = defineProps<{
    version: Version
    decorateDownloadUrl?: (url: string) => string
}>()

const primaryFile = computed<VersionFile>(
    () => props.version.files.find((x) => x.primary) || props.version.files[0],
)

const downloadUrl = computed(() => {
    const raw = primaryFile.value.url
    return props.decorateDownloadUrl ? props.decorateDownloadUrl(raw) : raw
})

const primaryFilename = computed(() => primaryFile.value.filename)

const emit = defineEmits<{
    onDownload: []
    onNavigate: [url: string]
}>()
</script>
