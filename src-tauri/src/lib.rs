use std::{path::PathBuf, sync::Mutex};

use tauri::{Manager, Runtime};
use uuid::Uuid;

use crate::{
    app::{
        error_response::ErrorResponse,
        file::{select_directory_utf8, FileError},
        profile::{Profile, ProfileSummary},
        profile_service::ProfileService,
        SharedProfileService,
    },
    dev::mock_profiles,
};

mod app;
mod core;
mod dev;

fn with_service_profile_mut<R: Runtime, T>(
    app: &tauri::AppHandle<R>,
    f: impl FnOnce(&mut ProfileService) -> T,
) -> T {
    let state = app.state::<SharedProfileService>();
    let mut service = state.lock().unwrap();

    f(&mut service)
}

fn with_service_profile<R: Runtime, T>(
    app: &tauri::AppHandle<R>,
    f: impl FnOnce(&ProfileService) -> T,
) -> T {
    let state = app.state::<SharedProfileService>();
    let service = state.lock().unwrap();

    f(&service)
}

#[tauri::command]
async fn get_profile_summaries<R: Runtime>(app: tauri::AppHandle<R>) -> Vec<ProfileSummary> {
    with_service_profile(&app, |service| service.get_summaries())
}

#[tauri::command]
async fn get_profile<R: Runtime>(id: Uuid, app: tauri::AppHandle<R>) -> Option<Profile> {
    with_service_profile(&app, |service| service.get(id).cloned())
}

#[tauri::command]
async fn select_directory<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<Option<PathBuf>, ErrorResponse> {
    select_directory_utf8(app).map_err(Into::into)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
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
        .invoke_handler(tauri::generate_handler![
            get_profile_summaries,
            get_profile,
            select_directory
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
