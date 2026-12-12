<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { FolderIcon } from '@modrinth/assets'
import {
    Admonition,
    Button,
    defineMessages,
    injectFilePicker,
    injectNotificationManager,
    useFormatBytes,
    useVIntl,
} from '@modrinth/ui'
import { onMounted, onUnmounted, ref } from 'vue'

import {
    type BackupRepositoryStatus,
    type BackupSnapshot,
    exportRetainedBackup,
    getBackupRepositoryStatus,
    listBackupOperations,
    listenBackupProgress,
    listRetainedBackups,
    moveBackupRepository,
    type RetainedBackupExport,
} from '@/helpers/instance-backup'
import { openPath } from '@/helpers/utils.js'

import SettingsRow from './SettingsRow.vue'
import SettingsSection from './SettingsSection.vue'

const { formatDate, formatMessage } = useVIntl()
const formatBytes = useFormatBytes()
const filePicker = injectFilePicker()
const { handleError } = injectNotificationManager()
const status = ref<BackupRepositoryStatus | null>(null)
const loading = ref(true)
const moving = ref(false)
const movedBytes = ref(0)
const moveTotalBytes = ref(0)
const movingOperationId = ref<string | null>(null)
const retained = ref<BackupSnapshot[]>([])
const exporting = ref<string | null>(null)
const lastExport = ref<RetainedBackupExport | null>(null)
let unlisten: (() => void) | null = null

const messages = defineMessages({
    title: { id: 'settings.backups.repository.title', defaultMessage: 'Backup repository' },
    description: {
        id: 'settings.backups.repository.description',
        defaultMessage: 'Deduplicated instance backup data and its independent index database.',
    },
    location: { id: 'settings.backups.repository.location', defaultMessage: 'Location' },
    locationDescription: {
        id: 'settings.backups.repository.location-description',
        defaultMessage:
            'Changing the location moves the complete repository. Choose a new or empty folder.',
    },
    change: { id: 'settings.backups.repository.change', defaultMessage: 'Change folder' },
    moving: { id: 'settings.backups.repository.moving', defaultMessage: 'Moving repository...' },
    movingProgress: {
        id: 'settings.backups.repository.moving-progress',
        defaultMessage: 'Moving repository: {processed} of {total}',
    },
    usage: { id: 'settings.backups.repository.usage', defaultMessage: 'Storage usage' },
    usageDescription: {
        id: 'settings.backups.repository.usage-description',
        defaultMessage:
            '{stored} stored for {logical} of backup data across {count, plural, one {# snapshot} other {# snapshots}}.',
    },
    unavailable: {
        id: 'settings.backups.repository.unavailable',
        defaultMessage: 'Repository unavailable',
    },
    retained: {
        id: 'settings.backups.repository.retained',
        defaultMessage: 'Backups of removed instances',
    },
    export: {
        id: 'settings.backups.repository.export',
        defaultMessage: 'Export files',
    },
    exported: {
        id: 'settings.backups.repository.exported',
        defaultMessage: 'Backup files exported',
    },
    skippedLinks: {
        id: 'settings.backups.repository.skipped-links',
        defaultMessage:
            '{count, plural, one {# symbolic link was skipped.} other {# symbolic links were skipped.}}',
    },
    openExport: {
        id: 'settings.backups.repository.open-export',
        defaultMessage: 'Open exported folder',
    },
})

async function refresh() {
    loading.value = true
    try {
        status.value = await getBackupRepositoryStatus()
        retained.value = status.value.available ? await listRetainedBackups() : []
    } catch (error) {
        handleError(error)
    } finally {
        loading.value = false
    }
}

async function exportSnapshot(snapshotId: string) {
    if (exporting.value !== null) return
    exporting.value = snapshotId
    try {
        const selection = await filePicker.pickFolder?.()
        if (!selection) return
        lastExport.value = null
        lastExport.value = await exportRetainedBackup(snapshotId, selection.path)
    } catch (error) {
        handleError(error)
    } finally {
        exporting.value = null
    }
}

function openLastExport() {
    if (lastExport.value) void openPath(lastExport.value.path).catch(handleError)
}

