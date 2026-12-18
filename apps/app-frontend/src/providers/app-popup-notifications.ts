// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { AbstractPopupNotificationManager, type PopupNotification } from '@modrinth/ui'
import { type Ref, ref } from 'vue'

export class AppPopupNotificationManager extends AbstractPopupNotificationManager {
    // Download dismissal is scoped to the current job signature by AppActionBar.
    private readonly state: Ref<PopupNotification[]> = ref([])

    public getNotifications(): PopupNotification[] {
        return this.state.value
    }

    protected addNotificationToStorage(notification: PopupNotification): void {
        this.state.value.unshift(notification)
    }

    protected removeNotificationFromStorage(id: string | number): void {
        const index = this.state.value.findIndex((n) => n.id === id)
        if (index > -1) this.state.value.splice(index, 1)
    }

    protected clearAllNotificationsFromStorage(): void {
        this.state.value.splice(0)
    }
}
