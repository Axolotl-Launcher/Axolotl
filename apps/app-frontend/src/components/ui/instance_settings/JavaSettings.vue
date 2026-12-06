<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { Checkbox, defineMessages, injectNotificationManager, Slider, useVIntl } from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import { platform } from '@tauri-apps/plugin-os'
import { computed, ref, watch } from 'vue'

import EnvironmentVariablesInput from '@/components/ui/EnvironmentVariablesInput.vue'
import JavaArgumentsInput from '@/components/ui/JavaArgumentsInput.vue'
import JavaSelector from '@/components/ui/JavaSelector.vue'
import MemoryAllocationDisplay from '@/components/ui/MemoryAllocationDisplay.vue'
import useMemorySlider from '@/composables/useMemorySlider'
import { collectGcContext, extractJavaMajorVersion } from '@/helpers/gc/context'
import type { GcContext } from '@/helpers/gc/types'
import { edit, get_content_snapshot, get_optimal_jre_key } from '@/helpers/instance'
import { confirmJavaSelection } from '@/helpers/java-selection'
import { get } from '@/helpers/settings'
import { injectInstanceSettings } from '@/providers/instance-settings'

import type { AppSettings, GameInstance } from '../../../helpers/types'

const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()
const messages = defineMessages({
    javaInstallation: {
        id: 'instance.settings.tabs.java.java-installation',
        defaultMessage: 'Java installation',
    },
    customJavaInstallation: {
        id: 'instance.settings.tabs.java.custom-java-installation',
        defaultMessage: 'Use a custom Java installation for this instance',
    },
    javaPathPlaceholder: {
        id: 'instance.settings.tabs.java.java-path-placeholder',
        defaultMessage: '/path/to/java',
    },
    javaMemory: {
        id: 'instance.settings.tabs.java.java-memory',
        defaultMessage: 'Memory allocated',
    },
    customMemoryAllocation: {
        id: 'instance.settings.tabs.java.custom-memory-allocation',
        defaultMessage: 'Custom memory allocation',
    },
    automaticMemory: {
        id: 'instance.settings.tabs.java.automatic-memory',
        defaultMessage: 'Automatically allocate memory at launch',
    },
    optimizeMemoryBeforeLaunch: {
        id: 'instance.settings.tabs.java.optimize-memory-before-launch',
        defaultMessage: 'Optimize memory before launching the game',
    },
    optimizeMemoryBeforeLaunchDescription: {
        id: 'instance.settings.tabs.java.optimize-memory-before-launch-description',
        defaultMessage: 'Waits for Windows memory optimization to finish before starting the game.',
    },
    javaArguments: {
        id: 'instance.settings.tabs.java.java-arguments',
        defaultMessage: 'Java arguments',
    },
    customJavaArguments: {
        id: 'instance.settings.tabs.java.custom-java-arguments',
        defaultMessage: 'Custom Java arguments',
    },
    enterJavaArguments: {
        id: 'instance.settings.tabs.java.enter-java-arguments',
        defaultMessage: 'Enter Java arguments...',
    },
    javaEnvironmentVariables: {
        id: 'instance.settings.tabs.java.environment-variables',
        defaultMessage: 'Environment variables',
    },
    customEnvironmentVariables: {
        id: 'instance.settings.tabs.java.custom-environment-variables',
        defaultMessage: 'Custom environment variables',
    },
    enterEnvironmentVariables: {
        id: 'instance.settings.tabs.java.enter-environment-variables',
        defaultMessage: 'Enter environmental variables...',
    },
})

const { instance } = injectInstanceSettings()
const instanceId = instance.value.id
const supportsMemoryOptimization = platform() === 'windows'

