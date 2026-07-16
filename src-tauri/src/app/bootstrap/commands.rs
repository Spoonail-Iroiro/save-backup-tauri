use std::path::PathBuf;

use anyhow::{anyhow, Context};
use tauri::Manager;
use tracing::{error, warn};
use uuid::Uuid;

use crate::{
    app::{
        profile::{Profile, ProfileCreateRequest, ProfileService, ProfileSummary},
        util::select_directory_utf8,
        ErrorResponse, RequiredAction, SharedProfileService,
    },
    core::facade,
};

type AppResult<T> = Result<T, ErrorResponse>;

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

fn log_error<T>(f: impl FnOnce() -> anyhow::Result<T>) -> AppResult<T> {
    f().inspect_err(|e| {
        error!("An error occured during executing an command:\n{:?}", e); //
    })
    .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn get_profile_summaries(app: tauri::AppHandle) -> Vec<ProfileSummary> {
    with_service_profile(&app, |service| service.get_summaries())
}

#[tauri::command]
#[specta::specta]
pub async fn get_profile(app: tauri::AppHandle, id: Uuid) -> Option<Profile> {
    with_service_profile(&app, |service| service.get(id).cloned())
}

#[tauri::command]
#[specta::specta]
pub async fn get_profile_as_update_request(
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
pub async fn check_create_request(
    app: tauri::AppHandle,
    request: ProfileCreateRequest,
) -> RequiredAction {
    with_service_profile_mut(&app, |service| service.check_create_request(request))
}

#[tauri::command]
#[specta::specta]
pub async fn create_profile(
    app: tauri::AppHandle,
    request: ProfileCreateRequest,
) -> AppResult<Uuid> {
    log_error(|| {
        with_service_profile_mut(&app, |service| {
            let create_result = service.create(request)?; //
            service.save()?;
            Ok(create_result)
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn update_profile(
    app: tauri::AppHandle,
    id: Uuid,
    request: ProfileCreateRequest,
) -> AppResult<()> {
    log_error(|| {
        with_service_profile_mut(&app, |service| {
            service.update(id, request)?;
            service.save()?;
            Ok(())
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn update_last_used(app: tauri::AppHandle, id: Uuid) -> AppResult<()> {
    log_error(|| {
        with_service_profile_mut(&app, |service| {
            let profile = service
                .get_mut_or_err(id)
                .context("Failed to update last used timestamp")?;
            profile.update_last_used();

            service.save()?;

            Ok(())
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn select_directory(app: tauri::AppHandle) -> AppResult<Option<PathBuf>> {
    log_error(|| select_directory_utf8(app).map_err(Into::into))
}

#[tauri::command]
#[specta::specta]
pub async fn list_backup_names(app: tauri::AppHandle, profile_id: Uuid) -> AppResult<Vec<String>> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get_or_err(profile_id)
                .context("Failed to list backup names")?;
            facade::list_backup_names(profile.name_method, &profile.destination_dir)
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn create_new_backup_name(
    app: tauri::AppHandle,
    profile_id: Uuid,
    memo: Option<&str>,
) -> AppResult<String> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get_or_err(profile_id)
                .context("Failed to get new backup names")?;

            facade::create_new_backup_name(
                profile.name_method,
                &profile.source_dir,
                &profile.destination_dir,
                memo,
            )
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn take_backup(app: tauri::AppHandle, profile_id: Uuid, name: &str) -> AppResult<()> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get(profile_id)
                .ok_or(anyhow!("Failed to take a backup due to missing profile id"))?;

            facade::take_backup(
                profile.name_method,
                &profile.source_dir,
                &profile.destination_dir,
                name,
            )
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn error_cmd_sample() -> AppResult<()> {
    log_error(|| {
        warn!("Testing command error...");
        error_test::error_cmd_internal()
    })
}

mod error_test {
    pub fn error_cmd_internal() -> anyhow::Result<()> {
        Err(anyhow::Error::msg("Test error").context("Test context")) //
    }
}
