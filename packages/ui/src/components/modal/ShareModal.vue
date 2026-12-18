<!-- SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors -->
<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<script setup>
import {
    ClipboardCopyIcon,
    ExternalIcon,
    GlobeIcon,
    MailIcon,
    MastodonIcon,
    RedditIcon,
    ShareIcon,
    TwitterIcon,
} from '@modrinth/assets'
import QrcodeVue from 'qrcode.vue'
import { computed, nextTick, ref } from 'vue'

import Button from '#ui/components/base/buttons/Button.vue'
import ButtonLink from '#ui/components/base/buttons/ButtonLink.vue'
import { injectNotificationManager } from '#ui/providers'

import { defineMessages, useVIntl } from '../../composables/i18n'
import { commonMessages } from '../../utils/common-messages'
import { NewModal, StyledInput } from '../index'

const { formatMessage } = useVIntl()
const messages = defineMessages({
    share: { id: 'modal.share.share', defaultMessage: 'Share' },
    copyText: { id: 'modal.share.copy-text', defaultMessage: 'Copy text' },
    copyQr: { id: 'modal.share.copy-qr', defaultMessage: 'Copy QR code' },
    copiedText: { id: 'modal.share.copied-text', defaultMessage: 'Text copied to clipboard' },
    copiedLink: { id: 'modal.share.copied-link', defaultMessage: 'Link copied to clipboard' },
    copiedQr: { id: 'modal.share.copied-qr', defaultMessage: 'QR code copied to clipboard' },
    copyFailed: { id: 'modal.share.copy-failed', defaultMessage: 'Copy failed' },
    openTab: { id: 'modal.share.open-tab', defaultMessage: 'Open in new tab' },
    openBrowser: { id: 'modal.share.open-browser', defaultMessage: 'Open link in browser' },
    email: { id: 'modal.share.email', defaultMessage: 'Send as an email' },
    mastodon: { id: 'modal.share.mastodon', defaultMessage: 'Share on Mastodon' },
    twitter: { id: 'modal.share.twitter', defaultMessage: 'Share on X' },
    reddit: { id: 'modal.share.reddit', defaultMessage: 'Share on Reddit' },
})

const props = defineProps({
    header: {
        type: String,
        default: null,
    },
    shareTitle: {
        type: String,
        default: 'Modrinth',
    },
    shareText: {
        type: String,
        default: null,
    },
    link: {
        type: Boolean,
        default: false,
    },
    openInNewTab: {
        type: Boolean,
        default: true,
    },
    noblur: {
        type: Boolean,
        default: false,
    },
    socialButtons: {
        type: Boolean,
        default: true,
    },
    onHide: {
        type: Function,
        default() {
            return () => {}
        },
    },
})

const shareModal = ref(null)
const { addNotification } = injectNotificationManager()

const qrCode = ref(null)
const qrImage = ref(null)
const content = ref(null)
const url = ref(null)
const canShare = ref(false)
const share = () => {
    navigator.share(
        props.link
            ? {
                  title: props.shareTitle.toString(),
                  text: props.shareText,
                  url: url.value,
              }
            : {
                  title: props.shareTitle.toString(),
                  text: content.value,
              },
    )
}

const show = async (passedContent) => {
    content.value = props.shareText ? `${props.shareText}\n\n${passedContent}` : passedContent
    shareModal.value.show()
    if (props.link) {
        qrImage.value = null
        url.value = passedContent
        nextTick(() => {
            fetch(qrCode.value.getElementsByTagName('canvas')[0].toDataURL('image/png'))
                .then((res) => res.blob())
                .then((blob) => {
                    qrImage.value = blob
                })
        })
    }
    if (navigator.canShare?.({ title: props.shareTitle.toString(), text: content.value })) {
        canShare.value = true
    }
}

async function copy(write, success) {
    try {
        await write()
        addNotification({ type: 'success', title: formatMessage(success) })
    } catch (error) {
        addNotification({
            type: 'error',
            title: formatMessage(messages.copyFailed),
            text: error instanceof Error ? error.message : String(error),
        })
    }
}

const copyImage = () =>
    copy(
        () => navigator.clipboard.write([new ClipboardItem({ 'image/png': qrImage.value })]),
        messages.copiedQr,
    )

const copyText = () =>
    copy(
        () => navigator.clipboard.writeText(props.link ? url.value : content.value),
        props.link ? messages.copiedLink : messages.copiedText,
    )

const sendEmail = computed(
    () =>
        `mailto:user@test.com
    ?subject=${encodeURIComponent(props.shareTitle)}
    &body=${encodeURIComponent(content.value)}`,
)

const targetParameter = computed(() => (props.openInNewTab ? '_blank' : '_self'))

const sendTweet = computed(
    () => `https://twitter.com/intent/tweet?text=${encodeURIComponent(content.value)}`,
)

const sendToot = computed(() => `https://tootpick.org/#text=${encodeURIComponent(content.value)}`)

const postOnReddit = computed(
    () =>
        `https://www.reddit.com/submit?title=${encodeURIComponent(props.shareTitle)}&text=${encodeURIComponent(
            content.value,
        )}`,
)

