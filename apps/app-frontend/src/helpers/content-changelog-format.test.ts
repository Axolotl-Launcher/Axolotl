import { expect, it } from 'vitest'

import type { ContentBaselineItem, ContentChange } from './content-changelog.ts'
import { type ChangelogLabels, formatContentChangelog } from './content-changelog-format.ts'

function item(
    title: string,
    projectType: string,
    version: string | null,
    fileName = `${title}.jar`,
): ContentBaselineItem {
    return {
        provider: null,
        project_id: null,
        release_id: null,
        mod_id: null,
        title,
        version,
        file_name: fileName,
        project_type: projectType,
        enabled: true,
        pack_managed: false,
    }
}

function changed(
    kind: ContentChange['kind'],
    before: ContentBaselineItem | null,
    after: ContentBaselineItem | null,
): ContentChange {
    const source = (after ?? before)!
    return { kind, projectType: source.project_type, title: source.title, before, after }
}

const typeNames: Record<string, string> = { mod: '模组', shaderpack: '光影' }
const kindNames: Record<ContentChange['kind'], string> = {
    added: '新增',
    removed: '移除',
    updated: '更新',
    enabled: '启用',
    disabled: '禁用',
}
const labels: ChangelogLabels = {
    projectType: (type) => typeNames[type] ?? type,
    kind: (kind) => kindNames[kind],
}

const changes = [
    changed('added', null, item('Iris', 'mod', '1.8.0')),
    changed('removed', item('Lithium', 'mod', null, 'lithium-0.14.jar'), null),
    changed('updated', item('Sodium', 'mod', '0.5.11'), item('Sodium', 'mod', '0.6.0')),
    changed('added', null, item('Complementary', 'shaderpack', 'r5.4')),
]

it('formats changes as Markdown grouped by content type and change kind', () => {
    expect(formatContentChangelog(changes, 'markdown', labels)).toBe(
        [
            '## 模组',
            '',
            '### 新增',
            '',
            '- Iris 1.8.0',
            '',
            '### 移除',
            '',
            '- Lithium',
            '',
            '### 更新',
            '',
            '- Sodium 0.5.11 → 0.6.0',
            '',
            '## 光影',
            '',
            '### 新增',
            '',
            '- Complementary r5.4',
            '',
        ].join('\n'),
    )
})

it('formats changes as indented plain text', () => {
    expect(formatContentChangelog(changes, 'text', labels)).toBe(
        [
            '模组',
            '  新增',
            '    Iris 1.8.0',
            '  移除',
            '    Lithium',
            '  更新',
            '    Sodium 0.5.11 → 0.6.0',
            '',
            '光影',
            '  新增',
            '    Complementary r5.4',
            '',
        ].join('\n'),
    )
})

it('uses file names when a version change has no readable version', () => {
    const unknown = changed(
        'updated',
        item('Tweaks', 'mod', null, 'tweaks-a.jar'),
        item('Tweaks', 'mod', null, 'tweaks-b.jar'),
    )

    expect(formatContentChangelog([unknown], 'text', labels)).toBe(
        ['模组', '  更新', '    Tweaks tweaks-a.jar → tweaks-b.jar', ''].join('\n'),
    )
})
