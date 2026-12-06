<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { PlusIcon } from '@modrinth/assets'
import { Button, defineMessages, injectNotificationManager, NavTabs, useVIntl } from '@modrinth/ui'
import { useRoute, useRouter } from 'vue-router'

import { NewInstanceImage } from '@/assets/icons'
import { useInstanceList } from '@/composables/instances/use-instance-list'
import { useBreadcrumbs } from '@/store/breadcrumbs.js'

const { handleError } = injectNotificationManager()
const route = useRoute()
const router = useRouter()
const breadcrumbs = useBreadcrumbs()
const { formatMessage } = useVIntl()

const messages = defineMessages({
    library: { id: 'app.library.title', defaultMessage: 'Library' },
    allInstances: { id: 'app.library.tabs.all-instances', defaultMessage: 'All instances' },
    modpacks: { id: 'app.library.tabs.modpacks', defaultMessage: 'Modpacks' },
    servers: { id: 'app.library.tabs.servers', defaultMessage: 'Servers' },
    custom: { id: 'app.library.tabs.custom', defaultMessage: 'Custom' },
    shared: { id: 'app.library.tabs.shared', defaultMessage: 'Shared with me' },
    saved: { id: 'app.library.tabs.saved', defaultMessage: 'Saved' },
    noInstances: { id: 'app.library.no-instances', defaultMessage: 'No instances found' },
    createInstance: {
        id: 'app.library.create-instance',
        defaultMessage: 'Create new instance',
    },
})

breadcrumbs.setRootContext({ name: formatMessage(messages.library), link: route.path })

const { data: instances, load } = useInstanceList(handleError)
if (!instances.value) await load().catch(() => {})
</script>

<template>
    <div class="p-6 flex flex-col gap-3">
        <h1 class="m-0 text-2xl hidden">{{ formatMessage(messages.library) }}</h1>
        <NavTabs
            route-sync
            :links="[
                { label: formatMessage(messages.allInstances), href: `/library` },
                { label: formatMessage(messages.modpacks), href: `/library/modpacks` },
                { label: formatMessage(messages.servers), href: `/library/servers` },
                { label: formatMessage(messages.custom), href: `/library/custom` },
                { label: formatMessage(messages.shared), href: `/library/shared`, shown: false },
                { label: formatMessage(messages.saved), href: `/library/saved`, shown: false },
            ]"
        />
        <template v-if="instances && instances.length > 0">
            <RouterView v-if="route.path.startsWith('/library')" :instances="instances" />
        </template>
        <div
            v-else-if="instances"
            class="no-instance flex flex-col items-center justify-center h-full gap-3"
        >
            <div class="icon">
                <NewInstanceImage />
            </div>
            <h3>{{ formatMessage(messages.noInstances) }}</h3>
            <Button type="colored" color="brand" @click="router.push('/create')"
                ><PlusIcon />
                {{ formatMessage(messages.createInstance) }}
            </Button>
        </div>
    </div>
</template>

<style lang="scss" scoped>
.no-instance {
    p,
    h3 {
        margin: 0;
    }

    .icon {
        svg {
            width: 10rem;
            height: 10rem;
        }
    }
}
</style>
