<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<template>
    <ConfirmActionModal
        ref="modal"
        :header="
            formatMessage(
                allMissing
                    ? messages.missingHeader
                    : count > 1
                      ? messages.batchHeader
                      : messages.header,
                { count },
            )
        "
        fade="danger"
        max-width="500px"
        :confirm-action="confirmDelete"
        :confirm-icon="TrashIcon"
        confirm-color="red"
        :confirm-disabled="checking || previewError !== null"
        :confirm-label="
            formatMessage(
                allMissing
                    ? messages.removeMissingButton
                    : count > 1
                      ? messages.batchDeleteButton
                      : messages.deleteButton,
                { count },
            )
        "
    >
        <p v-if="checking" class="m-0" role="status">{{ formatMessage(messages.checking) }}</p>
        <div v-else-if="previewError !== null" class="flex flex-col items-start gap-2" role="alert">
            <Admonition type="critical" :header="formatMessage(messages.previewFailed)">
                {{ previewError }}
            </Admonition>
            <Button type="outlined" @click="refreshPreview">{{
                formatMessage(commonMessages.retryButton)
            }}</Button>
        </div>
        <Admonition v-else-if="allMissing" type="warning">
            {{ formatMessage(messages.removeMissingBody, { count }) }}
        </Admonition>
        <Admonition
            v-else-if="!symlinkTarget && count <= 1"
            type="critical"
            :header="formatMessage(messages.admonitionHeader)"
        >
            {{ formatMessage(messages.admonitionBody) }}
        </Admonition>
        <Admonition
            v-else-if="!symlinkTarget"
            type="critical"
            :header="formatMessage(messages.admonitionHeader)"
        >
            {{
                formatMessage(messages.batchAdmonitionBody, {
                    count: count - missingProfiles.size,
                })
            }}
        </Admonition>
        <Admonition v-else type="critical">
            {{ formatMessage(messages.symlinkDeleteWarning, { path: symlinkTarget }) }}
        </Admonition>
        <ul
            v-if="instances.length"
            class="m-0 flex max-h-48 list-none flex-col gap-3 overflow-y-auto p-0"
        >
            <li
                v-for="instance in instances"
                :key="instance.id"
                class="flex min-w-0 items-start gap-3"
            >
                <InstanceIcon
                    :instance-id="instance.id"
                    :icon-path="instance.icon_path"
                    :loader="instance.loader"
                    class="size-10 shrink-0"
                />
                <div class="min-w-0 flex-1">
                    <div
                        class="break-words font-semibold text-[var(--color-text-primary)] [overflow-wrap:anywhere]"
                    >
                        {{ instance.name }}
                    </div>
                    <div
                        v-if="instance.loader || instance.game_version"
                        class="text-sm capitalize text-[var(--color-text-tertiary)]"
                    >
                        {{ instance.loader }} {{ instance.game_version }}
                    </div>
                    <div
                        v-if="!allMissing && missingProfiles.has(instance.id)"
                        class="text-sm text-[var(--color-text-tertiary)]"
                    >
                        {{ formatMessage(messages.missingFromBatch) }}
                    </div>
                    <div
                        v-if="
                            instance.path &&
                            instances.some(
                                (other) => other.id !== instance.id && other.name === instance.name,
                            )
                        "
                        class="break-words text-sm text-[var(--color-text-tertiary)] [overflow-wrap:anywhere]"
                    >
                        {{ instance.path }}
                    </div>
                </div>
            </li>
        </ul>
        <p v-if="backupSummary?.snapshot_count" class="m-0 text-[var(--color-text-tertiary)]">
            {{
                formatMessage(messages.backupCascadeWarning, {
                    count: backupSummary.snapshot_count,
                    size: formatBytes(backupSummary.logical_size),
                })
            }}
        </p>
    </ConfirmActionModal>
</template>

<script setup lang="ts">
import { TrashIcon } from '@modrinth/assets'
import {
    Admonition,
    Button,
    commonMessages,
    ConfirmActionModal,
    defineMessages,
    injectNotificationManager,
    useFormatBytes,
    useVIntl,
} from '@modrinth/ui'
import { computed, nextTick, ref, shallowRef } from 'vue'

import InstanceIcon from '@/components/ui/InstanceIcon.vue'
import { errorText } from '@/helpers/error-text'
import { previewInstanceRemoval } from '@/helpers/instance'
import { type BackupDeleteSummary, getBackupDeleteSummary } from '@/helpers/instance-backup'
import type { GameInstance } from '@/helpers/types'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const formatBytes = useFormatBytes()

const props = withDefaults(
    defineProps<{
        deleteAction: (missingProfiles: ReadonlyMap<string, string>) => Promise<void>
        instanceId?: string | null
        symlinkTarget?: string | null
        count?: number
        instances?: (Pick<GameInstance, 'id' | 'name'> &
            Partial<Pick<GameInstance, 'icon_path' | 'loader' | 'game_version' | 'path'>>)[]
    }>(),
    {
        instanceId: null,
        symlinkTarget: null,
        count: 1,
        instances: () => [],
    },
)

