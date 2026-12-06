// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

// This tag was published only for temporary testing and is not a release baseline.
export function isExcludedRelease(tag) {
    return tag === 'v1.9.9'
}

export function selectLatestStableRelease(releases) {
    return releases.find(
        (release) => !release.draft && !release.prerelease && !isExcludedRelease(release.tag_name),
    )
}

export function missingWebsiteAnnouncementVersions(previous, next) {
    const nextVersions = new Set(next.map((entry) => entry.version))
    return previous
        .map((entry) => entry.version)
        .filter((version) => {
            if (nextVersions.has(version)) return false

            // A later sync can also include the stable release that superseded a beta.
            const stableVersion = /^(\d+\.\d+\.\d+)-beta(?:\.|$)/i.exec(version)?.[1]
            return !stableVersion || !nextVersions.has(stableVersion)
        })
}
