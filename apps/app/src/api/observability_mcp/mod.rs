// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

mod commands;
mod config;
mod service;
mod source;

use service::ObservabilityMcpService;
pub use service::{initialize, shutdown};
use tauri::Manager;

pub fn init() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("observability-mcp")
        .invoke_handler(tauri::generate_handler![
            commands::observability_mcp_get_state,
            commands::observability_mcp_configure
        ])
        .setup(|app, _| {
            app.manage(ObservabilityMcpService::default());
            Ok(())
        })
        .build()
}
