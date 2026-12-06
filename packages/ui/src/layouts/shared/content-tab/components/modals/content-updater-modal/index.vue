<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<template>
    <NewModal
        ref="modal"
        :max-width="showSimplifiedWarning ? '480px' : 'min(928px, calc(95vw - 10rem))'"
        :width="showSimplifiedWarning ? '480px' : 'min(928px, calc(95vw - 10rem))'"
        :on-hide="handleModalHide"
        :disable-close="actionLoading"
        :no-padding="!showSimplifiedWarning"
    >
        <template #title>
            <Avatar
                v-if="projectIconUrl"
                :src="projectIconUrl"
                size="3rem"
                :tint-by="projectName"
            />
            <span class="text-lg font-extrabold text-[var(--color-text-primary)]">{{
                header ?? defaultHeader
            }}</span>
        </template>

        <!-- Simplified warning when no version data is available (e.g. drag & drop) -->
        <template v-if="showSimplifiedWarning">
            <div class="p-6">
                <Admonition type="warning" :body="warning ?? ''" />
                <p v-if="actionError" class="mb-0 text-red" role="alert">{{ actionError }}</p>
            </div>
        </template>

        <!-- Full version picker layout -->
        <template v-else>
            <div
                class="flex h-[min(550px,calc(95vh-10rem))] border-solid border-transparent border-[1px] border-b-surface-4"
            >
                <div class="w-[300px] flex flex-col relative bg-surface-3">
                    <div class="p-4 pb-2">
                        <StyledInput
                            v-model="searchQuery"
                            :icon="SearchIcon"
                            type="text"
                            :placeholder="formatMessage(messages.searchVersionPlaceholder)"
                            wrapper-class="w-full"
                        />
                    </div>

                    <div class="flex-1 overflow-y-auto px-4" :class="isModpack ? 'pb-4' : 'pb-16'">
                        <div
                            v-if="loading && versions.length === 0"
                            class="flex flex-col items-center justify-center h-full gap-2"
                        >
                            <SpinnerIcon
                                class="h-8 w-8 animate-spin text-[var(--color-text-tertiary)]"
                            />
                            <span class="text-sm text-[var(--color-text-tertiary)]">{{
                                formatMessage(messages.loadingVersions)
                            }}</span>
                        </div>
                        <div
                            v-else-if="loadingError && versions.length === 0"
                            class="flex flex-col gap-3 py-4"
                            role="alert"
                        >
                            <p class="m-0">{{ loadingError }}</p>
                            <Button @click="emit('retry')">{{
                                formatMessage(commonMessages.retryButton)
                            }}</Button>
                        </div>
                        <div v-else class="min-h-full">
                            <div class="flex flex-col gap-1.5" role="listbox">
                                <button
                                    v-for="version in filteredVersions"
                                    :key="version.id"
                                    role="option"
                                    :aria-selected="selectedVersion?.id === version.id"
                                    class="flex items-center h-10 px-4 py-2.5 rounded-xl border-none cursor-pointer transition-colors"
                                    :class="[
                                        selectedVersion?.id === version.id
                                            ? 'bg-brand-highlight'
                                            : 'bg-transparent hover:bg-surface-4',
                                    ]"
                                    @mouseenter="handleVersionMouseEnter(version)"
                                    @mouseleave="handleVersionMouseLeave"
                                    @focus="emit('versionHover', version)"
                                    @click="handleVersionSelect(version)"
                                >
                                    <div class="flex items-center justify-between w-full gap-2">
                                        <div class="flex items-center gap-2 min-w-0">
                                            <VersionChannelIndicator
                                                :channel="version.version_type"
                                                size="sm"
                                                class="shrink-0"
                                            />
                                            <span
                                                v-tooltip="version.version_number"
                                                class="font-semibold text-[var(--color-text-primary)] truncate"
                                            >
                                                {{ version.version_number }}
                                            </span>
                                        </div>
                                        <span
                                            v-if="shouldShowBadge(version)"
                                            class="rounded-full text-sm font-medium flex items-center flex-shrink-0 border border-solid"
                                            :class="[
                                                getBadgeClasses(version),
                                                shouldShowIncompatibleBadge(version)
                                                    ? 'p-1'
                                                    : 'px-2.5 py-0.5',
                                            ]"
                                        >
                                            <CircleAlertIcon
                                                v-if="shouldShowIncompatibleBadge(version)"
                                                v-tooltip="
                                                    formatMessage(messages.incompatibleBadge)
                                                "
                                                class="size-4"
                                            />
                                            <template v-else>{{ getBadgeLabel(version) }}</template>
                                        </span>
                                    </div>
                                </button>
                            </div>
                            <div
                                v-if="loading"
                                class="flex items-center justify-center gap-2 p-4 text-sm text-[var(--color-text-tertiary)]"
                                role="status"
                            >
                                <SpinnerIcon class="size-4 animate-spin" />
                                {{ formatMessage(messages.loadingMoreVersions) }}
                            </div>
                            <div
                                v-else-if="loadingError"
                                class="flex flex-col items-start gap-2 p-4 text-sm"
                                role="alert"
                            >
                                <p class="m-0">{{ loadingError }}</p>
                                <Button @click="emit('retry')">{{
                                    formatMessage(commonMessages.retryButton)
                                }}</Button>
                            </div>
                            <div
                                v-else-if="filteredVersions.length === 0"
                                class="p-4 text-center text-[var(--color-text-tertiary)] text-sm"
                            >
                                {{ formatMessage(messages.noVersionsFound) }}
                            </div>
                        </div>
                    </div>

                    <div
                        v-if="!isModpack && !incompatibilityWarningMode"
                        class="absolute bottom-0 left-0 right-0 pointer-events-none flex flex-col items-center justify-end bg-gradient-to-b from-transparent to-bg-raised to-70% pb-3 h-24"
                    >
                        <div class="pointer-events-auto">
                            <Button
                                type="quiet"
                                class="flex items-center gap-1.5"
                                :aria-pressed="!hideIncompatibleState"
                                @click="hideIncompatibleState = !hideIncompatibleState"
                            >
                                <EyeIcon v-if="hideIncompatibleState" class="h-6 w-6" />
                                <EyeOffIcon v-else class="h-6 w-6" />
                                <span class="font-medium">{{
                                    hideIncompatibleState
                                        ? formatMessage(messages.showIncompatible)
                                        : formatMessage(messages.hideIncompatible)
                                }}</span>
                            </Button>
                        </div>
                    </div>
                </div>

                <div class="w-px bg-divider" />

                <div
                    class="flex-1 flex flex-col min-w-0 min-h-0 relative bg-surface-1"
                    aria-live="polite"
                >
                    <div
                        v-if="selectedVersion"
                        class="flex-1 flex flex-col min-w-0 min-h-0 relative"
                    >
                        <div class="bg-bg p-4">
                            <div class="flex flex-col gap-1.5">
                                <div class="flex items-center justify-between">
                                    <div class="flex items-center gap-2">
                                        <span
                                            class="font-semibold text-xl text-[var(--color-text-primary)]"
                                        >
                                            {{ selectedVersion.version_number }}
                                        </span>
                                        <span
                                            class="px-2.5 py-0.5 rounded-full text-sm font-medium flex items-center flex-shrink-0 border border-solid"
                                            :class="getVersionTypeBadgeClasses(selectedVersion)"
                                        >
                                            {{
                                                formatMessage(
                                                    selectedVersion.version_type === 'release'
                                                        ? commonMessages.release
                                                        : selectedVersion.version_type === 'beta'
                                                          ? commonMessages.beta
                                                          : commonMessages.alpha,
                                                )
                                            }}
                                        </span>
                                    </div>
                                    <span class="font-medium text-[var(--color-text-default)]">
                                        {{ formatPublishedDate(selectedVersion.date_published) }}
                                    </span>
                                </div>
                                <div class="flex items-center gap-2">
                                    <div class="flex items-center gap-2 rounded-xl">
                                        <FileTextIcon
                                            class="h-6 w-6 text-[var(--color-text-default)]"
                                        />
                                        <span
                                            class="font-medium text-[var(--color-text-default)]"
                                            >{{
                                                formatMessage(commonMessages.changelogLabel)
                                            }}</span
                                        >
                                    </div>
                                    <span class="w-1.5 h-1.5 rounded-full bg-divider" />
                                    <span class="font-medium text-[var(--color-text-default)]">
                                        {{ formatLoaderGameVersion(selectedVersion) }}
                                    </span>
                                </div>
                            </div>
                        </div>

                        <div class="h-px bg-divider" />

                        <div class="flex-1 min-h-0 bg-bg p-4 overflow-y-auto">
                            <slot name="changelog" :version="selectedVersion">
                                <div
                                    v-if="loadingChangelog"
                                    class="flex flex-col items-center justify-center h-full gap-2"
                                >
                                    <SpinnerIcon
                                        class="h-6 w-6 animate-spin text-[var(--color-text-tertiary)]"
                                    />
                                    <span class="text-sm text-[var(--color-text-tertiary)]">{{
                                        formatMessage(messages.loadingChangelog)
                                    }}</span>
                                </div>
                                <div
                                    v-else-if="selectedVersion.changelog"
                                    class="markdown [&_img]:max-w-full [&_img]:h-auto"
                                    v-html="renderHighlightedString(selectedVersion.changelog)"
                                />
                                <div v-else class="text-[var(--color-text-tertiary)] italic">
                                    {{ formatMessage(messages.noChangelog) }}
                                </div>
                            </slot>
                        </div>

                        <div
                            class="absolute bottom-0 left-0 right-0 h-14 bg-gradient-to-t from-bg to-transparent pointer-events-none"
                        />
                    </div>
                    <div
                        v-else-if="loading || loadingChangelog || props.versions.length > 0"
                        class="flex-1 flex flex-col items-center justify-center h-full gap-2 text-[var(--color-text-tertiary)] bg-bg"
                    >
                        <SpinnerIcon class="h-6 w-6 animate-spin" />
                        <span class="text-sm">{{ formatMessage(messages.loadingChangelog) }}</span>
                    </div>
                    <div
                        v-else
                        class="flex-1 flex items-center justify-center text-[var(--color-text-tertiary)] bg-bg"
                    >
                        {{ formatMessage(messages.selectVersionPrompt) }}
                    </div>
                </div>
            </div>

            <p v-if="actionError" class="m-0 px-4 pt-4 text-red" role="alert">{{ actionError }}</p>
            <div
                class="w-full flex flex-row items-center gap-4 p-4 border-solid border-x-0 border-b-0 border-t border-surface-4"
            >
                <div
                    v-if="showUpdateWarning"
                    class="flex flex-row items-center gap-2 max-w-[55%] flex-1 text-orange mr-auto"
                >
                    <TriangleAlertIcon class="size-6 shrink-0" />
                    <span>{{
                        warning ??
                        formatMessage(
                            incompatibilityWarningMode
                                ? messages.incompatibilityWarning
                                : isApp
                                  ? messages.updateWarningApp
                                  : messages.updateWarningWeb,
                        )
                    }}</span>
                </div>
                <div class="flex flex-row gap-2 shrink-0 ml-auto">
                    <Button type="outlined" :disabled="actionLoading" @click="handleCancel"
                        ><XIcon />
                        {{ formatMessage(commonMessages.cancelButton) }}
                    </Button>
                    <Button
                        v-tooltip="props.actionDisabled ? props.actionDisabledTooltip : undefined"
                        type="colored"
                        :color="incompatibilityWarningMode ? 'orange' : 'brand'"
                        :disabled="
                            actionLoading ||
                            props.actionDisabled ||
                            !selectedVersion ||
                            (!incompatibilityWarningMode && selectedVersion.id === currentVersionId)
                        "
                        :loading="actionLoading"
                        @click="handleUpdate"
                    >
                        <SpinnerIcon v-if="actionLoading" class="size-5 animate-spin" />
                        <DownloadIcon v-else />
                        {{
                            actionLoading
                                ? formatMessage(commonMessages.installingLabel)
                                : incompatibilityWarningMode
                                  ? formatMessage(messages.installAnywayButton)
                                  : formatMessage(
                                        isDowngrade
                                            ? messages.downgradeToVersion
                                            : switchMode
                                              ? messages.switchToVersion
                                              : messages.updateToVersion,
                                        {
                                            version: selectedVersion?.version_number ?? '...',
                                        },
                                    )
                        }}
                    </Button>
                </div>
            </div>
        </template>

        <!-- Simplified warning mode actions -->
        <template v-if="showSimplifiedWarning" #actions>
            <div class="flex gap-3 w-full">
                <Button :disabled="actionLoading" @click="handleCancel"
                    >{{ formatMessage(commonMessages.cancelButton) }}
                </Button>
                <Button
                    type="colored"
                    color="brand"
                    :disabled="actionLoading"
                    @click="handleSearchCompat"
                    ><SearchIcon class="size-4" />
                    {{ formatMessage(messages.searchCompatButton) }}
                </Button>
                <Button
                    type="colored"
                    color="orange"
                    :disabled="actionLoading"
                    @click="handleUpdate"
                    ><SpinnerIcon v-if="actionLoading" class="size-5 animate-spin" />
                    <DownloadIcon v-else />
                    {{ formatMessage(messages.installAnywayButton) }}
                </Button>
            </div>
        </template>
    </NewModal>

    <ConfirmModal
        ref="incompatibleUpdateModal"
        :title="formatMessage(messages.incompatibleUpdateHeader)"
        :description="
            formatMessage(messages.incompatibleUpdateDescription, {
                version: pendingIncompatibleUpdate?.version.version_number ?? '...',
            })
        "
        :proceed-icon="DownloadIcon"
        :proceed-label="formatMessage(messages.updateAnywayButton)"
        :danger="false"
        :markdown="false"
        @proceed="confirmIncompatibleUpdate"
    />
