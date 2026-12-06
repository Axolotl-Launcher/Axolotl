// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-License-Identifier: GPL-3.0-only

type NonEmptyObject<T> = T extends object ? (keyof T extends never ? never : T) : never
type ValidKeys<T> = NonEmptyObject<T> extends infer O ? (O extends object ? keyof O : never) : never
