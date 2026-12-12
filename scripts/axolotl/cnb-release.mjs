// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { pipeline } from 'node:stream/promises'
import { setTimeout as delay } from 'node:timers/promises'
import { portableTargets } from './create-update-manifest.mjs'
import { isExcludedRelease, selectLatestStableRelease } from './release-policy.mjs'
import {
    assetDownloadUrl,
    githubApiBase,
    githubDownloadBase,
    releaseVersion,
    verifyAssetUrl,
    verifyRelease,
} from './release-utils.mjs'
import { verifyUpdateManifest } from './verify-update-manifest.mjs'

const [command, tag, outputDirectory] = process.argv.slice(2)
if (isExcludedRelease(tag)) {
    console.log(`Skipping temporary test release ${tag}`)
    process.exit(0)
}
const apiEndpoint = (process.env.CNB_API_ENDPOINT || 'https://api.cnb.cool').replace(/\/$/, '')
releaseVersion(tag)
const repo = process.env.CNB_REPO_SLUG || 'axlmc/Axolotl'
const token = process.env.CNB_TOKEN
const tokenUser = process.env.CNB_TOKEN_USER_NAME || 'cnb'
const repoUrl = process.env.CNB_REPO_URL_HTTPS || `https://cnb.cool/${repo}.git`
const githubReleaseBaseUrl = (process.env.GITHUB_RELEASE_BASE_URL || githubDownloadBase()).replace(
    /\/$/,
    '',
)
const githubApiBaseUrl = (process.env.GITHUB_API_BASE_URL || githubApiBase()).replace(/\/$/, '')
const requestTimeout = 60_000
const transferTimeout = 2 * 60 * 60_000
const retryDelays = [2000, 4000, 8000]
const retryableStatuses = new Set([408, 429, 500, 502, 503, 504])
const retryableCodes = new Set([
    'EAI_AGAIN',
    'ECONNREFUSED',
    'ECONNRESET',
    'EHOSTUNREACH',
    'ENETUNREACH',
    'EPIPE',
    'ETIMEDOUT',
    'UND_ERR_BODY_TIMEOUT',
    'UND_ERR_CONNECT_TIMEOUT',
    'UND_ERR_HEADERS_TIMEOUT',
    'UND_ERR_SOCKET',
])
const configuredAssetMirrorConcurrency = Number(process.env.ASSET_MIRROR_CONCURRENCY || 4)
const assetMirrorConcurrency =
    Number.isSafeInteger(configuredAssetMirrorConcurrency) && configuredAssetMirrorConcurrency > 0
        ? configuredAssetMirrorConcurrency
        : 4

if (command !== 'finalize' || !tag || !outputDirectory || !token) {
    throw new Error(
        'Usage: node cnb-release.mjs finalize <tag> <output-dir>; CNB_TOKEN is required',
    )
}

const apiHeaders = {
    Accept: 'application/vnd.cnb.api+json',
    Authorization: `Bearer ${token}`,
}
const githubApiHeaders = {
    Accept: 'application/vnd.github+json',
    'User-Agent': 'Axolotl-CNB-Release',
    ...(process.env.GITHUB_TOKEN ? { Authorization: `Bearer ${process.env.GITHUB_TOKEN}` } : {}),
}

class HttpError extends Error {
    constructor(status, body) {
        super(`HTTP ${status}${body ? `: ${body}` : ''}`)
        this.status = status
    }
}

function retryReason(error) {
    for (let cause = error; cause; cause = cause.cause) {
        if (cause instanceof HttpError && retryableStatuses.has(cause.status)) {
            return `HTTP ${cause.status}`
        }
        if (cause.name === 'TimeoutError') return 'request timed out'
        if (retryableCodes.has(cause.code)) return cause.code
    }
}