</template>

<script setup lang="ts">
import type { Labrinth } from '@modrinth/api-client'
import {
    CircleAlertIcon,
    DownloadIcon,
    EyeIcon,
    EyeOffIcon,
    FileTextIcon,
    SearchIcon,
    SpinnerIcon,
    TriangleAlertIcon,
    XIcon,
} from '@modrinth/assets'
import {
    capitalizeString,
    formatVersionsForDisplay,
    type GameVersionTag,
    renderHighlightedString,
} from '@modrinth/utils'
import { useTimeoutFn } from '@vueuse/core'
import { computed, ref, toRef } from 'vue'

import Admonition from '#ui/components/base/Admonition.vue'
import Avatar from '#ui/components/base/Avatar.vue'
import Button from '#ui/components/base/buttons/Button.vue'
import StyledInput from '#ui/components/base/StyledInput.vue'
import ConfirmModal from '#ui/components/modal/ConfirmModal.vue'
import NewModal from '#ui/components/modal/NewModal.vue'
import VersionChannelIndicator from '#ui/components/version/VersionChannelIndicator.vue'
import { useDebugLogger } from '#ui/composables/debug-logger'
import { useFormatDateTime } from '#ui/composables/format-date-time'
import { defineMessages, useVIntl } from '#ui/composables/i18n'
import { injectTags } from '#ui/providers'
import { commonMessages } from '#ui/utils/common-messages'
import {
    versionChangesGameVersion,
    versionMatchesCompatibilityTarget,
} from '#ui/utils/version-compatibility'

