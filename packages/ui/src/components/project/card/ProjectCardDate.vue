<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { CalendarIcon, HistoryIcon } from '@modrinth/assets'
import { capitalizeString } from '@modrinth/utils'
import { computed } from 'vue'

import { defineMessage, useFormatDateTime, useRelativeTime, useVIntl } from '../../../composables'

const { formatMessage } = useVIntl()

const formatRelativeTime = useRelativeTime()
const formatDateTime = useFormatDateTime({
    timeStyle: 'short',
    dateStyle: 'long',
})

const props = defineProps<{
    date: Date
    relativeLabel?: string
    type:
        | 'updated'
        | 'published'
        | 'created'
        | 'projectModified'
        | 'releaseUpdated'
        | 'projectPublished'
        | 'firstRelease'
}>()

const formattedDate = computed(() => formatDateTime(props.date))

const types = {
    projectPublished: {
        icon: CalendarIcon,
        tooltip: defineMessage({
            id: 'project-card.date.project-published.tooltip',
            defaultMessage: 'Project first published {date}',
        }),
    },
    firstRelease: {
        icon: CalendarIcon,
        tooltip: defineMessage({
            id: 'project-card.date.first-release.tooltip',
            defaultMessage: 'First release published {date}',
        }),
    },
    created: {
        icon: CalendarIcon,
        tooltip: defineMessage({
            id: 'project-card.date.created.tooltip',
            defaultMessage: 'Project created {date}',
        }),
    },
    projectModified: {
        icon: HistoryIcon,
        tooltip: defineMessage({
            id: 'project-card.date.project-modified.tooltip',
            defaultMessage: 'Project modified {date}',
        }),
    },
    releaseUpdated: {
        icon: HistoryIcon,
        tooltip: defineMessage({
            id: 'project-card.date.release-updated.tooltip',
            defaultMessage: 'Latest release published {date}',
        }),
    },
    updated: {
        icon: HistoryIcon,
        tooltip: defineMessage({
            id: 'project-card.date.updated.tooltip',
            defaultMessage: 'Updated {date}',
        }),
    },
    published: {
        icon: CalendarIcon,
        tooltip: defineMessage({
            id: 'project-card.date.published.tooltip',
            defaultMessage: 'Published {date}',
        }),
    },
}

const tooltip = computed(() =>
    capitalizeString(formatMessage(types[props.type].tooltip, { date: formattedDate.value })),
)
</script>

<template>
    <div v-tooltip="tooltip" class="flex items-center gap-2 smart-clickable:allow-pointer-events">
        <component :is="types[props.type].icon" class="size-5 shrink-0" />
        {{ capitalizeString(relativeLabel ?? formatRelativeTime(date)) }}
    </div>
</template>