async function withNetworkRetry(label, operation, { signal, timeout = requestTimeout } = {}) {
    for (let attempt = 0; ; attempt++) {
        signal?.throwIfAborted()
        const retryDelay = retryDelays[attempt]
        const controller = new AbortController()
        const signals = [controller.signal, AbortSignal.timeout(timeout)]
        if (signal) signals.push(signal)
        try {
            return await operation(AbortSignal.any(signals))
        } catch (error) {
            signal?.throwIfAborted()
            const reason = retryReason(error)
            if (!reason || retryDelay === undefined)
                throw new Error(`${label} failed`, { cause: error })
            console.warn(`${label}: ${reason}; retrying in ${retryDelay / 1000}s`)
        } finally {
            controller.abort()
        }
        await delay(retryDelay, undefined, { signal })
    }
}

async function request(url, options, allowedStatuses = []) {
    const response = await fetch(url, options)
    if (!response.ok && !allowedStatuses.includes(response.status)) {
        throw new HttpError(response.status, await response.text().catch(() => ''))
    }
    return response
}

function apiRequest(url, options, allowedStatuses) {
    return request(
        url,
        {
            ...options,
            signal: AbortSignal.any([options.signal, AbortSignal.timeout(requestTimeout)]),
            headers: {
                ...apiHeaders,
                ...options.headers,
            },
        },
        allowedStatuses,
    )
}

async function getRelease() {
    return withNetworkRetry(`Looking up CNB release ${tag}`, async (signal) => {
        const response = await apiRequest(
            `${apiEndpoint}/${repo}/-/releases/tags/${encodeURIComponent(tag)}`,
            { signal },
            [404],
        )
        return response.status === 404 ? null : await response.json()
    })
}

async function ensureRelease(githubRelease) {
    const existing = await getRelease()
    if (existing) {
        return existing
    }

    const prerelease = tag.includes('-')
    const created = await withNetworkRetry(`Creating CNB release ${tag}`, async (signal) => {
        const response = await apiRequest(
            `${apiEndpoint}/${repo}/-/releases`,
            {
                signal,
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    tag_name: tag,
                    target_commitish: process.env.CNB_COMMIT || tag,
                    name:
                        process.env.CNB_TAG_RELEASE_TITLE ||
                        githubRelease.name ||
                        `Axolotl Launcher ${tag}`,
                    body: process.env.CNB_TAG_RELEASE_DESC || githubRelease.body || '',
                    draft: true,
                    prerelease,
                    make_latest: 'false',
                }),
            },
            [409],
        )
        return response.status === 409 ? null : await response.json()
    })
    if (created) return created

    for (let attempt = 0; attempt < 10; attempt++) {
        await delay(1000)
        const release = await getRelease()
        if (release) {
            return release
        }
    }
    throw new Error(`Release ${tag} was created concurrently but could not be loaded`)
}

async function createAssetUpload(release, assetName, size, signal) {
    const uploadResponse = await apiRequest(
        `${apiEndpoint}/${repo}/-/releases/${release.id}/asset-upload-url`,
        {
            signal,
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ asset_name: assetName, size, overwrite: true, ttl: 0 }),
        },
    )
    return await uploadResponse.json()
}

async function verifyAssetUpload(upload, signal) {
    const verifyUrl = new URL(upload.verify_url, apiEndpoint).toString()
    await apiRequest(`${verifyUrl}${verifyUrl.includes('?') ? '&' : '?'}ttl=0`, {
        signal,
        method: 'POST',
    })
}

async function uploadAsset(release, assetName, filePath, retryOptions) {
    const size = fs.statSync(filePath).size
    await withNetworkRetry(
        `Uploading ${assetName} to CNB`,
        async (signal) => {
            const upload = await createAssetUpload(release, assetName, size, signal)
            await using body = fs.createReadStream(filePath, { signal })
            await request(upload.upload_url, {
                signal,
                method: 'PUT',
                body,
                duplex: 'half',
                headers: {
                    'Content-Length': String(size),
                    'Content-Type': 'application/octet-stream',
                },
            })
            await verifyAssetUpload(upload, signal)
        },
        retryOptions,
    )
    console.log(`Uploaded ${assetName} to CNB`)
}