import { useContentUpdaterFiltering } from './use-content-updater-filtering'
import { useContentUpdaterSelection } from './use-content-updater-selection'

const { formatMessage } = useVIntl()
const formatLongDate = useFormatDateTime({ year: 'numeric', month: 'long', day: 'numeric' })

function formatPublishedDate(value?: string) {
    const date = value ? new Date(value) : null
    return date && !Number.isNaN(date.getTime()) ? formatLongDate(date) : '—'
}
const debug = useDebugLogger('ContentUpdaterModal')
const tags = injectTags(null)

const messages = defineMessages({
    updateVersionHeader: {
        id: 'instances.updater-modal.header',
        defaultMessage: 'Update version',
    },
    incompatibilityWarningHeader: {
        id: 'instances.updater-modal.incompatibility-warning-header',
        defaultMessage: 'Choose version',
    },
    switchModpackVersionHeader: {
        id: 'instances.updater-modal.header-modpack',
        defaultMessage: 'Switch modpack version',
    },
    searchVersionPlaceholder: {
        id: 'instances.updater-modal.search-placeholder',
        defaultMessage: 'Search version...',
    },
    noVersionsFound: {
        id: 'instances.updater-modal.no-versions',
        defaultMessage: 'No versions found',
    },
    showIncompatible: {
        id: 'instances.updater-modal.show-incompatible',
        defaultMessage: 'Show incompatible',
    },
    hideIncompatible: {
        id: 'instances.updater-modal.hide-incompatible',
        defaultMessage: 'Hide incompatible',
    },
    noChangelog: {
        id: 'instances.updater-modal.no-changelog',
        defaultMessage: 'No changelog provided for this version.',
    },
    selectVersionPrompt: {
        id: 'instances.updater-modal.select-version',
        defaultMessage: 'Select a version to view its changelog',
    },
    updateWarningApp: {
        id: 'instances.updater-modal.warning-app',
        defaultMessage:
            'Updating can break your instance. Review version changelogs and back up first.',
    },
    updateWarningWeb: {
        id: 'instances.updater-modal.warning-web',
        defaultMessage:
            'Updating can break your world. Review version changelogs and back up first.',
    },
    incompatibilityWarning: {
        id: 'instances.updater-modal.incompatibility-warning',
        defaultMessage:
            'This version is not marked as compatible with this instance. Dependencies will not be installed automatically.',
    },
    downgradeToVersion: {
        id: 'instances.updater-modal.downgrade-to',
        defaultMessage: 'Downgrade to {version}',
    },
    updateToVersion: {
        id: 'instances.updater-modal.update-to',
        defaultMessage: 'Update to {version}',
    },
    switchVersionHeader: {
        id: 'instances.updater-modal.header-switch',
        defaultMessage: 'Switch version',
    },
    switchToVersion: {
        id: 'instances.updater-modal.switch-to',
        defaultMessage: 'Switch to {version}',
    },
    currentBadge: {
        id: 'instances.updater-modal.badge.current',
        defaultMessage: 'Current',
    },
    incompatibleBadge: {
        id: 'instances.updater-modal.badge.incompatible',
        defaultMessage: 'Incompatible',
    },
    loadingVersions: {
        id: 'instances.updater-modal.loading-versions',
        defaultMessage: 'Loading versions...',
    },
    loadingMoreVersions: {
        id: 'instances.updater-modal.loading-more-versions',
        defaultMessage: 'Loading more versions…',
    },
    loadingChangelog: {
        id: 'instances.updater-modal.loading-changelog',
        defaultMessage: 'Loading changelog...',
    },
    incompatibleUpdateHeader: {
        id: 'instances.updater-modal.incompatible-update.header',
        defaultMessage: 'Update to incompatible version?',
    },
    incompatibleUpdateDescription: {
        id: 'instances.updater-modal.incompatible-update.description',
        defaultMessage:
            '{version} is not marked as compatible with this installation. It may fail to launch or behave unexpectedly.',
    },
    updateAnywayButton: {
        id: 'instances.updater-modal.incompatible-update.proceed',
        defaultMessage: 'Update anyway',
    },
    installAnywayButton: {
        id: 'instances.updater-modal.install-anyway',
        defaultMessage: 'Install anyway',
    },
    searchCompatButton: {
        id: 'instances.updater-modal.search-compat',
        defaultMessage: 'Find compatible version',
    },
})

