// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: LGPL-3.0-only

import type { AbstractFeature } from '../core/abstract-feature'
import type { RequestContext } from './request'

export type MaybePromise<T> = T | Promise<T>
export type UserAgentProvider = string | (() => MaybePromise<string | undefined>)
export type BaseUrlConfig = string | (() => string)

/**
 * Request lifecycle hooks
 */
export type RequestHooks = {
    /**
     * Called before request is sent (after all features have processed)
     */
    onRequest?: (context: RequestContext) => void | Promise<void>

    /**
     * Called after successful response (before features process response)
     */
    onResponse?: <T>(data: T, context: RequestContext) => void | Promise<void>

    /**
     * Called when request fails (after all features have processed error)
     */
    onError?: (error: Error, context: RequestContext) => void | Promise<void>
}

/**
 * Client configuration
 */
export interface ClientConfig {
    /**
     * User agent string or provider for requests
     * Should identify your application (e.g., 'my-app/1.0.0')
     * If not provided, the platform's default user agent will be used
     */
    userAgent?: UserAgentProvider

    /**
     * Base URL for Labrinth API (main Modrinth API)
     * @default 'https://api.modrinth.com'
     */
    labrinthBaseUrl?: BaseUrlConfig

    /**
     * Default request timeout in milliseconds
     * @default 10000
     */
    timeout?: number

    /**
     * Additional default headers to include in all requests
     */
    headers?: Record<string, string>

    /**
     * Features to enable for this client
     * Features are applied in the order they appear in this array
     */
    features?: AbstractFeature[]

    /**
     * Request lifecycle hooks
     */
    hooks?: RequestHooks
}
