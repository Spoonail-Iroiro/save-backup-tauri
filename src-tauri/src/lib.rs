use std::{path::PathBuf, sync::Mutex};

use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::collect_commands;
use uuid::Uuid;

use crate::{
    app::{
        error_response::ErrorResponse,
        file::select_directory_utf8,
        profile::{
            dto::{ProfileCreateRequest, ProfileSummary},
            model::Profile,
            service::ProfileService,
            store::memory_profile_store::MemoryProfileStore,
        },
        required_action::RequiredAction,
        SharedProfileService,
    },
    dev::mock_profiles,
};

mod app;
mod core;
mod dev;

fn with_service_profile_mut<T>(
    app: &tauri::AppHandle,
    f: impl FnOnce(&mut ProfileService) -> T,
) -> T {
    let state = app.state::<SharedProfileService>();
    let mut service = state.lock().unwrap();

    f(&mut service)
}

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
async fn get_profile(app: tauri::AppHandle, id: Uuid) -> Option<Profile> {
    with_service_profile(&app, |service| service.get(id).cloned())
}

#[tauri::command]
#[specta::specta]
async fn get_profile_as_update_request(
    app: tauri::AppHandle,
    id: Uuid,
) -> Option<ProfileCreateRequest> {
    with_service_profile(&app, |service| {
        let profile = service.get(id).cloned()?;
        let req = ProfileCreateRequest {
            name: profile.name,
            source_dir: profile.source_dir,
            destination_dir: profile.destination_dir,
            restore_dir: profile.restore_dir,
            name_method: profile.name_method,
            backup_method: profile.backup_method,
        };
        Some(req)
    })
}

#[tauri::command]
#[specta::specta]
async fn check_create_request(
    app: tauri::AppHandle,
    request: ProfileCreateRequest,
) -> RequiredAction {
    with_service_profile_mut(&app, |service| service.check_create_request(request))
}

#[tauri::command]
#[specta::specta]
async fn create_profile(
    app: tauri::AppHandle,
    request: ProfileCreateRequest,
) -> Result<Uuid, ErrorResponse> {
    with_service_profile_mut(&app, |service| service.create(request).map_err(Into::into))
}

#[tauri::command]
#[specta::specta]
async fn update_profile(
    app: tauri::AppHandle,
    id: Uuid,
    request: ProfileCreateRequest,
) -> Result<(), ErrorResponse> {
    with_service_profile_mut(&app, |service| {
        service.update(id, request).map_err(Into::into)
    })
}

#[tauri::command]
#[specta::specta]
async fn select_directory(app: tauri::AppHandle) -> Result<Option<PathBuf>, ErrorResponse> {
    select_directory_utf8(app).map_err(Into::into)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri_specta::Builder::new().commands(collect_commands![
        get_profile,
        get_profile_summaries,
        get_profile_as_update_request,
        create_profile,
        update_profile,
        select_directory,
        check_create_request
    ]);

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/lib/types/bindings.ts")
        .expect("Exporting type failed");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage({
            if cfg!(debug_assertions) {
                // Debug persistence
                let store = MemoryProfileStore::new();
                Mutex::new(ProfileService::new(store))
            } else {
                // Production persistence
                let store = MemoryProfileStore::new();
                Mutex::new(ProfileService::new(store))
            }
        })
        .setup(|app| {
            let state = app.state::<SharedProfileService>();
            let mut service = state.lock().expect("initial app retrieving never fail");

            mock_profiles(3).into_iter().for_each(|p| {
                service.add(&p).unwrap();
            });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