const props = withDefaults(
    defineProps<{
        versions: Labrinth.Versions.v2.Version[]
        currentGameVersion: string
        currentLoader: string
        currentVersionId: string
        isApp: boolean
        /** The project type (e.g. mod, shader, resourcepack, datapack, modpack). */
        projectType?: string
        projectIconUrl?: string
        projectName?: string
        header?: string
        mode?: 'version' | 'incompatibility-warning'
        warning?: string
        actionLoading?: boolean
        actionError?: string
        /** Keep the modal open until the parent confirms the operation was accepted. */
        hideOnUpdate?: boolean
        /** Whether versions are currently being loaded */
        loading?: boolean
        loadingError?: string
        /** Whether changelog is being loaded for the selected version */
        loadingChangelog?: boolean
        actionDisabled?: boolean
        actionDisabledTooltip?: string
        /** When set in incompatibility-warning mode, adds a "Find compatible version" button */
        searchHref?: string
    }>(),
    {
        projectType: undefined,
        projectIconUrl: undefined,
        projectName: undefined,
        header: undefined,
        mode: 'version',
        warning: undefined,
        actionLoading: false,
        actionError: undefined,
        hideOnUpdate: true,
        loading: false,
        loadingError: undefined,
        loadingChangelog: false,
        actionDisabled: false,
        actionDisabledTooltip: undefined,
        searchHref: undefined,
    },
)