async function changeLocation() {
    const selection = await filePicker.pickFolder?.()
    if (!selection) return
    moving.value = true
    movedBytes.value = 0
    moveTotalBytes.value = 0
    try {
        movingOperationId.value = await moveBackupRepository(selection.path)
    } catch (error) {
        handleError(error)
        moving.value = false
    }
}

onMounted(async () => {
    unlisten = await listenBackupProgress((event) => {
        if (event.operationType !== 'repository_move') return
        if (movingOperationId.value && event.operationId !== movingOperationId.value) return
        movingOperationId.value = event.operationId
        moving.value = !event.finalState
        movedBytes.value = event.processedBytes
        moveTotalBytes.value = event.totalBytes
        if (event.finalState) void refresh()
    })
    const activeMove = (await listBackupOperations(undefined, true)).find(
        (operation) => operation.operation_type === 'repository_move',
    )
    if (activeMove) {
        movingOperationId.value = activeMove.id
        moving.value = true
        movedBytes.value = activeMove.processed_bytes
        moveTotalBytes.value = activeMove.total_bytes
    }
    await refresh()
})

onUnmounted(() => unlisten?.())
</script>

<template>
    <SettingsSection
        :title="formatMessage(messages.title)"
        :description="formatMessage(messages.description)"
    >
        <SettingsRow>
            <template #label>{{ formatMessage(messages.location) }}</template>
            <template #description>
                <span class="break-all">{{ status?.path ?? '...' }}</span>
                <span class="mt-1 block">{{ formatMessage(messages.locationDescription) }}</span>
            </template>
            <template #control>
                <Button type="outlined" :disabled="loading || moving" @click="changeLocation"
                    ><FolderIcon />
                    {{
                        formatMessage(
                            moving && moveTotalBytes > 0
                                ? messages.movingProgress
                                : moving
                                  ? messages.moving
                                  : messages.change,
                            {
                                processed: formatBytes(movedBytes),
                                total: formatBytes(moveTotalBytes),
                            },
                        )
                    }}
                </Button>
            </template>
        </SettingsRow>
        <SettingsRow v-if="status">
            <template #label>{{ formatMessage(messages.usage) }}</template>
            <template #description>
                {{
                    formatMessage(messages.usageDescription, {
                        stored: formatBytes(status.stored_size),
                        logical: formatBytes(status.logical_size),
                        count: status.snapshot_count,
                    })
                }}
            </template>
        </SettingsRow>
        <SettingsRow v-if="retained.length > 0" stacked>
            <template #label>{{ formatMessage(messages.retained) }}</template>
            <template #control>
                <ul class="m-0 flex w-full list-none flex-col gap-2 p-0">
                    <li
                        v-for="snapshot in retained"
                        :key="snapshot.id"
                        class="flex items-center justify-between gap-2"
                    >
                        <span class="min-w-0 break-words">
                            {{ snapshot.instance_name }}
                            <span class="block text-sm text-[var(--color-text-tertiary)]">
                                {{ formatDate(new Date(snapshot.created_at)) }} ·
                                {{ formatBytes(snapshot.logical_size) }}
                            </span>
                        </span>
                        <Button
                            type="outlined"
                            :disabled="moving || exporting !== null"
                            :loading="exporting === snapshot.id"
                            @click="exportSnapshot(snapshot.id)"
                        >
                            {{ formatMessage(messages.export) }}
                        </Button>
                    </li>
                </ul>
            </template>
        </SettingsRow>
        <SettingsRow v-if="lastExport">
            <template #label>{{ formatMessage(messages.exported) }}</template>
            <template v-if="lastExport.skipped_links > 0" #description>
                {{ formatMessage(messages.skippedLinks, { count: lastExport.skipped_links }) }}
            </template>
            <template #control>
                <Button type="outlined" @click="openLastExport">
                    <FolderIcon />{{ formatMessage(messages.openExport) }}
                </Button>
            </template>
        </SettingsRow>
        <Admonition
            v-if="status && !status.available"
            type="critical"
            :header="formatMessage(messages.unavailable)"
        >
            {{ status.error }}
        </Admonition>
    </SettingsSection>
</template>