async function loadGithubManifest() {
    const manifestUrl = `${githubReleaseBaseUrl}/${encodeURIComponent(tag)}/latest.json`
    const manifest = await withNetworkRetry('Downloading GitHub manifest', async (signal) => {
        const response = await request(manifestUrl, { signal })
        return await response.json()
    })
    verifyUpdateManifest(manifest, tag)
    if (manifest.version !== tag.replace(/^v/, '')) {
        throw new Error(`GitHub manifest version ${manifest.version} does not match ${tag}`)
    }
    return manifest
}

async function loadGithubRelease(url) {
    return withNetworkRetry('Loading GitHub release metadata', async (signal) => {
        const response = await request(url, { signal, headers: githubApiHeaders })
        return await response.json()
    })
}

async function getGithubRelease() {
    return await loadGithubRelease(`${githubApiBaseUrl}/releases/tags/${encodeURIComponent(tag)}`)
}

async function getLatestGithubRelease() {
    const latest = await loadGithubRelease(`${githubApiBaseUrl}/releases/latest`)
    if (!isExcludedRelease(latest.tag_name)) return latest

    for (let page = 1; ; page++) {
        const releases = await loadGithubRelease(
            `${githubApiBaseUrl}/releases?per_page=100&page=${page}`,
        )
        const release = selectLatestStableRelease(releases)
        if (release) return release
        if (releases.length < 100) {
            throw new Error('No eligible stable GitHub release was found')
        }
    }
}

async function mirrorGithubAsset(release, asset, signal) {
    const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'axolotl-cnb-asset-'))
    const filePath = path.join(directory, 'asset')
    const retryOptions = { signal, timeout: transferTimeout }
    try {
        await withNetworkRetry(
            `Downloading ${asset.name} from GitHub`,
            async (signal) => {
                const response = await request(asset.browser_download_url, { signal })
                if (!response.body) throw new Error('Missing GitHub response body')
                await pipeline(response.body, fs.createWriteStream(filePath), { signal })
                if (fs.statSync(filePath).size !== asset.size) {
                    throw new Error(
                        `Downloaded size does not match GitHub metadata (${asset.size} bytes)`,
                    )
                }
            },
            retryOptions,
        )
        await uploadAsset(release, asset.name, filePath, retryOptions)
    } finally {
        fs.rmSync(directory, { recursive: true, force: true })
    }
}

async function mirrorGithubAssets(release, githubRelease) {
    const assets = (githubRelease.assets || []).filter((asset) => asset.name !== 'latest.json')
    const mirroredNames = new Set(assets.map((asset) => asset.name))
    if (mirroredNames.size !== assets.length) {
        throw new Error('GitHub release contains duplicate asset names')
    }
    for (const asset of assets) {
        verifyAssetUrl(asset.browser_download_url, tag, asset.name)
        if (
            !asset.name ||
            !asset.browser_download_url ||
            !Number.isSafeInteger(asset.size) ||
            asset.size < 0
        ) {
            throw new Error(`Invalid or duplicate GitHub release asset: ${asset.name}`)
        }
    }

    let nextAsset = 0
    const controller = new AbortController()
    const { signal } = controller
    const workers = Array.from(
        { length: Math.min(assetMirrorConcurrency, assets.length) },
        async () => {
            try {
                while (!signal.aborted && nextAsset < assets.length) {
                    const asset = assets[nextAsset++]
                    await mirrorGithubAsset(release, asset, signal)
                }
            } catch (error) {
                controller.abort(error)
            }
        },
    )
    await Promise.all(workers)
    signal.throwIfAborted()
    return mirroredNames
}

