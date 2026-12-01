<script setup lang="ts">
import { Button, Checkbox, Chips, defineMessages, NewModal, useVIntl } from '@modrinth/ui'
import { save } from '@tauri-apps/plugin-dialog'
import { writeTextFile } from '@tauri-apps/plugin-fs'
import { computed, ref, watch } from 'vue'

import {
    type ContentBaselineSlot,
    type ContentChangeKind,
    type ContentChangelogSources,
    diffContentBaseline,
} from '@/helpers/content-changelog.ts'
import {
    type ChangelogFormat,
    type ChangelogLabels,
    formatContentChangelog,
} from '@/helpers/content-changelog-format.ts'
import { get_content_changelog_sources, mark_content_baseline } from '@/helpers/instance'

const props = defineProps<{ instanceId: string }>()

const { formatMessage } = useVIntl()
const messages = defineMessages({
    title: { id: 'app.instance.content-changelog.title', defaultMessage: 'Content change list' },
    compareWith: {
        id: 'app.instance.content-changelog.compare-with',
        defaultMessage: 'Compare with',
    },
    preUpdate: {
        id: 'app.instance.content-changelog.slot.pre-update',
        defaultMessage: 'Before last update',
    },
    marked: { id: 'app.instance.content-changelog.slot.marked', defaultMessage: 'My baseline' },
    recordedAt: {
        id: 'app.instance.content-changelog.recorded-at',
        defaultMessage: 'Recorded {time}',
    },
    markdown: { id: 'app.instance.content-changelog.format.markdown', defaultMessage: 'Markdown' },
    text: { id: 'app.instance.content-changelog.format.text', defaultMessage: 'Plain text' },
    includePack: {
        id: 'app.instance.content-changelog.include-pack',
        defaultMessage: 'Include modpack content',
    },
    noBaseline: {
        id: 'app.instance.content-changelog.no-baseline',
        defaultMessage: 'No baseline has been recorded for this instance yet.',
    },
    noChanges: {
        id: 'app.instance.content-changelog.no-changes',
        defaultMessage: 'No changes since this baseline.',
    },
    previewLabel: {
        id: 'app.instance.content-changelog.preview-label',
        defaultMessage: 'Changelog text',
    },
    copy: { id: 'app.instance.content-changelog.copy', defaultMessage: 'Copy' },
    save: { id: 'app.instance.content-changelog.save', defaultMessage: 'Save to file' },
    mark: {
        id: 'app.instance.content-changelog.mark',
        defaultMessage: 'Mark current content as baseline',
    },
    added: { id: 'app.instance.content-changelog.kind.added', defaultMessage: 'Added' },
    removed: { id: 'app.instance.content-changelog.kind.removed', defaultMessage: 'Removed' },
    updated: { id: 'app.instance.content-changelog.kind.updated', defaultMessage: 'Updated' },
    enabled: { id: 'app.instance.content-changelog.kind.enabled', defaultMessage: 'Enabled' },
    disabled: { id: 'app.instance.content-changelog.kind.disabled', defaultMessage: 'Disabled' },
    mod: { id: 'app.instance.content-changelog.type.mod', defaultMessage: 'Mods' },
    resourcepack: {
        id: 'app.instance.content-changelog.type.resourcepack',
        defaultMessage: 'Resource packs',
    },
    shaderpack: {
        id: 'app.instance.content-changelog.type.shaderpack',
        defaultMessage: 'Shader packs',
    },
    datapack: { id: 'app.instance.content-changelog.type.datapack', defaultMessage: 'Data packs' },
    schematic: {
        id: 'app.instance.content-changelog.type.schematic',
        defaultMessage: 'Schematics',
    },
    fileFilter: {
        id: 'app.instance.content-changelog.file-filter',
        defaultMessage: 'Changelog',
    },
})

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const sources = ref<ContentChangelogSources | null>(null)
const slot = ref<ContentBaselineSlot>('pre_update')
const format = ref<ChangelogFormat>('markdown')
const includePackManaged = ref(true)
const text = ref('')
const busy = ref(false)
const error = ref<string | null>(null)

const formats: ChangelogFormat[] = ['markdown', 'text']
const typeMessages: Record<string, (typeof messages)[keyof typeof messages]> = {
    mod: messages.mod,
    resourcepack: messages.resourcepack,
    shaderpack: messages.shaderpack,
    datapack: messages.datapack,
    schematic: messages.schematic,
}
const labels: ChangelogLabels = {
    projectType: (type) => (typeMessages[type] ? formatMessage(typeMessages[type]) : type),
    kind: (kind: ContentChangeKind) => formatMessage(messages[kind]),
}