const isModpack = computed(() => props.projectType === 'modpack')
const incompatibilityWarningMode = computed(() => props.mode === 'incompatibility-warning')
/** Simplified warning when in incompatibility-warning mode without version data */
const showSimplifiedWarning = computed(
    () => incompatibilityWarningMode.value && props.versions.length === 0 && props.warning,
)
const defaultHeader = computed(() => {
    if (incompatibilityWarningMode.value) {
        return formatMessage(messages.incompatibilityWarningHeader)
    }

    return formatMessage(
        isModpack.value
            ? messages.switchModpackVersionHeader
            : switchMode.value
              ? messages.switchVersionHeader
              : messages.updateVersionHeader,
    )
})

const emit = defineEmits<{
    update: [version: Labrinth.Versions.v2.Version, event: MouseEvent]
    cancel: []
    retry: []
    /** Emitted when user selects a version, so parent can fetch full version data with changelog */
    versionSelect: [version: Labrinth.Versions.v2.Version]
    versionHover: [version: Labrinth.Versions.v2.Version]
    /** Emitted when user clicks "Find compatible version" in simplified warning mode */
    searchCompat: []
}>()

const modal = ref<InstanceType<typeof NewModal>>()
const incompatibleUpdateModal = ref<InstanceType<typeof ConfirmModal>>()
const searchQuery = ref('')
const hideIncompatibleState = ref(true)
const switchMode = ref(false)
const pendingIncompatibleUpdate = ref<{
    version: Labrinth.Versions.v2.Version
    event: MouseEvent
} | null>(null)
const suppressCancelOnHide = ref(false)

