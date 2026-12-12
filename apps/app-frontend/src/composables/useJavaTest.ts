// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { onScopeDispose, ref } from 'vue'

import { trackEvent } from '@/helpers/analytics'
import { test_jre } from '@/helpers/jre.js'

export default function useJavaTest() {
    const testingJava = ref(false)
    const javaTestResult = ref<boolean | null>(null)
    let testDebounceTimer: ReturnType<typeof setTimeout> | null = null
    let generation = 0

    function reset(path: string) {
        if (testDebounceTimer !== null) clearTimeout(testDebounceTimer)
        testDebounceTimer = null
        javaTestResult.value = null
        testingJava.value = Boolean(path)
        return ++generation
    }

    async function runJavaTest(id: number, path: string, version: number | null, track: boolean) {
        let success: boolean
        try {
            success = await test_jre(path, version)
        } catch {
            success = false
        }
        if (id !== generation) return
        javaTestResult.value = success
        testingJava.value = false

        if (track) {
            trackEvent('JavaTest', { path, success })
        }
    }

    function testJavaInstallationDebounced(path: string, version: number | null, delay = 600) {
        const id = reset(path)
        if (!path) return
        testDebounceTimer = setTimeout(() => {
            testDebounceTimer = null
            void runJavaTest(id, path, version, false)
        }, delay)
    }

    async function testJavaInstallation(path: string, version: number | null, track = false) {
        const id = reset(path)
        if (path) await runJavaTest(id, path, version, track)
    }

    onScopeDispose(() => reset(''))

    return {
        testingJava,
        javaTestResult,
        testJavaInstallationDebounced,
        testJavaInstallation,
    }
}
