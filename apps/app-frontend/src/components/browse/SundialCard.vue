<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { BookmarkFilledIcon, BookmarkIcon, PlusIcon } from '@modrinth/assets'
import {
    Button,
    ButtonLink,
    commonMessages,
    defineMessages,
    injectNotificationManager,
    ProjectCard,
    useVIntl,
} from '@modrinth/ui'
import { useNow } from '@vueuse/core'
import dayjs from 'dayjs'
import { computed } from 'vue'

import sunrise from '@/assets/sunrise.svg?url'
import { sundialProject, useSundialFavorite } from '@/composables/browse/use-sundial-favorite'

const props = defineProps<{ layout: 'list' | 'compact' | 'grid' }>()

const updateDate = '2026-12-25'
const now = useNow({ interval: 60_000 })
const { formatMessage, locale } = useVIntl()
const { handleError } = injectNotificationManager()
const { savedAt, toggle } = useSundialFavorite()
const actionSize = computed(() => (props.layout === 'compact' ? '2xs' : 'md'))
const messages = defineMessages({
    add: { id: 'app.content-favorites.add', defaultMessage: 'Add to favorites' },
    remove: { id: 'app.content-favorites.remove', defaultMessage: 'Remove from favorites' },
})
const favoriteLabel = computed(() => formatMessage(savedAt.value ? messages.remove : messages.add))
const relativeDateLabel = computed(() => {
    const days = dayjs(updateDate).diff(dayjs(now.value).startOf('day'), 'day')
    return new Intl.RelativeTimeFormat(locale.value, {
        numeric: days === 0 ? 'auto' : 'always',
    }).format(days, 'day')
})

function toggleFavorite() {
    try {
        toggle()
    } catch (error) {
        handleError(error)
    }
}
</script>

<template>
    <ProjectCard
        :layout="layout"
        :link="sundialProject.url"
        :title="sundialProject.title"
        :summary="sundialProject.summary"
        source-label="Axolotl"
        :tags="[...sundialProject.tags]"
        :icon-url="sunrise"
        icon-fit="cover"
        :banner="sunrise"
        :downloads="0"
        :date-updated="updateDate"
        :relative-date-label="relativeDateLabel"
        :environment="{ clientSide: 'required', serverSide: 'unsupported' }"
    >
        <template #actions>
            <div class="flex gap-2">
                <ButtonLink
                    :href="sundialProject.url"
                    :size="actionSize"
                    type="outlined"
                    color="brand"
                >
                    <PlusIcon />
                    {{ formatMessage(commonMessages.installButton) }}
                </ButtonLink>
                <Button
                    v-tooltip="favoriteLabel"
                    circular
                    icon-only
                    type="quiet"
                    :size="actionSize"
                    :label="favoriteLabel"
                    :color="savedAt ? 'brand' : undefined"
                    :aria-pressed="!!savedAt"
                    @click.stop="toggleFavorite"
                >
                    <BookmarkFilledIcon v-if="savedAt" />
                    <BookmarkIcon v-else />
                </Button>
            </div>
        </template>
    </ProjectCard>
</template>