const { selectedVersion, pinnedInitialVersionId, selectVersion, resetInitialSelection } =
    useContentUpdaterSelection({
        versions: toRef(props, 'versions'),
        loading: toRef(props, 'loading'),
        loadingError: toRef(props, 'loadingError'),
        currentVersionId: toRef(props, 'currentVersionId'),
        onVersionSelect: (version) => emit('versionSelect', version),
        debug,
    })

function isVersionCompatible(version: Labrinth.Versions.v2.Version): boolean {
    const compatible = versionMatchesCompatibilityTarget(version, {
        gameVersion: props.currentGameVersion,
        loader: props.currentLoader,
        projectType: props.projectType,
    })

    if (!compatible) {
        debug('isVersionCompatible: INCOMPATIBLE', {
            versionId: version.id,
            versionNumber: version.version_number,
            versionLoaders: version.loaders,
            versionGameVersions: version.game_versions,
            currentLoader: props.currentLoader,
            currentGameVersion: props.currentGameVersion,
            projectType: props.projectType,
        })
    }
    return compatible
}

const currentVersion = computed(() => props.versions.find((v) => v.id === props.currentVersionId))
const showUpdateWarning = computed(() => !isModpack.value)

const isDowngrade = computed(() => {
    if (!selectedVersion.value || !currentVersion.value) return false
    return (
        new Date(selectedVersion.value.date_published) <
        new Date(currentVersion.value.date_published)
    )
})

