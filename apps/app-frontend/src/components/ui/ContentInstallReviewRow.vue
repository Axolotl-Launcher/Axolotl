<script setup lang="ts">
import { XIcon } from '@modrinth/assets'
import { Avatar, Button } from '@modrinth/ui'

defineProps<{
    title: string
    iconUrl?: string | null
    removeLabel?: string
    wrapTitle?: boolean
}>()
defineEmits<{ remove: [] }>()
</script>

<template>
    <div
        class="flex items-center gap-3 rounded-lg border border-solid border-surface-4 bg-surface-2 p-3"
    >
        <Avatar :src="iconUrl" :alt="title" size="2.5rem" :tint-by="title" no-shadow />
        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span
                class="block font-semibold text-[var(--color-text-primary)]"
                :class="wrapTitle ? 'break-all' : 'truncate'"
                :title="title"
                >{{ title }}</span
            >
            <slot />
        </div>
        <Button
            v-if="removeLabel"
            type="quiet"
            circular
            icon-only
            :aria-label="removeLabel"
            @click="$emit('remove')"
        >
            <XIcon />
        </Button>
    </div>
</template>
