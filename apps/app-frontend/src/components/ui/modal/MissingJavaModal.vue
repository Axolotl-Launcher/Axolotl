<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup lang="ts">
import { Button, commonMessages, defineMessages, NewModal, useVIntl } from '@modrinth/ui'
import { ref, useTemplateRef } from 'vue'
import { useRouter } from 'vue-router'

const modal = useTemplateRef('modal')
const router = useRouter()
const version = ref<number>()
const { formatMessage } = useVIntl()
const messages = defineMessages({
    title: {
        id: 'app.install.missing-java.title',
        defaultMessage: 'Java {version} is needed to install this instance',
    },
    body: {
        id: 'app.install.missing-java.body',
        defaultMessage:
            'This installation cannot continue because no usable Java {version} installation was found. You can install or configure Java {version} in Java settings, then try installing again.',
    },
    unusable: {
        id: 'app.install.missing-java.unusable',
        defaultMessage:
            'The configured Java executable is missing or cannot be started. Choose a working Java {version} in Java settings.',
    },
    wrongMajor: {
        id: 'app.install.missing-java.wrong-major',
        defaultMessage:
            'The configured Java reports a different version. Choose a Java {version} installation in Java settings.',
    },
    storageUnapproved: {
        id: 'app.install.missing-java.storage-unapproved',
        defaultMessage:
            'Java {version} was found on a storage device that needs your confirmation. Select it in Java settings to confirm the device.',
    },
    storageUnavailable: {
        id: 'app.install.missing-java.storage-unavailable',
        defaultMessage:
            'The storage device for Java {version} could not be verified. Check the drive or choose another installation in Java settings.',
    },
    openSettings: {
        id: 'app.install.missing-java.open-settings',
        defaultMessage: 'Open Java settings',
    },
})

const issueMessages = {
    unusable: messages.unusable,
    wrong_major: messages.wrongMajor,
    storage_unapproved: messages.storageUnapproved,
    storage_unavailable: messages.storageUnavailable,
}
const issue = ref<keyof typeof issueMessages>()

async function openJavaSettings() {
    await router.push({ path: '/settings', hash: '#java-performance' })
    modal.value?.hide()
}

function show(requiredVersion: number, reason?: keyof typeof issueMessages) {
    version.value = requiredVersion
    issue.value = reason
    modal.value?.show()
}

defineExpose({ show })
</script>

<template>
    <NewModal
        ref="modal"
        :header="formatMessage(messages.title, { version })"
        max-width="min(32rem, 95vw)"
    >
        <p class="m-0 leading-relaxed text-[var(--color-text-primary)]">
            {{ formatMessage((issue && issueMessages[issue]) || messages.body, { version }) }}
        </p>
        <template #actions>
            <div class="flex flex-wrap justify-end gap-2">
                <Button type="outlined" @click="modal?.hide()">
                    {{ formatMessage(commonMessages.closeButton) }}
                </Button>
                <Button type="colored" color="brand" @click="openJavaSettings">
                    {{ formatMessage(messages.openSettings) }}
                </Button>
            </div>
        </template>
    </NewModal>
</template>