const messages = defineMessages({
    header: {
        id: 'app.instance.confirm-delete.header',
        defaultMessage: 'Delete instance',
    },
    batchHeader: {
        id: 'app.instance.confirm-delete.batch-header',
        defaultMessage: 'Delete instances',
    },
    admonitionHeader: {
        id: 'app.instance.confirm-delete.admonition-header',
        defaultMessage: 'This action cannot be undone',
    },
    admonitionBody: {
        id: 'app.instance.confirm-delete.admonition-body',
        defaultMessage:
            'All data for your instance will be permanently deleted, including your worlds, configs, and all installed content.',
    },
    batchAdmonitionBody: {
        id: 'app.instance.confirm-delete.batch-admonition-body',
        defaultMessage:
            '{count, plural, one {# instance} other {# instances}} will be permanently deleted, including worlds, configs, and all installed content.',
    },
    symlinkDeleteWarning: {
        id: 'app.instance.confirm-delete.symlink-warning',
        defaultMessage:
            'This is a shared instance linked to "{path}". Only the link will be removed; the original files will not be deleted.',
    },
    backupCascadeWarning: {
        id: 'app.instance.confirm-delete.backup-cascade-warning',
        defaultMessage:
            '{count, plural, one {# backup} other {# backups}} ({size} total before deduplication) will also be permanently deleted.',
    },
    deleteButton: {
        id: 'app.instance.confirm-delete.delete-button',
        defaultMessage: 'Delete instance',
    },
    batchDeleteButton: {
        id: 'app.instance.confirm-delete.batch-delete-button',
        defaultMessage: 'Delete {count, plural, one {# instance} other {# instances}}',
    },
    checking: {
        id: 'app.instance.confirm-delete.checking',
        defaultMessage: 'Checking instance folders…',
    },
    previewFailed: {
        id: 'app.instance.confirm-delete.preview-failed',
        defaultMessage: 'Could not check the instance folder',
    },
    missingHeader: {
        id: 'app.instance.confirm-delete.missing-header',
        defaultMessage:
            '{count, plural, one {Instance folder missing} other {Instance folders missing}}',
    },
    removeMissingBody: {
        id: 'app.instance.confirm-delete.remove-missing-body',
        defaultMessage:
            '{count, plural, one {The instance folder is missing. Remove this instance from the launcher? Its backups will be kept.} other {The instance folders are missing. Remove these instances from the launcher? Their backups will be kept.}}',
    },
    removeMissingButton: {
        id: 'app.instance.confirm-delete.remove-missing-button',
        defaultMessage: 'Remove {count, plural, one {instance} other {# instances}}',
    },
    missingFromBatch: {
        id: 'app.instance.confirm-delete.missing-from-batch',
        defaultMessage:
            'Folder missing. The launcher entry will be removed and backups will be kept.',
    },
})

const modal = ref<InstanceType<typeof ConfirmActionModal>>()
const backupSummary = ref<BackupDeleteSummary | null>(null)
const checking = ref(false)
const previewError = ref<string | null>(null)
const missingProfiles = shallowRef<ReadonlyMap<string, string>>(new Map())
const allMissing = computed(() => props.count > 0 && missingProfiles.value.size === props.count)
let previewRequest = 0

async function confirmDelete() {
    if (checking.value || previewError.value !== null) return
    try {
        await props.deleteAction(missingProfiles.value)
    } catch (error) {
        handleError(error)
        await refreshPreview()
        throw error
    }
}

async function refreshPreview() {
    const request = ++previewRequest
    checking.value = true
    previewError.value = null
    missingProfiles.value = new Map()
    backupSummary.value = null
    await nextTick()
    const ids = props.instances.length
        ? props.instances.map((instance) => instance.id)
        : props.instanceId
          ? [props.instanceId]
          : []
    try {
        const confirmations = new Map<string, string>()
        for (const id of ids) {
            if (request !== previewRequest) return
            const confirmation = await previewInstanceRemoval(id)
            if (confirmation) confirmations.set(id, confirmation)
        }
        if (request !== previewRequest) return
        missingProfiles.value = confirmations
    } catch (error) {
        if (request === previewRequest) {
            previewError.value = errorText(error, formatMessage(messages.previewFailed))
        }
    } finally {
        if (request === previewRequest) checking.value = false
    }
    if (
        request === previewRequest &&
        previewError.value === null &&
        ids.length === 1 &&
        !missingProfiles.value.has(ids[0])
    ) {
        void getBackupDeleteSummary(ids[0])
            .then((summary) => {
                if (request === previewRequest) backupSummary.value = summary
            })
            .catch(() => {})
    }
}

function show() {
    modal.value?.show()
    void refreshPreview()
}

defineExpose({
    show,
})
</script>
