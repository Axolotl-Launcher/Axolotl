/** One content entry as the launcher recorded it in a baseline or reads it now. */
export interface ContentBaselineItem {
    provider: string | null
    project_id: string | null
    release_id: string | null
    /** Mod identifier parsed from the file's own metadata. */
    mod_id: string | null
    title: string
    version: string | null
    file_name: string
    project_type: string
    enabled: boolean
    pack_managed: boolean
}

export interface ContentBaseline {
    captured_at: string
    items: ContentBaselineItem[]
}

export type ContentBaselineSlot = 'pre_update' | 'marked'

/** A recorded baseline per slot together with the instance's current content. */
export interface ContentChangelogSources {
    baselines: Record<ContentBaselineSlot, ContentBaseline | null>
    current: ContentBaselineItem[]
}

export type ContentChangeKind = 'added' | 'removed' | 'updated' | 'enabled' | 'disabled'

export interface ContentChange {
    kind: ContentChangeKind
    projectType: string
    title: string
    before: ContentBaselineItem | null
    after: ContentBaselineItem | null
}

export const CHANGE_KIND_ORDER: ContentChangeKind[] = [
    'added',
    'removed',
    'updated',
    'enabled',
    'disabled',
]

/**
 * Identities tried in order. A later identity only pairs entries that no
 * earlier one matched, so a project that moved between providers still pairs
 * through the mod ID its file declares.
 */
const IDENTITIES: Array<(item: ContentBaselineItem) => string | null> = [
    (item) => (item.provider && item.project_id ? `${item.provider}:${item.project_id}` : null),
    (item) => (item.mod_id ? `mod:${item.mod_id}` : null),
    (item) => `file:${item.file_name.replace(/\.disabled$/, '')}`,
]

function pair(
    baseline: ContentBaselineItem[],
    current: ContentBaselineItem[],
): {
    pairs: Array<[ContentBaselineItem, ContentBaselineItem]>
    removed: ContentBaselineItem[]
    added: ContentBaselineItem[]
} {
    let removed = [...baseline]
    let added = [...current]
    const pairs: Array<[ContentBaselineItem, ContentBaselineItem]> = []
    for (const identity of IDENTITIES) {
        const waiting = new Map<string, ContentBaselineItem[]>()
        for (const before of removed) {
            const id = identity(before)
            if (id) waiting.set(id, [...(waiting.get(id) ?? []), before])
        }
        const unmatched: ContentBaselineItem[] = []
        for (const after of added) {
            const id = identity(after)
            const before = id ? waiting.get(id)?.shift() : undefined
            if (before) pairs.push([before, after])
            else unmatched.push(after)
        }
        const paired = new Set(pairs.map(([before]) => before))
        removed = removed.filter((before) => !paired.has(before))
        added = unmatched
    }
    return { pairs, removed, added }
}

function change(
    kind: ContentChangeKind,
    before: ContentBaselineItem | null,
    after: ContentBaselineItem | null,
): ContentChange {
    const item = (after ?? before)!
    return { kind, projectType: item.project_type, title: item.title, before, after }
}

/**
 * Compares a recorded baseline with the current content, ordered by change kind
 * and then by title.
 */
export function diffContentBaseline(
    baseline: ContentBaselineItem[],
    current: ContentBaselineItem[],
    { includePackManaged = true }: { includePackManaged?: boolean } = {},
): ContentChange[] {
    const included = (item: ContentBaselineItem) => includePackManaged || !item.pack_managed
    const { pairs, removed, added } = pair(baseline.filter(included), current.filter(included))
    const changes: ContentChange[] = [
        ...added.map((after) => change('added', null, after)),
        ...removed.map((before) => change('removed', before, null)),
    ]
    for (const [before, after] of pairs) {
        if (before.release_id !== after.release_id || before.version !== after.version) {
            changes.push(change('updated', before, after))
        } else if (before.enabled !== after.enabled) {
            changes.push(change(after.enabled ? 'enabled' : 'disabled', before, after))
        }
    }
    return changes.sort(
        (a, b) =>
            CHANGE_KIND_ORDER.indexOf(a.kind) - CHANGE_KIND_ORDER.indexOf(b.kind) ||
            a.title.localeCompare(b.title),
    )
}
