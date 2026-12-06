<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { computed } from 'vue'

import { defineMessage, type MessageDescriptor, useVIntl } from '../../../composables'
import { SERVER_REGIONS } from '../../../utils'
import { TagItem } from '../../base'

const { region } = defineProps<{
    region: string
}>()

const { formatMessage } = useVIntl()

const tooltip = defineMessage({
    id: 'project.server.region.tooltip',
    defaultMessage: 'Server hosted in {regionName}',
})

const regionName = computed(() => {
    const name = (SERVER_REGIONS as Record<string, MessageDescriptor | undefined>)[region]
    if (name) return formatMessage(name)

    return region
})
</script>
<template>
    <TagItem v-tooltip="formatMessage(tooltip, { regionName })">{{ regionName }}</TagItem>
</template>
