// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { inject, type InjectionKey, type Ref, ref } from 'vue'

export const worldNameFormattingKey: InjectionKey<Readonly<Ref<boolean>>> =
    Symbol('worldNameFormatting')

export function useWorldNameFormatting() {
    return inject(worldNameFormattingKey, () => ref(true), true)
}
