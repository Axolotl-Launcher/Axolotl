// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { createContext } from '.'

export interface PickedFile {
    /** Browser File object */
    file: File
    /** Native file system path (available on Tauri, undefined on web) */
    path?: string
    /** URL suitable for display (blob URL on web, convertFileSrc URL on Tauri) */
    previewUrl: string
    /** Whether the image should be displayed without the standard avatar frame */
    frameless?: boolean
}

export interface PickedModpackFile extends Omit<PickedFile, 'file'> {
    /** Only present for upload flows; native imports avoid copying huge packs into the browser heap. */
    file?: File
}

export interface PickModpackFileOptions {
    /** Set to false when a native path can be streamed directly by the backend. */
    readFile?: boolean
}

export interface FilePickerProvider {
    /** Pick an image file (for icons) */
    pickImage: () => Promise<PickedFile | null>
    /** Pick an uploaded or bundled instance icon when the platform provides a dedicated picker */
    pickInstanceIcon?: () => Promise<PickedFile | null>
    /** Resolve the default built-in instance icon URL for a loader */
    getLoaderInstanceIconUrl?: (loader: string) => string | null
    /** Pick a folder (directory) — returns path only, no file content */
    pickFolder?: () => Promise<{ path: string } | null>
    /**
     * Pick any file — returns path only, no file content. Used by import flows
     * that stream from the native path.
     */
    pickFile?: (options?: PickFileOptions) => Promise<{ path: string } | null>
    /** Pick a .mrpack modpack file */
    pickModpackFile: (options?: PickModpackFileOptions) => Promise<PickedModpackFile | null>
}

export interface PickFileOptions {
    /** Dialog filter name, e.g. "Modpack" */
    name?: string
    /** Allowed extensions, without the leading dot */
    extensions?: string[]
}

export const [injectFilePicker, provideFilePicker] = createContext<FilePickerProvider>('FilePicker')
