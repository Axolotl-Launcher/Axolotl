<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
/**
 * If `pending` is false on mount and never becomes true, the slot renders with no
 * enter transition (cache-hit fast path). After a real pending phase, transitions
 * behave as before for subsequent toggles.
 */
import type { Ref } from 'vue'
import { computed, onBeforeUnmount, ref, toRef, watch } from 'vue'

import { injectLoadingState } from '#ui/providers/loading-state'

defineOptions({
    inheritAttrs: false,
})

const props = withDefaults(
    defineProps<{
        /** True while wrapped content loads. The optional pending slot renders and loading bar runs. */
        pending: boolean | Ref<boolean>
        /** Fade duration applied to the slot when content reveals. */
        duration?: number
        /** When true, do NOT register a token with the global loading bar — only fade locally. */
        silent?: boolean
    }>(),
    {
        duration: 200,
        silent: false,
    },
)

const pendingRef = toRef(props, 'pending') as Ref<boolean | Ref<boolean>>
const resolvedPending = computed(() => {
    const v = pendingRef.value
    if (typeof v === 'boolean') return v
    return Boolean((v as Ref<boolean>).value)
})

const hasBeenPending = ref(false)
const useShell = computed(() => resolvedPending.value || hasBeenPending.value)

const loadingState = injectLoadingState(null)
let token: symbol | null = null

function release() {
    if (token && loadingState) {
        loadingState.end(token)
    }
    token = null
}

watch(
    resolvedPending,
    (now) => {
        if (now) {
            hasBeenPending.value = true
        }
        if (loadingState && !props.silent && typeof window !== 'undefined') {
            if (now) {
                if (!token) token = loadingState.begin()
            } else {
                release()
            }
        }
    },
    { immediate: true },
)

onBeforeUnmount(release)
</script>

<template>
    <template v-if="useShell">
        <Transition name="ready-fade" mode="out-in" :duration="props.duration">
            <div v-if="!resolvedPending" key="content" class="w-full">
                <slot />
            </div>
            <div v-else key="pending" class="w-full h-full">
                <slot name="pending" />
            </div>
        </Transition>
    </template>
    <slot v-else />
</template>

<style scoped>
.ready-fade-enter-active,
.ready-fade-leave-active {
    transition: opacity v-bind('`${props.duration}ms`') ease-in-out;
}

.ready-fade-enter-from,
.ready-fade-leave-to {
    opacity: 0;
}
</style>