function createCnbManifest(githubManifest, mirroredNames) {
    const requiredPlatforms = [
        'darwin-aarch64',
        'darwin-x86_64',
        'linux-aarch64',
        'linux-x86_64',
        'windows-x86_64',
    ]
    if (Object.hasOwn(githubManifest.platforms ?? {}, 'windows-aarch64'))
        requiredPlatforms.push('windows-aarch64')
    const platforms = {}
    for (const platform of requiredPlatforms) {
        const update = githubManifest.platforms?.[platform]
        if (
            !update ||
            typeof update.signature !== 'string' ||
            update.signature.trim().length < 32
        ) {
            throw new Error(`Missing signed GitHub update for ${platform}`)
        }
        const filename = decodeURIComponent(path.posix.basename(new URL(update.url).pathname))
        if (!mirroredNames.has(filename)) {
            throw new Error(
                `GitHub release is missing updater artifact ${filename} for ${platform}`,
            )
        }
        platforms[platform] = {
            ...update,
            url: assetDownloadUrl(tag, filename, 'cnb'),
        }
    }

    const artifacts = {}
    for (const target of portableTargets) {
        const artifact = githubManifest.artifacts?.[target.key]
        if (!artifact) continue
        if (!mirroredNames.has(artifact.name)) {
            throw new Error(`GitHub release is missing artifact ${artifact.name} for ${target.key}`)
        }
        artifacts[target.key] = { ...artifact, url: assetDownloadUrl(tag, artifact.name, 'cnb') }
    }

    return {
        ...githubManifest,
        version: tag.replace(/^v/, ''),
        platforms,
        ...(Object.keys(artifacts).length > 0 ? { artifacts } : {}),
    }
}

function publishUpdateBranch(manifestPath) {
    if (tag.includes('-')) {
        return
    }

    const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'axolotl-cnb-update-'))
    const auth = Buffer.from(`${tokenUser}:${token}`).toString('base64')
    const git = (...args) => execFileSync('git', args, { cwd: directory, stdio: 'inherit' })
    git('init')
    git('config', 'user.name', 'Axolotl CNB Release')
    git('config', 'user.email', 'build@cnb.cool')
    git('checkout', '--orphan', 'update')
    fs.copyFileSync(manifestPath, path.join(directory, 'latest.json'))
    git('add', 'latest.json')
    git('commit', '-m', `chore(release): publish ${tag}`)
    git('remote', 'add', 'origin', repoUrl)
    git(
        '-c',
        `http.extraHeader=Authorization: Basic ${auth}`,
        'push',
        '--force',
        'origin',
        'HEAD:update',
    )
}

async function finalizeRelease() {
    fs.mkdirSync(outputDirectory, { recursive: true })
    const [githubManifest, githubRelease, latestGithubRelease] = await Promise.all([
        loadGithubManifest(),
        getGithubRelease(),
        getLatestGithubRelease(),
    ])
    verifyRelease(githubRelease, tag, { published: true })
    const isLatestRelease = githubRelease.tag_name === latestGithubRelease.tag_name
    const release = await ensureRelease(githubRelease)
    const mirroredNames = await mirrorGithubAssets(release, githubRelease)
    const manifest = createCnbManifest(githubManifest, mirroredNames)
    verifyUpdateManifest(manifest, tag, 'cnb', githubRelease)
    const manifestPath = path.join(outputDirectory, 'latest.json')
    fs.writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`)
    await uploadAsset(release, 'latest.json', manifestPath)

    const prerelease = tag.includes('-')
    await withNetworkRetry(`Publishing CNB release ${tag}`, async (signal) => {
        await apiRequest(`${apiEndpoint}/${repo}/-/releases/${release.id}`, {
            signal,
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                name: githubRelease.name || `Axolotl Launcher ${tag}`,
                body: githubRelease.body || '',
                draft: false,
                prerelease,
                make_latest: isLatestRelease ? 'true' : 'false',
            }),
        })
    })
    if (isLatestRelease) {
        publishUpdateBranch(manifestPath)
    } else {
        console.log(`Skipped update branch for non-latest GitHub release ${tag}`)
    }
    console.log(`Published CNB release ${tag}`)
}

await finalizeRelease()
