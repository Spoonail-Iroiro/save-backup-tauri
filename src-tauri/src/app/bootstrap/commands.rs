use std::path::{Path, PathBuf};

use anyhow::Context;
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;
use tracing::{error, instrument, warn};
use uuid::Uuid;

use crate::{
    app::{
        bootstrap::SharedConfigService,
        consts,
        profile::{
            self, check_sanity_for_use, Profile, ProfileCreateRequest, ProfileService,
            ProfileSummary,
        },
        util::select_directory_utf8,
        ErrorResponse, RequiredAction, SharedProfileService,
    },
    core::{facade, BackupNameFormatKind},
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
#[instrument(skip(app))]
pub async fn get_profile_summaries(app: tauri::AppHandle) -> Vec<ProfileSummary> {
    with_service_profile(&app, |service| service.get_summaries())
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn get_profile(app: tauri::AppHandle, id: Uuid) -> Option<Profile> {
    with_service_profile(&app, |service| service.get(id).cloned())
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn get_profile_as_update_request(
    app: tauri::AppHandle,
    id: Uuid,
) -> Option<ProfileCreateRequest> {
    with_service_profile(&app, |service| {
        let profile = service.get(id).cloned()?;
        Some(profile.into())
    })
}

#[tauri::command]
#[specta::specta]
pub async fn check_create_request(request: ProfileCreateRequest) -> RequiredAction {
    profile::check_create_request(request)
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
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
#[instrument(skip(app))]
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
#[instrument(skip(app))]
pub async fn delete_profile(app: tauri::AppHandle, id: Uuid) -> AppResult<()> {
    log_error(|| {
        with_service_profile_mut(&app, |service| {
            service
                .delete(id)
                .context("An error occured during deleting profile")?;
            service.save()?;
            Ok(())
        })
    })
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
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
#[instrument(skip(app))]
pub async fn select_directory(app: tauri::AppHandle) -> AppResult<Option<PathBuf>> {
    log_error(|| select_directory_utf8(app).map_err(Into::into))
}

#[tauri::command]
#[specta::specta]
#[instrument]
pub async fn suggest_backup_name_format(backup_root: &Path) -> AppResult<BackupNameFormatKind> {
    log_error(|| facade::suggest_backup_name_format_kind(backup_root))
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn check_profile_sanity_for_use(
    app: tauri::AppHandle,
    profile_id: Uuid,
) -> AppResult<RequiredAction> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get_or_err(profile_id)
                .context("Failed to get profile")?;

            Ok(check_sanity_for_use(profile))
        })
    })
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn list_backup_names(app: tauri::AppHandle, profile_id: Uuid) -> AppResult<Vec<String>> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get_or_err(profile_id)
                .context("Failed to list backup names")?;
            facade::list_backup_names(profile.backup_name_format, &profile.backup_root)
        })
    })
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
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
                profile.backup_name_format,
                &profile.source_dir,
                &profile.backup_root,
                memo,
            )
        })
    })
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn take_backup(
    app: tauri::AppHandle,
    profile_id: Uuid,
    backup_name: &str,
) -> AppResult<()> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get_or_err(profile_id)
                .context("Failed to take a backup")?;

            facade::take_backup(
                profile.backup_name_format,
                profile.source_dir.get(),
                &profile.backup_root,
                backup_name,
            )
        })
    })
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn restore_from_backup(
    app: tauri::AppHandle,
    profile_id: Uuid,
    backup_name: &str,
) -> AppResult<()> {
    log_error(|| {
        with_service_profile(&app, |service| {
            let profile = service
                .get_or_err(profile_id)
                .context("Failed to restore from backup")?;

            facade::restore_with_shelve(
                &profile.source_dir,
                &profile.backup_root,
                backup_name,
                &profile.restore_dir,
                consts::SHELVE_MAX,
            )
        })
    })
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn reveal_profile_dir(app: tauri::AppHandle) -> AppResult<()> {
    log_error(|| {
        let state = app.state::<SharedConfigService>();
        let config_service = state.lock().unwrap();

        app.opener()
            .reveal_item_in_dir(config_service.profile_path())
            .context("Failed to reveal profile directory")
    })
}

#[tauri::command]
#[specta::specta]
#[instrument(skip(app))]
pub async fn reveal_path(app: tauri::AppHandle, path: PathBuf) -> AppResult<()> {
    log_error(|| {
        app.opener()
            .reveal_item_in_dir(&path)
            .with_context(|| format!("Failed to reveal path: {}", &path.display()))
    })
}

#[tauri::command]
#[specta::specta]
#[instrument]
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
