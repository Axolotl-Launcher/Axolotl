// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { afterEach, expect, it, vi } from 'vitest'
import { effectScope } from 'vue'

import useJavaTest from './useJavaTest'

const backend = vi.hoisted(() => ({ test: vi.fn() }))
vi.mock('@/helpers/jre.js', () => ({ test_jre: backend.test }))
vi.mock('@/helpers/analytics', () => ({ trackEvent: vi.fn() }))

afterEach(() => backend.test.mockReset())

it('keeps verification bound to the current Java path even if an older check finishes last', async () => {
    const scope = effectScope()
    try {
        const java = scope.run(useJavaTest)!
        const previous = Promise.withResolvers<boolean>()
        backend.test.mockReturnValueOnce(previous.promise).mockResolvedValueOnce(false)
        const pending = java.testJavaInstallation('C:/old/javaw.exe', 25)
        await java.testJavaInstallation('C:/invalid/javaw.exe', 25)
        previous.resolve(true)
        await pending
        expect(java.javaTestResult.value).toBe(false)

        backend.test.mockResolvedValueOnce(true)
        const clearing = java.testJavaInstallation('C:/old/javaw.exe', 25)
        java.testJavaInstallationDebounced('', 25)
        await clearing
        expect(java.javaTestResult.value).toBeNull()
        expect(java.testingJava.value).toBe(false)
    } finally {
        scope.stop()
    }
})
