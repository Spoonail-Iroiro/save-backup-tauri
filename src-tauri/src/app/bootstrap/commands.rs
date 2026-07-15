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
    core::{list_backup_names, BackupNameFormatKind, BackupNameLegacy, BackupNameWithTimestamp},
};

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

fn log_error<T>(f: impl FnOnce() -> anyhow::Result<T>) -> Result<T, ErrorResponse> {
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
) -> Result<Uuid, ErrorResponse> {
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
) -> Result<(), ErrorResponse> {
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
pub async fn update_last_used(app: tauri::AppHandle, id: Uuid) -> Result<(), ErrorResponse> {
    log_error(|| {
        with_service_profile_mut(&app, |service| {
            let profile = service.get_mut(id).ok_or(anyhow::Error::msg(format!(
                "Tried to update last used timestamp but no such a profile: {id}"
            )))?;

            profile.update_last_used();

            service.save()?;

            Ok(())
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn select_directory(app: tauri::AppHandle) -> Result<Option<PathBuf>, ErrorResponse> {
    log_error(|| select_directory_utf8(app).map_err(Into::into))
}

#[tauri::command]
#[specta::specta]
pub async fn list_backup_names_in_profile(
    app: tauri::AppHandle,
    profile_id: Uuid,
) -> Result<Vec<String>, ErrorResponse> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get(profile_id)
                .ok_or(anyhow!("Failed to list backup names"))?;

            let rtn: Vec<String> = match &profile.name_method {
                BackupNameFormatKind::WithDate => {
                    list_backup_names::<BackupNameWithTimestamp>(&profile.destination_dir)
                        .with_context(|| {
                            format!(
                                "Failed to access directory: {}",
                                &profile.destination_dir.display()
                            )
                        })?
                        .iter()
                        .map(|bname| bname.to_string())
                        .collect()
                }
                BackupNameFormatKind::Legacy => {
                    list_backup_names::<BackupNameLegacy>(&profile.destination_dir)
                        .with_context(|| {
                            format!(
                                "Failed to access directory: {}",
                                &profile.destination_dir.display()
                            )
                        })?
                        .iter()
                        .map(|bname| bname.to_string())
                        .collect()
                }
            };

            Ok(rtn)
        })
    })
}

#[tauri::command]
#[specta::specta]
pub async fn get_new_backup_name(
    app: tauri::AppHandle,
    profile_id: Uuid,
    tag: &str,
) -> Result<(), ErrorResponse> {
    todo!()
}

#[tauri::command]
#[specta::specta]
pub async fn take_backup(
    app: tauri::AppHandle,
    profile_id: Uuid,
    name: &str,
) -> Result<(), ErrorResponse> {
    todo!()
}

#[tauri::command]
#[specta::specta]
pub async fn error_cmd_sample() -> Result<(), ErrorResponse> {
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
