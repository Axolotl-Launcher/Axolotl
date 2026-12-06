// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

export type ImageViewerEditorSource = {
    id: string
    path: string
}

export type ImageViewerEditorItem = {
    id: string
    src: string
    alt: string
    title?: string
    description?: string
    editorSource?: ImageViewerEditorSource
}

export type ImageViewerEditorData = {
    source: Blob
}

export type ImageViewerEditorMetadata = {
    size: number
    width: number
    height: number
}

export type ImageViewerEditorSavePayload = {
    item: ImageViewerEditorItem
    pngBytes: Uint8Array
    mode: 'create_copy' | 'replace_edit'
}
