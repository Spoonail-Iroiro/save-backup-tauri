use std::{path::PathBuf, sync::Mutex};

use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::collect_commands;
use uuid::Uuid;

use crate::{
    app::{
        error_response::ErrorResponse,
        file::select_directory_utf8,
        profile::{Profile, ProfileSummary},
        profile_service::ProfileService,
        SharedProfileService,
    },
    dev::mock_profiles,
};

mod app;
mod core;
mod dev;

// fn with_service_profile_mut<T>(
//     app: &tauri::AppHandle,
//     f: impl FnOnce(&mut ProfileService) -> T,
// ) -> T {
//     let state = app.state::<SharedProfileService>();
//     let mut service = state.lock().unwrap();

//     f(&mut service)
// }

fn with_service_profile<T>(app: &tauri::AppHandle, f: impl FnOnce(&ProfileService) -> T) -> T {
    let state = app.state::<SharedProfileService>();
    let service = state.lock().unwrap();

    f(&service)
}

// TODO: back to async

#[tauri::command]
#[specta::specta]
async fn get_profile_summaries(app: tauri::AppHandle) -> Vec<ProfileSummary> {
    with_service_profile(&app, |service| service.get_summaries())
}

#[tauri::command]
#[specta::specta]
async fn get_profile(id: Uuid, app: tauri::AppHandle) -> Option<Profile> {
    with_service_profile(&app, |service| service.get(id).cloned())
}

#[tauri::command]
#[specta::specta]
async fn select_directory(app: tauri::AppHandle) -> Result<Option<PathBuf>, ErrorResponse> {
    select_directory_utf8(app).map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
async fn specta_test(app: tauri::AppHandle) -> String {
    with_service_profile(&app, |service| service.get_summaries().len().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri_specta::Builder::new().commands(collect_commands![
        get_profile,
        get_profile_summaries,
        select_directory,
        specta_test
    ]);

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/lib/types/bindings.ts")
        .expect("Exporting type failed");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(ProfileService::new()))
        .setup(|app| {
            let state = app.state::<SharedProfileService>();
            let mut service = state.lock().expect("initial app retrieving never fail");

            mock_profiles(3).into_iter().for_each(|p| {
                service.add(p).unwrap();
            });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
