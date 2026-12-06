// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { defineMessages } from '@modrinth/ui'

import type { HongshiErrorType } from '@/helpers/multiplayer'

export const hongshiMessages = defineMessages({
    unsupported: {
        id: 'app.multiplayer.hongshi.unsupported',
        defaultMessage:
            'RedStone Online 2.1 is not available for this operating system or architecture.',
    },
    node_list: {
        id: 'app.multiplayer.hongshi.error.node-list',
        defaultMessage: 'Could not load relay nodes. Check your connection and refresh the list.',
    },
    node_unavailable: {
        id: 'app.multiplayer.hongshi.error.node-unavailable',
        defaultMessage: 'No relay could create a room. Refresh the nodes or choose another relay.',
    },
    invalid_port: {
        id: 'app.multiplayer.hongshi.error.invalid-port',
        defaultMessage: 'Enter a local port between 1 and 65535.',
    },
    kernel_start: {
        id: 'app.multiplayer.hongshi.error.kernel-start',
        defaultMessage:
            'The RedStone Online 2.1 kernel could not start a room. Try again or open the logs.',
    },
    kernel_exit: {
        id: 'app.multiplayer.hongshi.error.kernel-exit',
        defaultMessage:
            'The RedStone Online 2.1 kernel stopped unexpectedly. Create a new room or open the logs.',
    },
    kernel_output: {
        id: 'app.multiplayer.hongshi.error.kernel-output',
        defaultMessage:
            'The RedStone Online 2.1 kernel returned an invalid address or output. Open the logs for details.',
    },
    unknown: {
        id: 'app.multiplayer.hongshi.error.unknown',
        defaultMessage:
            'Could not create the RedStone Online 2.1 room. Try again or open the logs.',
    },
})

export function hongshiErrorMessage(type: HongshiErrorType | null | undefined) {
    return hongshiMessages[type ?? 'unknown']
}
