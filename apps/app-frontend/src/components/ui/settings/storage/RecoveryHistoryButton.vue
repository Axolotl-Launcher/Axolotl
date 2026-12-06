<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { Button, NewModal, useVIntl } from '@modrinth/ui'
import { ref } from 'vue'

import { type RecoveryHistoryReport, reviewRecoveryHistory } from '@/helpers/storage'

import { storageMessages } from './storageMessages'

const { formatMessage } = useVIntl()
const modal = ref<InstanceType<typeof NewModal> | null>(null)
const report = ref<RecoveryHistoryReport | null>(null)
const busy = ref(false)
const failure = ref<'recoveryReviewFailed' | 'recoveryDismissFailed' | null>(null)

async function review(approved: string[] = []) {
    if (busy.value) return
    busy.value = true
    failure.value = null
    try {
        report.value = await reviewRecoveryHistory(approved)
    } catch {
        failure.value = approved.length ? 'recoveryDismissFailed' : 'recoveryReviewFailed'
    } finally {
        busy.value = false
    }
}

function open(event: MouseEvent) {
    report.value = null
    modal.value?.show(event)
    void review()
}
</script>

<template>
    <Button @click="open">{{ formatMessage(storageMessages.recoveryHistory) }}</Button>
    <NewModal
        ref="modal"
        :header="formatMessage(storageMessages.recoveryHistory)"
        :disable-close="busy"
        width="min(36rem, 90vw)"
    >
        <p v-if="report" class="m-0" role="status">
            {{ formatMessage(storageMessages.recoveryUnavailable, { count: report.unavailable }) }}
        </p>
        <p v-if="report?.dismissible.length" class="mb-0 text-sm text-[var(--color-text-tertiary)]">
            {{
                formatMessage(storageMessages.recoveryDismissHelp, {
                    count: report.dismissible.length,
                })
            }}
        </p>
        <p v-if="report?.dismissed" class="mb-0 text-sm" role="status">
            {{ formatMessage(storageMessages.recoveryDismissDone, { count: report.dismissed }) }}
        </p>
        <p v-if="failure" class="mb-0 text-sm text-red" role="alert">
            {{ formatMessage(storageMessages[failure]) }}
        </p>
        <template #actions>
            <div class="flex flex-wrap justify-end gap-3">
                <Button :disabled="busy" @click="modal?.hide()">{{
                    formatMessage(storageMessages.close)
                }}</Button>
                <Button
                    v-if="report?.dismissible.length"
                    type="colored"
                    color="red"
                    :loading="busy"
                    @click="review(report.dismissible)"
                >
                    {{ formatMessage(storageMessages.recoveryDismiss) }}
                </Button>
                <Button v-else-if="!report" :loading="busy" @click="review()">{{
                    formatMessage(storageMessages.retry)
                }}</Button>
            </div>
        </template>
    </NewModal>
</template>
