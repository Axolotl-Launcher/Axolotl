// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("telemetry")
        .invoke_handler(tauri::generate_handler![notify_online,])
        .build()
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub fn notify_online() {
    theseus::telemetry::notify_online();
}