const filteredVersions = useContentUpdaterFiltering({
    versions: toRef(props, 'versions'),
    searchQuery,
    isModpack,
    incompatibilityWarningMode,
    hideIncompatibleState,
    selectedVersion,
    pinnedInitialVersionId,
    currentVersionId: toRef(props, 'currentVersionId'),
    isVersionCompatible,
    debug,
})

function shouldShowBadge(version: Labrinth.Versions.v2.Version): boolean {
    if (incompatibilityWarningMode.value) return false
    return version.id === props.currentVersionId || shouldShowIncompatibleBadge(version)
}

function shouldShowIncompatibleBadge(version: Labrinth.Versions.v2.Version): boolean {
    return (
        version.id !== props.currentVersionId && !isModpack.value && !isVersionCompatible(version)
    )
}

function getBadgeLabel(version: Labrinth.Versions.v2.Version): string {
    if (version.id === props.currentVersionId) return formatMessage(messages.currentBadge)
    if (shouldShowIncompatibleBadge(version)) return formatMessage(messages.incompatibleBadge)
    return ''
}

function getBadgeClasses(version: Labrinth.Versions.v2.Version): string {
    // Current badge
    if (version.id === props.currentVersionId) {
        return 'bg-surface-4 border-surface-5 text-[var(--color-text-default)]'
    }

    if (shouldShowIncompatibleBadge(version)) {
        return 'bg-highlight-orange border-brand-orange text-brand-orange'
    }

    // Version type badges
    switch (version.version_type) {
        case 'release':
            return 'bg-highlight-green border-brand text-brand'
        case 'beta':
            return 'bg-highlight-blue border-brand-blue text-brand-blue'
        case 'alpha':
            return 'bg-highlight-purple border-brand-purple text-brand-purple'
        default:
            return 'bg-surface-4 border-surface-5 text-[var(--color-text-default)]'
    }
}

function getVersionTypeBadgeClasses(version: Labrinth.Versions.v2.Version): string {
    switch (version.version_type) {
        case 'release':
            return 'bg-highlight-green border-brand text-brand'
        case 'beta':
            return 'bg-highlight-blue border-brand-blue text-brand-blue'
        case 'alpha':
            return 'bg-highlight-purple border-brand-purple text-brand-purple'
        default:
            return 'bg-surface-4 border-surface-5 text-[var(--color-text-default)]'
    }
}

function formatLoaderGameVersion(version: Labrinth.Versions.v2.Version): string {
    const loader = capitalizeString(version.loaders[0] || '')
    const gameVersions = formatGameVersions(version)
    return [loader, gameVersions].filter(Boolean).join(' ')
}

function formatGameVersions(version: Labrinth.Versions.v2.Version): string {
    if (!incompatibilityWarningMode.value) {
        return version.game_versions[0] || ''
    }

    const gameVersions = tags?.gameVersions.value?.length
        ? formatVersionsForDisplay(
              version.game_versions,
              tags.gameVersions.value as GameVersionTag[],
          )
        : version.game_versions

    return gameVersions.join(', ')
}

let prefetchTimeout: ReturnType<typeof useTimeoutFn> | null = null
const HOVER_DURATION_TO_PREFETCH_MS = 500
function handleVersionMouseEnter(version: Labrinth.Versions.v2.Version) {
    prefetchTimeout = useTimeoutFn(
        () => emit('versionHover', version),
        HOVER_DURATION_TO_PREFETCH_MS,
        { immediate: false },
    )
    prefetchTimeout.start()
}

