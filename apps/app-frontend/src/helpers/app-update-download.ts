// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

/** Opens the checked release, including prereleases, instead of a site's default channel. */
export async function openManualAppUpdate(
    version: string,
    openUrl: (url: string) => Promise<void> | void,
): Promise<void> {
    await openUrl(
        `https://github.com/Axolotl-Launcher/Axolotl/releases/tag/${encodeURIComponent(`v${version}`)}`,
    )
}
