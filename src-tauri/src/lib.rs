mod app;
mod core;
mod dev;

#[cfg(test)]
mod testutil;

use crate::app::bootstrap;

#[cfg(debug_assertions)]
use specta_typescript::Typescript;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = bootstrap::collect_tauri_commands();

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