const globalSettings = (await get().catch(handleError)) as unknown as AppSettings
const optimalJavaQuery = useQuery({
    queryKey: ['instance', instanceId, 'optimal-java'],
    queryFn: () => get_optimal_jre_key(instanceId),
    retry: false,
    refetchOnWindowFocus: false,
})
const optimalJava = computed(() => optimalJavaQuery.data.value ?? null)
const requiredJavaVersion = computed(() => optimalJava.value?.parsed_version ?? null)
watch(optimalJavaQuery.error, (error) => {
    if (error) handleError(error)
})

const overrideJavaInstall = ref(!!instance.value.java_path)
const overrideJava = ref<{ path: string; parsed_version?: string | number }>({
    path: instance.value.java_path ?? '',
})
const displayedJava = computed({
    get: () => ({
        ...(optimalJava.value ?? {}),
        ...(overrideJavaInstall.value ? overrideJava.value : {}),
        path: overrideJavaInstall.value ? overrideJava.value.path : (optimalJava.value?.path ?? ''),
    }),
    set: (value) => {
        overrideJava.value = value
    },
})

async function setOverrideJavaInstall(enabled: boolean) {
    if (enabled) {
        const candidate = overrideJava.value.path
            ? overrideJava.value
            : { path: optimalJava.value?.path ?? '' }
        try {
            const selected = await confirmJavaSelection(candidate, formatMessage)
            if (!selected) return
            overrideJava.value = selected
        } catch (error) {
            handleError(error)
            return
        }
    }
    overrideJavaInstall.value = enabled
}

const overrideJavaArgs = ref((instance.value.extra_launch_args?.length ?? 0) > 0)
const javaArgs = ref(
    (instance.value.extra_launch_args ?? globalSettings?.extra_launch_args ?? []).join(' '),
)

const overrideEnvVars = ref(instance.value.custom_env_vars != null)
const envVars = ref(instance.value.custom_env_vars ?? globalSettings?.custom_env_vars ?? [])

const defaultMemory = { maximum: 2048, automatic: true, optimize_before_launch: false }
const overrideMemorySettings = ref(!!instance.value.memory)
const memory = ref({
    ...defaultMemory,
    ...(instance.value.memory ?? globalSettings?.memory),
})
const effectiveMemory = computed(() =>
    overrideMemorySettings.value ? memory.value : { ...defaultMemory, ...globalSettings?.memory },
)
// Choosing a custom allocation means choosing a number, so it must not stay
// under the automatic allocation inherited from the global settings.
watch(overrideMemorySettings, (enabled) => {
    if (enabled) memory.value.automatic = false
})
const memData = useMemorySlider()
const maxMemory = memData.maxMemory
const snapPoints = memData.snapPoints

const gcContext = ref<GcContext | null>(null)
const contentQuery = useQuery({
    queryKey: ['instance', instanceId, 'local-content-snapshot'],
    queryFn: () => get_content_snapshot(instanceId, true),
    retry: false,
    refetchOnWindowFocus: false,
})
const modCount = computed(
    () =>
        contentQuery.data.value?.items.filter(
            (item) => item.projectType === 'mod' && item.materializationState === 'present',
        ).length ?? 0,
)
watch(
    [
        () => effectiveMemory.value.maximum,
        () => displayedJava.value.parsed_version,
        () => instance.value.loader,
        modCount,
    ],
    async ([allocatedMemory, javaVersion, loader, count], _, onCleanup) => {
        let active = true
        onCleanup(() => (active = false))
        const context = await collectGcContext(
            allocatedMemory,
            loader,
            extractJavaMajorVersion(javaVersion),
            count,
        )
        if (active) gcContext.value = context
    },
    { immediate: true },
)

const editInstanceObject = computed(() => ({
    java_path:
        overrideJavaInstall.value && overrideJava.value.path
            ? overrideJava.value.path.replace('java.exe', 'javaw.exe')
            : null,
    extra_launch_args: overrideJavaArgs.value
        ? javaArgs.value.trim().split(/\s+/).filter(Boolean)
        : null,
    memory: overrideMemorySettings.value ? memory.value : null,
}))