function handleVersionMouseLeave() {
    if (prefetchTimeout) prefetchTimeout.stop()
}

function handleVersionSelect(version: Labrinth.Versions.v2.Version) {
    if (props.actionLoading) return
    if (prefetchTimeout) prefetchTimeout.stop()
    selectVersion(version)
}

function handleUpdate(event: MouseEvent) {
    if (props.actionLoading || props.actionDisabled) return
    if (showSimplifiedWarning.value) {
        emit('update', undefined as unknown as Labrinth.Versions.v2.Version, event)
        if (props.hideOnUpdate) hide()
        return
    }
    if (selectedVersion.value) {
        if (incompatibilityWarningMode.value) {
            emitUpdate(selectedVersion.value, event, { hide: false })
            return
        }

        const changesGameVersion = versionChangesGameVersion(
            selectedVersion.value,
            props.currentGameVersion,
        )
        const shouldShowParentWarning =
            isModpack.value && !event.shiftKey && (changesGameVersion || isDowngrade.value)
        if (
            isModpack.value &&
            !event.shiftKey &&
            !isVersionCompatible(selectedVersion.value) &&
            !changesGameVersion
        ) {
            pendingIncompatibleUpdate.value = {
                version: selectedVersion.value,
                event,
            }
            incompatibleUpdateModal.value?.show()
            return
        }

        emitUpdate(selectedVersion.value, event, {
            hide: !shouldShowParentWarning,
        })
    }
}

function confirmIncompatibleUpdate() {
    const pendingUpdate = pendingIncompatibleUpdate.value
    pendingIncompatibleUpdate.value = null

    if (pendingUpdate) {
        const current = currentVersion.value
        const isPendingDowngrade = current
            ? new Date(pendingUpdate.version.date_published) < new Date(current.date_published)
            : false
        const changesGameVersion = versionChangesGameVersion(
            pendingUpdate.version,
            props.currentGameVersion,
        )
        const shouldShowParentWarning =
            isModpack.value &&
            !pendingUpdate.event.shiftKey &&
            (changesGameVersion || isPendingDowngrade)

        emitUpdate(pendingUpdate.version, pendingUpdate.event, {
            hide: !shouldShowParentWarning,
        })
    }
}

function emitUpdate(
    version: Labrinth.Versions.v2.Version,
    event: MouseEvent,
    options: { hide?: boolean } = {},
) {
    emit('update', version, event)
    if (options.hide ?? true) {
        if (props.hideOnUpdate) hide()
    }
}

function handleCancel() {
    if (props.actionLoading) return
    emit('cancel')
    hide()
}

function handleSearchCompat() {
    if (props.actionLoading) return
    emit('searchCompat')
    hide()
}

function handleModalHide() {
    if (suppressCancelOnHide.value) {
        suppressCancelOnHide.value = false
        return
    }

    emit('cancel')
}

function show(initialVersionId?: string, options?: { switchMode?: boolean }) {
    searchQuery.value = ''
    hideIncompatibleState.value = incompatibilityWarningMode.value ? false : !isModpack.value
    pendingIncompatibleUpdate.value = null
    switchMode.value = options?.switchMode ?? false

    debug('show() called', {
        initialVersionId,
        currentVersionId: props.currentVersionId,
        currentGameVersion: props.currentGameVersion,
        currentLoader: props.currentLoader,
        projectType: props.projectType,
        versionsAvailable: props.versions.length,
    })

    if (props.versions.length > 0) {
        const currentInList = props.versions.find((v) => v.id === props.currentVersionId)
        debug('show(): currentVersionId lookup', {
            currentVersionId: props.currentVersionId,
            foundInList: !!currentInList,
            allVersionIds: props.versions.map((v) => v.id),
        })
    }

    resetInitialSelection(initialVersionId)
    modal.value?.show()
}

function hide() {
    suppressCancelOnHide.value = true
    modal.value?.hide()
}

defineExpose({ show, hide })
</script>
