import {
    CHANGE_KIND_ORDER,
    type ContentChange,
    type ContentChangeKind,
} from './content-changelog.ts'

export type ChangelogFormat = 'markdown' | 'text'

/** Localized headings supplied by the caller. */
export interface ChangelogLabels {
    projectType: (projectType: string) => string
    kind: (kind: ContentChangeKind) => string
}

const TYPE_ORDER = ['mod', 'resourcepack', 'shaderpack', 'datapack', 'schematic']

function typeRank(projectType: string): number {
    const rank = TYPE_ORDER.indexOf(projectType)
    return rank === -1 ? TYPE_ORDER.length : rank
}

function describe(change: ContentChange): string {
    const { before, after } = change
    if (change.kind === 'updated' && before && after) {
        const [from, to] =
            before.version && after.version
                ? [before.version, after.version]
                : [before.file_name, after.file_name]
        return `${change.title} ${from} → ${to}`
    }
    const version =
        change.kind === 'added' || change.kind === 'removed' ? (after ?? before)?.version : null
    return version ? `${change.title} ${version}` : change.title
}

/** Renders changes grouped by content type, then by change kind, in the order given. */
export function formatContentChangelog(
    changes: ContentChange[],
    format: ChangelogFormat,
    labels: ChangelogLabels,
): string {
    const types = [...new Set(changes.map((change) => change.projectType))].sort(
        (a, b) => typeRank(a) - typeRank(b) || a.localeCompare(b),
    )
    const sections = types.map((projectType) => {
        const ofType = changes.filter((change) => change.projectType === projectType)
        const groups = CHANGE_KIND_ORDER.map((kind) => ({
            kind,
            lines: ofType.filter((change) => change.kind === kind).map(describe),
        })).filter((group) => group.lines.length > 0)
        const heading = labels.projectType(projectType)
        if (format === 'markdown') {
            return [
                `## ${heading}`,
                '',
                ...groups.flatMap((group) => [
                    `### ${labels.kind(group.kind)}`,
                    '',
                    ...group.lines.map((line) => `- ${line}`),
                    '',
                ]),
            ]
        }
        return [
            heading,
            ...groups.flatMap((group) => [
                `  ${labels.kind(group.kind)}`,
                ...group.lines.map((line) => `    ${line}`),
            ]),
            '',
        ]
    })
    return sections.flat().join('\n')
}
