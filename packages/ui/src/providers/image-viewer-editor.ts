// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import type {
    ImageViewerEditorData,
    ImageViewerEditorSource,
} from '#ui/components/image-viewer-editor/types'

import { createContext } from '.'

export interface ImageViewerEditorContext {
    loadEditorData: (source: ImageViewerEditorSource) => Promise<ImageViewerEditorData>
    onShow?: () => void
    onHide?: () => void
}

export const [injectImageViewerEditor, provideImageViewerEditor] =
    createContext<ImageViewerEditorContext>('ImageViewerEditor')
