#[cfg(debug_assertions)]
use specta_typescript::Typescript;

use crate::app::bootstrap::{self, collect_tauri_commands};
mod app;
mod core;
mod dev;

#[cfg(test)]
mod testutil;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = collect_tauri_commands();

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/lib/types/bindings.ts")
        .expect("Exporting type failed");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // .manage(bootstrap::manage()) // Manage will be performed in setup
        .setup(bootstrap::setup)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
