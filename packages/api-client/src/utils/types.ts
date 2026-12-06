// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-License-Identifier: LGPL-3.0-only

export type Override<T, R> = Omit<T, keyof R> & R
export type RawDecimal = string | number
