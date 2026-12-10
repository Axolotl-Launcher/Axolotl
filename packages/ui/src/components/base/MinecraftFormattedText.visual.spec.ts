// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'

import MinecraftFormattedText from './MinecraftFormattedText.vue'

it('animates visible obfuscated names and keeps hidden rows and long names static', async () => {
    const row = document.createElement('div')
    document.body.append(row)
    const wrapper = mount(MinecraftFormattedText, {
        props: { legacy: true, text: '§kSecret' },
        attachTo: row,
    })
    const animation = () =>
        getComputedStyle(wrapper.get('[aria-hidden="true"]').element, '::before').animationName
    try {
        expect(wrapper.get('.sr-only').text()).toBe('Secret')
        await expect.poll(animation).not.toBe('none')
        const glyphs = () =>
            getComputedStyle(wrapper.get('[aria-hidden="true"]').element, '::before').content
        const initialFrame = glyphs()
        await expect.poll(glyphs, { interval: 30 }).not.toBe(initialFrame)
        row.inert = true
        expect(animation()).toBe('none')
        row.inert = false
        await expect.poll(animation).not.toBe('none')

        row.style.transform = 'translateY(200vh)'
        await expect.poll(animation).toBe('none')
        row.style.transform = ''
        await expect.poll(animation).not.toBe('none')

        const longName = 'Secret'.repeat(200)
        await wrapper.setProps({ text: '§k' + longName })
        expect(animation()).toBe('none')
        expect(wrapper.get('.sr-only').text()).toBe(longName)
        const mask = glyphs()
        expect(JSON.parse(mask)).toHaveLength(longName.length)
        expect(mask).not.toContain('Secret')
    } finally {
        wrapper.unmount()
        row.remove()
    }
})
