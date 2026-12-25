import { expect, it } from 'vitest'

import { type ContentBaselineItem, diffContentBaseline } from './content-changelog.ts'

function mod(overrides: Partial<ContentBaselineItem> & { title: string }): ContentBaselineItem {
    return {
        provider: null,
        project_id: null,
        release_id: null,
        mod_id: null,
        version: null,
        file_name: `${overrides.title}.jar`,
        project_type: 'mod',
        enabled: true,
        pack_managed: false,
        ...overrides,
    }
}

const sodiumOld = mod({
    title: 'Sodium',
    provider: 'modrinth',
    project_id: 'AANobbMI',
    release_id: 'old',
    version: '0.5.11',
})
const sodiumNew = { ...sodiumOld, release_id: 'new', version: '0.6.0' }
const lithium = mod({ title: 'Lithium', provider: 'modrinth', project_id: 'gvQqBUqZ' })
const iris = mod({ title: 'Iris', provider: 'modrinth', project_id: 'YL57xq9U' })

it('reports added, removed and version-changed content', () => {
    expect(diffContentBaseline([sodiumOld, lithium], [sodiumNew, iris])).toEqual([
        { kind: 'added', projectType: 'mod', title: 'Iris', before: null, after: iris },
        { kind: 'removed', projectType: 'mod', title: 'Lithium', before: lithium, after: null },
        {
            kind: 'updated',
            projectType: 'mod',
            title: 'Sodium',
            before: sodiumOld,
            after: sodiumNew,
        },
    ])
})

it('reports enable state changes and can leave modpack content out', () => {
    const disabledLithium = { ...lithium, enabled: false, file_name: 'Lithium.jar.disabled' }
    const packOld = mod({ title: 'Pack Core', project_id: 'core', provider: 'modrinth' })
    const packNew = { ...packOld, version: '2.0', pack_managed: true }
    const baseline = [lithium, { ...packOld, pack_managed: true }]
    const current = [disabledLithium, packNew]

    expect(diffContentBaseline(baseline, current).map(({ kind, title }) => [kind, title])).toEqual([
        ['updated', 'Pack Core'],
        ['disabled', 'Lithium'],
    ])
    expect(
        diffContentBaseline(baseline, current, { includePackManaged: false }).map(
            ({ kind, title }) => [kind, title],
        ),
    ).toEqual([['disabled', 'Lithium']])
})

it('pairs duplicate copies of one project one to one', () => {
    const copyA = { ...lithium, file_name: 'lithium-a.jar' }
    const copyB = { ...lithium, file_name: 'lithium-b.jar' }

    expect(
        diffContentBaseline([copyA, copyB], [copyA]).map(({ kind, before }) => [
            kind,
            before?.file_name,
        ]),
    ).toEqual([['removed', 'lithium-b.jar']])
})

it('matches content by its mod ID when the provider changed or is unknown', () => {
    const fromCurseForge = mod({
        title: 'Sodium',
        provider: 'curseforge',
        project_id: '394468',
        mod_id: 'sodium',
        version: '0.5.11',
    })
    const fromModrinth = { ...sodiumOld, mod_id: 'sodium', version: '0.6.0' }
    const localOld = mod({ title: 'My Tweaks', mod_id: 'mytweaks', version: '1.0' })
    const localNew = { ...localOld, file_name: 'mytweaks-1.1.jar', version: '1.1' }

    expect(
        diffContentBaseline([fromCurseForge, localOld], [fromModrinth, localNew]).map(
            ({ kind, title }) => [kind, title],
        ),
    ).toEqual([
        ['updated', 'My Tweaks'],
        ['updated', 'Sodium'],
    ])
})