const slots = computed(() =>
    (['pre_update', 'marked'] as const).filter((candidate) => sources.value?.baselines[candidate]),
)
const baseline = computed(() => sources.value?.baselines[slot.value] ?? null)
const changes = computed(() =>
    baseline.value && sources.value
        ? diffContentBaseline(baseline.value.items, sources.value.current, {
              includePackManaged: includePackManaged.value,
          })
        : [],
)
const generated = computed(() => formatContentChangelog(changes.value, format.value, labels))

watch(generated, (value) => (text.value = value), { immediate: true })

/** Opens on the most recently recorded baseline. */
function newestSlot(next: ContentChangelogSources): ContentBaselineSlot {
    const { pre_update: preUpdate, marked } = next.baselines
    if (preUpdate && marked)
        return preUpdate.captured_at >= marked.captured_at ? 'pre_update' : 'marked'
    return marked ? 'marked' : 'pre_update'
}

async function run(action: () => Promise<void>) {
    busy.value = true
    error.value = null
    try {
        await action()
    } catch (cause) {
        error.value = cause instanceof Error ? cause.message : String(cause)
    } finally {
        busy.value = false
    }
}

async function load() {
    const next = await get_content_changelog_sources(props.instanceId)
    sources.value = next
    slot.value = newestSlot(next)
}

async function show() {
    sources.value = null
    modal.value?.show()
    await run(load)
}

function copy() {
    return run(() => navigator.clipboard.writeText(text.value))
}

function saveToFile() {
    return run(async () => {
        const extension = format.value === 'markdown' ? 'md' : 'txt'
        const path = await save({
            defaultPath: `changelog.${extension}`,
            filters: [{ name: formatMessage(messages.fileFilter), extensions: [extension] }],
        })
        if (path) await writeTextFile(path, text.value)
    })
}

function markBaseline() {
    return run(async () => {
        await mark_content_baseline(props.instanceId)
        await load()
        slot.value = 'marked'
    })
}

defineExpose({ show })
</script>

<template>
    <NewModal
        ref="modal"
        :header="formatMessage(messages.title)"
        width="min(44rem, calc(95vw - 10rem))"
        max-width="44rem"
    >
        <div class="flex flex-col gap-4">
            <p v-if="error" class="m-0 text-sm text-brand-red" role="alert">{{ error }}</p>

            <template v-if="sources && !baseline">
                <p class="m-0 text-[var(--color-text-default)]">
                    {{ formatMessage(messages.noBaseline) }}
                </p>
            </template>

            <template v-else-if="sources && baseline">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div class="flex flex-col gap-1">
                        <span class="text-xs font-medium text-[var(--color-text-tertiary)]">
                            {{ formatMessage(messages.compareWith) }}
                        </span>
                        <Chips
                            v-model="slot"
                            :items="slots"
                            :format-label="
                                (item: ContentBaselineSlot) =>
                                    formatMessage(
                                        item === 'marked' ? messages.marked : messages.preUpdate,
                                    )
                            "
                            :capitalize="false"
                            :aria-label="formatMessage(messages.compareWith)"
                        />
                        <span class="text-xs text-[var(--color-text-tertiary)]">
                            {{
                                formatMessage(messages.recordedAt, {
                                    time: new Date(baseline.captured_at).toLocaleString(),
                                })
                            }}
                        </span>
                    </div>
                    <Chips
                        v-model="format"
                        :items="formats"
                        :format-label="
                            (item: ChangelogFormat) =>
                                formatMessage(
                                    item === 'markdown' ? messages.markdown : messages.text,
                                )
                        "
                        :capitalize="false"
                        :aria-label="formatMessage(messages.previewLabel)"
                    />
                </div>

                <Checkbox
                    v-model="includePackManaged"
                    :label="formatMessage(messages.includePack)"
                />

                <p v-if="changes.length === 0" class="m-0 text-[var(--color-text-default)]">
                    {{ formatMessage(messages.noChanges) }}
                </p>
                <textarea
                    v-else
                    v-model="text"
                    :aria-label="formatMessage(messages.previewLabel)"
                    spellcheck="false"
                    class="min-h-64 w-full resize-y rounded-[var(--radius-md)] border border-surface-5 bg-surface-1 p-3 font-mono text-xs leading-relaxed text-[var(--color-text-default)]"
                />
            </template>
        </div>

        <template #actions>
            <div class="flex flex-wrap justify-end gap-2">
                <Button :disabled="busy" @click="markBaseline">{{
                    formatMessage(messages.mark)
                }}</Button>
                <Button :disabled="busy || changes.length === 0" @click="saveToFile">{{
                    formatMessage(messages.save)
                }}</Button>
                <Button :disabled="busy || changes.length === 0" @click="copy">{{
                    formatMessage(messages.copy)
                }}</Button>
            </div>
        </template>
    </NewModal>
</template>
