<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<template>
    <JavaDetectionModal ref="detectJavaModal" @submit="commitSelection" />
    <div
        :id="props.id"
        class="flex w-full min-w-0 flex-wrap items-center gap-2"
        :class="{ compact }"
    >
        <div class="flex min-w-0 grow basis-64 items-center gap-2">
            <StyledInput
                autocomplete="off"
                :disabled="props.disabled || selectingJava"
                :model-value="draftPath"
                :placeholder="placeholder ?? '/path/to/java'"
                wrapper-class="flex-1 min-w-0"
                @update:model-value="
                    (val) => {
                        draftPath = val
                    }
                "
                @focusout="commitDraft"
            />
            <IconButton
                :label="formatMessage(messages.testInstallation)"
                :type="testColor ? 'colored-text' : 'base'"
                :color="testColor"
                class="!shadow-none"
                :disabled="
                    !props.modelValue?.path || testingJava || props.disabled || selectingJava
                "
                @click="runTest(props.modelValue?.path)"
                @mouseenter="!props.disabled && (hoveringTest = true)"
                @mouseleave="hoveringTest = false"
            >
                <SpinnerIcon v-if="testingJava" class="animate-spin h-4 w-4" />
                <CheckCircleIcon
                    v-else-if="testingJavaSuccess === true && !hoveringTest"
                    class="h-4 w-4"
                />
                <XCircleIcon
                    v-else-if="testingJavaSuccess === false && !hoveringTest"
                    class="h-4 w-4"
                />
                <RefreshCwIcon v-else-if="!props.disabled" class="h-4 w-4" />
            </IconButton>
        </div>
        <span class="m-0 flex max-w-full flex-wrap items-center gap-2">
            <Button
                v-if="props.version"
                v-tooltip="
                    recommendedInstalled ? formatMessage(messages.alreadyInstalled) : undefined
                "
                class="!shadow-none"
                :aria-label="formatMessage(messages.installRecommended)"
                :disabled="
                    props.disabled || selectingJava || installingJava || recommendedInstalled
                "
                @click="reinstallJava"
                ><DownloadIcon />
                {{
                    installingJava
                        ? formatMessage(commonMessages.installingLabel)
                        : formatMessage(messages.installRecommended)
                }}
            </Button>
            <Button
                class="!shadow-none"
                :aria-label="
                    formatMessage(props.selectAllVersions ? messages.select : messages.detect)
                "
                :disabled="props.disabled || selectingJava"
                @click="autoDetect"
                ><SearchIcon />
                {{ formatMessage(props.selectAllVersions ? messages.select : messages.detect) }}
            </Button>
            <Button
                class="!shadow-none"
                :aria-label="formatMessage(messages.browseForExecutable)"
                :disabled="props.disabled || selectingJava"
                @click="handleJavaFileInput()"
                ><FolderSearchIcon />
                {{ formatMessage(messages.browse) }}
            </Button>
        </span>
    </div>
</template>

<script setup>
import {
    CheckCircleIcon,
    DownloadIcon,
    FolderSearchIcon,
    RefreshCwIcon,
    SearchIcon,
    SpinnerIcon,
    XCircleIcon,
} from '@modrinth/assets'
import {
    Button,
    commonMessages,
    defineMessages,
    IconButton,
    injectNotificationManager,
    StyledInput,
    useVIntl,
} from '@modrinth/ui'
import { open } from '@tauri-apps/plugin-dialog'
import { computed, ref, watch } from 'vue'

import JavaDetectionModal from '@/components/ui/JavaDetectionModal.vue'
import useJavaTest from '@/composables/useJavaTest'
import { trackEvent } from '@/helpers/analytics'
import { confirmJavaSelection } from '@/helpers/java-selection'
import { auto_install_java, find_filtered_jres } from '@/helpers/jre.js'

const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()

const messages = defineMessages({
    alreadyInstalled: { id: 'app.java.already-installed', defaultMessage: 'Already installed' },
    installRecommended: {
        id: 'app.java.install-recommended',
        defaultMessage: 'Install recommended',
    },
    detect: { id: 'app.java.detect', defaultMessage: 'Detect' },
    select: { id: 'app.java.select', defaultMessage: 'Select' },
    browse: { id: 'app.java.browse', defaultMessage: 'Browse' },
    browseForExecutable: {
        id: 'app.java.browse-for-executable',
        defaultMessage: 'Browse for Java executable',
    },
    testInstallation: {
        id: 'app.java.test-installation',
        defaultMessage: 'Test Java installation',
    },
})