let saveQueue = Promise.resolve()
function saveInstancePatch(patch: Partial<GameInstance>) {
    const snapshot = JSON.parse(JSON.stringify(patch)) as Partial<GameInstance>
    saveQueue = saveQueue.then(() => edit(instanceId, snapshot)).catch(handleError)
}

watch(
    [overrideEnvVars, envVars],
    () => {
        saveInstancePatch({ custom_env_vars: overrideEnvVars.value ? envVars.value : null })
    },
    { deep: true },
)

watch(
    [overrideJavaInstall, overrideJava, overrideJavaArgs, javaArgs, overrideMemorySettings, memory],
    () => {
        saveInstancePatch(editInstanceObject.value)
    },
    { deep: true },
)
</script>

<template>
    <div>
        <h2 class="m-0 mb-2 block text-base font-extrabold text-[var(--color-text-primary)]">
            {{ formatMessage(messages.javaInstallation) }}
        </h2>
        <Checkbox
            :model-value="overrideJavaInstall"
            :label="formatMessage(messages.customJavaInstallation)"
            class="mb-2"
            @update:model-value="setOverrideJavaInstall"
        />
        <JavaSelector
            v-model="displayedJava"
            :disabled="!overrideJavaInstall"
            :placeholder="formatMessage(messages.javaPathPlaceholder)"
            :version="requiredJavaVersion ?? undefined"
            select-all-versions
        />

        <h2 class="mb-1 mt-4 block text-base font-extrabold text-[var(--color-text-primary)]">
            {{ formatMessage(messages.javaMemory) }}
        </h2>
        <Checkbox
            v-model="overrideMemorySettings"
            :label="formatMessage(messages.customMemoryAllocation)"
            class="mb-2"
        />
        <Checkbox
            v-if="overrideMemorySettings"
            v-model="memory.automatic"
            :label="formatMessage(messages.automaticMemory)"
            class="mb-2"
        />
        <div
            v-if="supportsMemoryOptimization && overrideMemorySettings"
            class="mb-2 flex flex-col gap-1"
        >
            <Checkbox
                v-model="memory.optimize_before_launch"
                :label="formatMessage(messages.optimizeMemoryBeforeLaunch)"
            />
            <p class="m-0 text-xs leading-tight text-[var(--color-text-tertiary)]">
                {{ formatMessage(messages.optimizeMemoryBeforeLaunchDescription) }}
            </p>
        </div>
        <Slider
            id="max-memory"
            v-model="memory.maximum"
            :disabled="!overrideMemorySettings || memory.automatic"
            :min="512"
            :max="maxMemory"
            :step="64"
            :snap-points="snapPoints"
            :snap-range="512"
            unit="MB"
        />
        <MemoryAllocationDisplay :instance-id="instance.id" :memory="effectiveMemory" />

        <h2 class="mb-1 mt-4 block text-base font-extrabold text-[var(--color-text-primary)]">
            {{ formatMessage(messages.javaArguments) }}
        </h2>
        <Checkbox
            v-model="overrideJavaArgs"
            :label="formatMessage(messages.customJavaArguments)"
            class="my-1"
        />
        <JavaArgumentsInput
            id="java-args"
            v-model="javaArgs"
            :disabled="!overrideJavaArgs"
            :gc-context="gcContext ?? undefined"
            :show-auto-details="true"
            :placeholder="formatMessage(messages.enterJavaArguments)"
        />

        <h2 class="mb-1 mt-4 block text-base font-extrabold text-[var(--color-text-primary)]">
            {{ formatMessage(messages.javaEnvironmentVariables) }}
        </h2>
        <Checkbox
            v-model="overrideEnvVars"
            :label="formatMessage(messages.customEnvironmentVariables)"
            class="mb-2"
        />
        <EnvironmentVariablesInput
            id="env-vars"
            v-model="envVars"
            autocomplete="off"
            :disabled="!overrideEnvVars"
            :placeholder="formatMessage(messages.enterEnvironmentVariables)"
        />
    </div>
</template>