defineExpose({
    show,
})
</script>

<template>
    <NewModal
        ref="shareModal"
        :header="header ?? formatMessage(messages.share)"
        :noblur="noblur"
        :on-hide="onHide"
    >
        <div class="flex flex-col items-center gap-2">
            <div
                :class="[
                    'flex items-center justify-center',
                    link ? 'flex-wrap gap-4' : 'flex-col gap-2',
                ]"
            >
                <div v-if="link" class="group relative shrink-0">
                    <div ref="qrCode">
                        <QrcodeVue
                            :value="url"
                            class="!bg-white rounded-[var(--radius-md)]"
                            margin="3"
                        />
                    </div>
                    <Button
                        v-tooltip="formatMessage(messages.copyQr)"
                        type="quiet"
                        circular
                        icon-only
                        class="absolute top-0 right-0 m-2"
                        :label="formatMessage(messages.copyQr)"
                        :disabled="!qrImage"
                        @click="copyImage"
                        ><ClipboardCopyIcon class="h-5 w-5" aria-hidden="true" />
                    </Button>
                </div>
                <StyledInput
                    v-else
                    v-model="content"
                    multiline
                    resize="vertical"
                    wrapper-class="h-full w-[30rem]"
                >
                    <template #right>
                        <Button
                            v-tooltip="formatMessage(messages.copyText)"
                            type="quiet"
                            circular
                            icon-only
                            :label="formatMessage(messages.copyText)"
                            class="absolute top-0 right-0 m-2"
                            @click="copyText"
                            ><ClipboardCopyIcon class="h-5 w-5" aria-hidden="true" />
                        </Button>
                    </template>
                </StyledInput>
                <div
                    v-if="link || socialButtons"
                    :class="[
                        'flex flex-col justify-center gap-2',
                        link ? 'w-64 max-w-full' : 'flex-grow',
                    ]"
                >
                    <button
                        v-if="link"
                        v-tooltip="formatMessage(commonMessages.copyLinkButton)"
                        type="button"
                        :aria-label="formatMessage(commonMessages.copyLinkButton)"
                        class="flex h-10 w-full cursor-pointer items-center justify-between gap-2 rounded-xl border-none bg-surface-4 px-3 pr-1.5 text-[var(--color-text-default)] transition-all hover:bg-button-bg-hover hover:brightness-125 active:scale-95"
                        @click="copyText"
                    >
                        <span
                            class="min-w-0 cursor-pointer truncate text-left font-semibold text-[var(--color-text-default)]"
                        >
                            {{ url }}
                        </span>
                        <div class="grid h-10 w-10 place-content-center">
                            <ClipboardCopyIcon class="h-5 w-5" aria-hidden="true" />
                        </div>
                    </button>
                    <ButtonLink
                        v-if="link"
                        :href="url"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="w-full"
                    >
                        {{ formatMessage(messages.openTab) }}
                        <ExternalIcon aria-hidden="true" />
                    </ButtonLink>
                    <div v-if="socialButtons" class="flex flex-row gap-1">
                        <Button
                            v-if="canShare"
                            v-tooltip="formatMessage(messages.share)"
                            circular
                            icon-only
                            :label="formatMessage(messages.share)"
                            @click="share"
                            ><ShareIcon aria-hidden="true" />
                        </Button>
                        <ButtonLink
                            v-tooltip="formatMessage(messages.email)"
                            circular
                            icon-only
                            :label="formatMessage(messages.email)"
                            :href="sendEmail"
                            :target="targetParameter"
                        >
                            <MailIcon aria-hidden="true" />
                        </ButtonLink>
                        <ButtonLink
                            v-if="link"
                            v-tooltip="formatMessage(messages.openBrowser)"
                            circular
                            icon-only
                            :label="formatMessage(messages.openBrowser)"
                            :target="targetParameter"
                            :href="url"
                        >
                            <GlobeIcon aria-hidden="true" />
                        </ButtonLink>
                        <ButtonLink
                            v-tooltip="formatMessage(messages.mastodon)"
                            circular
                            icon-only
                            :label="formatMessage(messages.mastodon)"
                            :target="targetParameter"
                            :href="sendToot"
                        >
                            <MastodonIcon aria-hidden="true" />
                        </ButtonLink>
                        <ButtonLink
                            v-tooltip="formatMessage(messages.twitter)"
                            circular
                            icon-only
                            :label="formatMessage(messages.twitter)"
                            :target="targetParameter"
                            :href="sendTweet"
                        >
                            <TwitterIcon aria-hidden="true" />
                        </ButtonLink>
                        <ButtonLink
                            v-tooltip="formatMessage(messages.reddit)"
                            circular
                            icon-only
                            :label="formatMessage(messages.reddit)"
                            :target="targetParameter"
                            :href="postOnReddit"
                        >
                            <RedditIcon aria-hidden="true" />
                        </ButtonLink>
                    </div>
                </div>
            </div>
        </div>
    </NewModal>
</template>