const props = defineProps({
    id: {
        type: String,
        required: false,
        default: null,
    },
    version: {
        type: Number,
        required: false,
        default: null,
    },
    modelValue: {
        type: Object,
        default: () => ({
            path: '',
            version: '',
        }),
    },
    saveSelection: {
        type: Function,
        default: null,
    },
    disabled: {
        type: Boolean,
        required: false,
        default: false,
    },
    placeholder: {
        type: String,
        required: false,
        default: null,
    },
    compact: {
        type: Boolean,
        default: false,
    },
    selectAllVersions: {
        type: Boolean,
        default: false,
    },
})

const emit = defineEmits(['update:modelValue', 'commit'])

const {
    testingJava,
    javaTestResult: testingJavaSuccess,
    testJavaInstallationDebounced,
    testJavaInstallation,
} = useJavaTest()
const recommendedJavaTest = useJavaTest()

const installingJava = ref(false)
const draftPath = ref(props.modelValue?.path ?? '')
const selectingJava = ref(false)
const hoveringTest = ref(false)
const testVersion = computed(() => (props.selectAllVersions ? null : props.version))
const testColor = computed(() => {
    if (hoveringTest.value || testingJava.value || testingJavaSuccess.value === null)
        return undefined
    return testingJavaSuccess.value ? 'green' : 'red'
})
const recommendedInstalled = computed(() => {
    if (props.version == null) return false
    if (props.selectAllVersions) return recommendedJavaTest.javaTestResult.value === true
    return testingJavaSuccess.value === true
})
let hasInitialized = false

async function runTest(path) {
    await Promise.all([
        testJavaInstallation(path, testVersion.value, true),
        recommendedJavaTest.testJavaInstallation(
            props.version && props.selectAllVersions ? path : '',
            props.version,
        ),
    ])
}

function commitDraft() {
    const path = draftPath.value.trim()
    if (path !== (props.modelValue?.path ?? '')) void commitSelection({ path })
}

async function commitSelection(javaVersion) {
    if (selectingJava.value || props.disabled) return
    const previousPath = props.modelValue?.path
    const context = [props.id, props.version, props.selectAllVersions]
    selectingJava.value = true
    try {
        const selected = await confirmJavaSelection(javaVersion, formatMessage)
        if (
            !selected ||
            props.disabled ||
            props.modelValue?.path !== previousPath ||
            context.some(
                (value, index) =>
                    value !== [props.id, props.version, props.selectAllVersions][index],
            )
        ) {
            draftPath.value = props.modelValue?.path ?? ''
            return
        }
        if (props.saveSelection) {
            const saved = await props.saveSelection(selected)
            draftPath.value = saved?.path ?? ''
            return
        }
        draftPath.value = selected.path ?? ''
        emit('update:modelValue', selected)
        emit('commit', selected)
    } catch (error) {
        draftPath.value = props.modelValue?.path ?? ''
        handleError(error)
    } finally {
        selectingJava.value = false
    }
}

watch(
    [
        () => props.modelValue,
        () => props.modelValue?.path,
        () => props.version,
        () => props.selectAllVersions,
    ],
    ([, newPath]) => {
        const path = newPath ?? ''
        const recommendedPath = props.version && props.selectAllVersions ? path : ''
        draftPath.value = path
        if (hasInitialized) {
            testJavaInstallationDebounced(path, testVersion.value)
            recommendedJavaTest.testJavaInstallationDebounced(recommendedPath, props.version)
        } else {
            testJavaInstallation(path, testVersion.value)
            recommendedJavaTest.testJavaInstallation(recommendedPath, props.version)
            hasInitialized = Boolean(path)
        }
    },
    { immediate: true },
)

async function handleJavaFileInput() {
    const filePath = await open()

    if (filePath) {
        trackEvent('JavaManualSelect', {
            version: props.version,
        })

        await commitSelection({ path: filePath.path ?? filePath })
    }
}

const detectJavaModal = ref(null)
async function autoDetect() {
    const filterVersion = props.selectAllVersions ? null : props.version
    if (!props.compact) {
        detectJavaModal.value.show(filterVersion, props.modelValue)
    } else {
        const versions = await find_filtered_jres(filterVersion, false, false).catch(handleError)
        if (versions?.length > 0) {
            await commitSelection(versions[0])
        }
    }
}

async function reinstallJava() {
    installingJava.value = true
    try {
        const path = await auto_install_java(props.version).catch(handleError)
        if (!path) return

        trackEvent('JavaReInstall', { path: path, version: props.version })
        await commitSelection({ path })
    } finally {
        installingJava.value = false
    }
}
</script>

<style lang="scss" scoped></style>
