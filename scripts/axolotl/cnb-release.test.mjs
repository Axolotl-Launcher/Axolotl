// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'

test('CNB mirrors assets from the configured GitHub repository', async (t) => {
    const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'axolotl-cnb-test-'))
    t.after(() => fs.rmSync(directory, { recursive: true, force: true }))
    const tag = 'v1.11.0-beta.1'
    const names = [
        'Axolotl_universal.app.tar.gz',
        'Axolotl_aarch64.AppImage.tar.gz',
        'Axolotl_amd64.AppImage.tar.gz',
        'Axolotl_x64-setup.nsis.zip',
        'Axolotl_Launcher_1.11.0-beta.1_x64_portable.zip',
        'Axolotl_arm64-setup.nsis.zip',
        'Axolotl_Launcher_1.11.0-beta.1_arm64_portable.zip',
    ]
    const platforms = Object.fromEntries(
        ['darwin-aarch64', 'darwin-x86_64', 'linux-aarch64', 'linux-x86_64', 'windows-x86_64'].map(
            (platform, index) => [
                platform,
                {
                    signature: 'signature'.repeat(12),
                    url: `https://github.com/Example/Fork/releases/download/${tag}/${names[Math.max(0, index - 1)]}`,
                },
            ],
        ),
    )
    platforms['windows-aarch64'] = {
        signature: 'signature'.repeat(12),
        url: `https://github.com/Example/Fork/releases/download/${tag}/${names[5]}`,
    }
    const manifest = {
        version: tag.slice(1),
        platforms,
        artifacts: {
            portable: {
                platform: 'windows-x86_64',
                name: names[4],
                sha256: 'a'.repeat(64),
                url: `https://github.com/Example/Fork/releases/download/${tag}/${names[4]}`,
            },
        },
    }
    manifest.artifacts['portable-arm64'] = {
        platform: 'windows-aarch64',
        name: names[6],
        sha256: 'a'.repeat(64),
        signature: 'signature'.repeat(12),
        size: 4,
        url: `https://github.com/Example/Fork/releases/download/${tag}/${names[6]}`,
    }
    const release = {
        id: 123,
        tag_name: tag,
        draft: false,
        published_at: '2026-10-22T12:00:00Z',
        assets: names.map((name) => ({
            name,
            size: 4,
            browser_download_url: `https://github.com/Example/Fork/releases/download/${tag}/${name}`,
        })),
    }
    const preloader = `
        import assert from 'node:assert/strict'
        const tag = ${JSON.stringify(tag)}
        const release = ${JSON.stringify(release)}
        const manifest = ${JSON.stringify(manifest)}
        const scenario = process.env.CNB_TEST_SCENARIO
        const retriedAsset = release.assets[0]
        let manifestRequests = 0
        let assetDownloads = 0
        let uploadUrls = 0
        let uploadRequests = 0
        const json = (value, status = 200) => new Response(JSON.stringify(value), { status })
        globalThis.fetch = async (url, options = {}) => {
            const value = String(url)
            if (value === 'https://github.com/Example/Fork/releases/download/' + tag + '/latest.json') {
                if (++manifestRequests === 1 && scenario === 'transient') return json({}, 503)
                return json(manifest)
            }
            if (value === 'https://api.github.com/repos/Example/Fork/releases/tags/' + tag) return json(release)
            if (value === 'https://api.github.com/repos/Example/Fork/releases/latest') return json({ tag_name: 'v1.9.8', draft: false, prerelease: false })
            if (value === retriedAsset.browser_download_url && ++assetDownloads === 1 && scenario === 'transient') {
                let sentPartialBody = false
                return new Response(new ReadableStream({
                    pull(controller) {
                        if (!sentPartialBody) {
                            sentPartialBody = true
                            controller.enqueue(new TextEncoder().encode('da'))
                            return
                        }
                        const cause = Object.assign(new Error('other side closed'), { code: 'UND_ERR_SOCKET' })
                        controller.error(new TypeError('terminated', { cause }))
                    },
                }))
            }
            if (release.assets.some(asset => asset.browser_download_url === value)) return new Response('data')
            if (value === 'https://api.cnb.cool/axlmc/Axolotl/-/releases/tags/' + tag) return json({}, 404)
            if (value === 'https://api.cnb.cool/axlmc/Axolotl/-/releases' && options.method === 'POST') return json({ id: 456 })
            if (value.endsWith('/asset-upload-url')) {
                if (scenario === 'quota') return json({ errmsg: 'Resource quota exhausted' }, 402)
                const { asset_name } = JSON.parse(options.body)
                const uploadPath = asset_name === retriedAsset.name ? '/retry/' + ++uploadUrls : '/file'
                return json({ upload_url: 'https://upload.example' + uploadPath, verify_url: '/verify' })
            }
            if (value.startsWith('https://upload.example/retry/')) {
                assert.equal(value, 'https://upload.example/retry/' + ++uploadRequests)
                const chunks = []
                for await (const chunk of options.body) chunks.push(chunk)
                assert.equal(Buffer.concat(chunks).toString(), 'data')
                if (uploadRequests === 1 && scenario === 'transient') return json({}, 502)
                return new Response('')
            }
            if (value === 'https://upload.example/file') {
                for await (const chunk of options.body) assert(chunk.length > 0)
                return new Response('')
            }
            if (value === 'https://api.cnb.cool/verify?ttl=0') return new Response('')
            if (value === 'https://api.cnb.cool/axlmc/Axolotl/-/releases/456' && options.method === 'PATCH') {
                const body = JSON.parse(options.body)
                const expectedAttempts = scenario === 'transient' ? 2 : 1
                assert.equal(manifestRequests, expectedAttempts)
                assert.equal(assetDownloads, expectedAttempts)
                assert.equal(uploadUrls, expectedAttempts)
                assert.equal(uploadRequests, expectedAttempts)
                assert.equal(body.prerelease, true)
                assert.equal(body.make_latest, 'false')
                return json({})
            }
            throw new Error('Unexpected request: ' + value)
        }
    `
    function run(scenario) {
        const outputDirectory = path.join(directory, scenario)
        const result = spawnSync(
            process.execPath,
            [
                '--import',
                `data:text/javascript,${encodeURIComponent(preloader)}`,
                path.join(import.meta.dirname, 'cnb-release.mjs'),
                'finalize',
                tag,
                outputDirectory,
            ],
            {
                encoding: 'utf8',
                timeout: 15000,
                env: {
                    ...process.env,
                    CNB_TOKEN: 'test-token',
                    GITHUB_REPOSITORY: 'Example/Fork',
                    CNB_API_ENDPOINT: 'https://api.cnb.cool',
                    CNB_REPO_SLUG: 'axlmc/Axolotl',
                    GITHUB_API_BASE_URL: '',
                    GITHUB_RELEASE_BASE_URL: '',
                    CNB_TEST_SCENARIO: scenario,
                    TMPDIR: directory,
                    TEMP: directory,
                    TMP: directory,
                },
            },
        )
        assert.ifError(result.error)
        assert.ok(fs.readdirSync(directory).every((name) => !name.startsWith('axolotl-cnb-asset-')))
        return { ...result, manifestPath: path.join(outputDirectory, 'latest.json') }
    }

    await t.test('verifies the final tagged manifest', () => {
        const result = run('success')
        assert.equal(result.status, 0, result.stderr)
        const output = JSON.parse(fs.readFileSync(result.manifestPath, 'utf8'))
        assert.equal(output.version, '1.11.0-beta.1')
        assert.equal(
            output.platforms['darwin-aarch64'].url,
            `https://cnb.cool/axlmc/Axolotl/-/releases/download/${tag}/${names[0]}`,
        )
        assert.equal(
            output.platforms['windows-aarch64'].url,
            `https://cnb.cool/axlmc/Axolotl/-/releases/download/${tag}/${names[5]}`,
        )
        assert.equal(
            output.artifacts['portable-arm64'].url,
            `https://cnb.cool/axlmc/Axolotl/-/releases/download/${tag}/${names[6]}`,
        )
        delete output.artifacts['portable-arm64']
        assert.deepEqual(output.artifacts, {
            portable: {
                platform: 'windows-x86_64',
                name: names[4],
                sha256: 'a'.repeat(64),
                url: `https://cnb.cool/axlmc/Axolotl/-/releases/download/${tag}/${names[4]}`,
            },
        })
    })
    await t.test('retries interrupted downloads and renews upload URLs after a 502', () => {
        const result = run('transient')
        assert.equal(result.status, 0, result.stderr)
        assert.match(result.stderr, /HTTP 503; retrying/)
        assert.match(result.stderr, /UND_ERR_SOCKET; retrying/)
        assert.match(result.stderr, /HTTP 502; retrying/)
        assert.ok(fs.existsSync(result.manifestPath))
    })
    await t.test('fails promptly when the CNB quota is exhausted', () => {
        const result = run('quota')
        assert.equal(result.status, 1)
        assert.match(result.stderr, /HTTP 402.*Resource quota exhausted/)
        assert.doesNotMatch(result.stderr, /retrying/)
        assert.ok(!fs.existsSync(result.manifestPath))
    })
})
