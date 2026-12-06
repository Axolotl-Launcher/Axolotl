// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import assert from 'node:assert/strict'
import { test } from 'node:test'

import {
    isExcludedRelease,
    missingWebsiteAnnouncementVersions,
    selectLatestStableRelease,
} from './release-policy.mjs'

test('only the temporary test tag is excluded', () => {
    assert.equal(isExcludedRelease('v1.9.9'), true)
    for (const tag of ['v1.9.8', 'v1.9.9-beta.1', 'v1.9.10', 'v1.10.0-beta.3']) {
        assert.equal(isExcludedRelease(tag), false, tag)
    }
})

test('latest stable selection skips the test release, drafts and prereleases', () => {
    const releases = [
        { tag_name: 'v1.9.9', draft: false, prerelease: false },
        { tag_name: 'v1.10.0-beta.3', draft: false, prerelease: true },
        { tag_name: 'v1.10.0', draft: true, prerelease: false },
        { tag_name: 'v1.9.8', draft: false, prerelease: false },
    ]
    assert.equal(selectLatestStableRelease(releases), releases[3])
    assert.equal(selectLatestStableRelease(releases.slice(0, 3)), undefined)
})

test('a subsequent official stable release remains eligible', () => {
    const release = { tag_name: 'v1.9.10', draft: false, prerelease: false }
    assert.equal(selectLatestStableRelease([release]), release)
})

const announcements = (...versions) => versions.map((version) => ({ version }))

test('a later website sync can remove betas whose stable release is in the catalog', () => {
    const previous = announcements('1.11.2-beta.4', '1.11.2-beta.3', '1.11.1')
    const next = announcements('1.11.3', '1.11.2', '1.11.1')
    assert.deepEqual(missingWebsiteAnnouncementVersions(previous, next), [])
})

test('website sync rejects removing other published versions', () => {
    const previous = announcements('1.11.4', '1.11.3-beta.1', '1.11.2-rc.1', '1.11.2-beta.2')
    const next = announcements('1.11.3-beta.2', '1.11.2')
    assert.deepEqual(missingWebsiteAnnouncementVersions(previous, next), [
        '1.11.4',
        '1.11.3-beta.1',
        '1.11.2-rc.1',
    ])
})
