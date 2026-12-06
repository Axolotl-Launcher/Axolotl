// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import {
    type ImageViewerEditorData,
    type ImageViewerEditorSource,
    provideImageViewerEditor,
} from '@modrinth/ui'
import { readFile } from '@tauri-apps/plugin-fs'

export function setupImageViewerEditorProvider() {
    provideImageViewerEditor({
        async loadEditorData(source: ImageViewerEditorSource): Promise<ImageViewerEditorData> {
            return {
                source: new Blob([await readFile(source.path)], { type: 'image/png' }),
            }
        },
    })
}
