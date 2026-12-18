<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { DownloadIcon } from '@modrinth/assets'
import { ButtonLink, commonMessages, ProjectCard, useVIntl } from '@modrinth/ui'
import { useNow } from '@vueuse/core'
import dayjs from 'dayjs'
import { computed } from 'vue'

import sunrise from '@/assets/sunrise.svg?url'

defineProps<{ layout: 'list' | 'compact' | 'grid' }>()

const projectUrl = 'https://github.com/Axolotl-Launcher/Project-Sundial'
const updateDate = '2026-12-25'
const now = useNow({ interval: 60_000 })
const { formatMessage, locale } = useVIntl()
const relativeDateLabel = computed(() => {
    const days = dayjs(updateDate).diff(dayjs(now.value).startOf('day'), 'day')
    return new Intl.RelativeTimeFormat(locale.value, {
        numeric: days === 0 ? 'auto' : 'always',
    }).format(days, 'day')
})
</script>

<template>
    <ProjectCard
        :layout="layout"
        :link="projectUrl"
        title="Project Sundial"
        summary="New Journey"
        source-label="Axolotl"
        :tags="['lightweight', 'optimization']"
        :icon-url="sunrise"
        :banner="sunrise"
        :downloads="0"
        :date-updated="updateDate"
        :relative-date-label="relativeDateLabel"
        :environment="{ clientSide: 'required', serverSide: 'unsupported' }"
    >
        <template #actions>
            <ButtonLink
                :href="projectUrl"
                :size="layout === 'compact' ? '2xs' : 'md'"
                color="brand"
            >
                <DownloadIcon />
                {{ formatMessage(commonMessages.installButton) }}
            </ButtonLink>
        </template>
    </ProjectCard>
</template>
