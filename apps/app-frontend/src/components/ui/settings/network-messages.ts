// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { defineMessages } from '@modrinth/ui'

export const networkMessages = defineMessages({
    title: { id: 'app.settings.network.title', defaultMessage: 'Connection tests' },
    mode: { id: 'app.settings.network.mode', defaultMessage: 'Connection method' },
    launcher: {
        id: 'app.settings.network.launcher',
        defaultMessage: 'Use launcher proxy settings',
    },
    direct: { id: 'app.settings.network.direct', defaultMessage: 'Direct connection' },
    runAll: { id: 'app.settings.network.run-all', defaultMessage: 'Test all services' },
    stop: { id: 'app.settings.network.stop', defaultMessage: 'Stop testing' },
    run: { id: 'app.settings.network.run', defaultMessage: 'Test' },
    runTarget: { id: 'app.settings.network.run-target', defaultMessage: 'Test {name}' },
    copy: { id: 'app.settings.network.copy', defaultMessage: 'Copy report' },
    copied: { id: 'app.settings.network.copied', defaultMessage: 'Report copied' },
    copyFailed: {
        id: 'app.settings.network.copy-failed',
        defaultMessage: 'Could not copy the report. Try again.',
    },
    idle: { id: 'app.settings.network.idle', defaultMessage: 'Not tested' },
    queued: { id: 'app.settings.network.queued', defaultMessage: 'Waiting' },
    running: { id: 'app.settings.network.running', defaultMessage: 'Testing…' },
    cancelled: { id: 'app.settings.network.cancelled', defaultMessage: 'Stopped' },
    failed: { id: 'app.settings.network.failed', defaultMessage: 'Connection failed' },
    success: { id: 'app.settings.network.success', defaultMessage: 'Responding' },
    restricted: { id: 'app.settings.network.restricted', defaultMessage: 'Access restricted' },
    http_error: { id: 'app.settings.network.http-error', defaultMessage: 'HTTP error' },
    response: { id: 'app.settings.network.response', defaultMessage: 'Response time' },
    peer: { id: 'app.settings.network.peer', defaultMessage: 'Connection peer IP' },
    sample: { id: 'app.settings.network.sample', defaultMessage: 'Short download sample' },
    details: { id: 'app.settings.network.details', defaultMessage: 'Connection details' },
    resolved: { id: 'app.settings.network.resolved', defaultMessage: 'DNS addresses' },
    dnsTime: { id: 'app.settings.network.dns-time', defaultMessage: 'DNS lookup time' },
    dnsMode: { id: 'app.settings.network.dns-mode', defaultMessage: 'DNS method' },
    systemDns: { id: 'app.settings.network.system-dns', defaultMessage: 'System DNS' },
    doh: { id: 'app.settings.network.doh', defaultMessage: 'DNS over HTTPS' },
    proxy: { id: 'app.settings.network.proxy', defaultMessage: 'Proxy setting' },
    systemProxy: { id: 'app.settings.network.system-proxy', defaultMessage: 'System proxy' },
    customProxy: { id: 'app.settings.network.custom-proxy', defaultMessage: 'Custom proxy' },
    proxyHelp: {
        id: 'app.settings.network.proxy-help',
        defaultMessage:
            'With a proxy or VPN, the peer IP may belong to the proxy. DNS addresses are resolved by the launcher and may differ from the proxy’s destination.',
    },
    dnsFailed: { id: 'app.settings.network.dns-failed', defaultMessage: 'DNS lookup failed' },
    requestFailed: {
        id: 'app.settings.network.request-failed',
        defaultMessage: 'The test could not start. Retry this service.',
    },
    restrictedHelp: {
        id: 'app.settings.network.restricted-help',
        defaultMessage: 'The server refused this request.',
    },
    timeout: {
        id: 'app.settings.network.error.timeout',
        defaultMessage: 'The connection timed out.',
    },
    connection: {
        id: 'app.settings.network.error.connection',
        defaultMessage: 'Could not connect. Check DNS, your proxy, or the TLS connection.',
    },
    body: {
        id: 'app.settings.network.error.body',
        defaultMessage: 'The response body could not be read.',
    },
    request: { id: 'app.settings.network.error.request', defaultMessage: 'The request failed.' },
    empty_body: {
        id: 'app.settings.network.error.empty-body',
        defaultMessage: 'No download data was received.',
    },
    status: { id: 'app.settings.network.status', defaultMessage: 'HTTP status' },
    protocol: { id: 'app.settings.network.protocol', defaultMessage: 'HTTP protocol' },
    tested: { id: 'app.settings.network.tested', defaultMessage: 'Tested at' },
    launcherVersion: {
        id: 'app.settings.network.launcher-version',
        defaultMessage: 'Launcher version',
    },
    platform: { id: 'app.settings.network.platform', defaultMessage: 'Platform' },
    url: { id: 'app.settings.network.url', defaultMessage: 'Request URL' },
    tls: { id: 'app.settings.network.tls', defaultMessage: 'TLS certificate verification' },
    tlsOn: { id: 'app.settings.network.tls-on', defaultMessage: 'Enabled' },
    tlsOff: { id: 'app.settings.network.tls-off', defaultMessage: 'Disabled in launcher settings' },
    stale: { id: 'app.settings.network.stale', defaultMessage: 'Previous result' },
})
