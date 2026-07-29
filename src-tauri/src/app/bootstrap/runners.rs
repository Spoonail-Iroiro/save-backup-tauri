use std::error::Error;
use std::sync::Mutex;

use anyhow::Context;
use tauri::{Manager, Wry};
use tauri_specta::collect_commands;
use tracing::{debug, error};

use crate::app::{
    bootstrap::setup_log,
    config::ConfigService,
    profile::{
        store::{JsonProfileStore, MemoryProfileStore},
        ProfileService,
    },
};

use super::commands;

pub type SharedProfileService = Mutex<ProfileService>;
pub type SharedConfigService = Mutex<ConfigService>;

pub fn collect_tauri_commands() -> tauri_specta::Builder<Wry> {
    tauri_specta::Builder::new().commands(collect_commands![
        commands::get_profile,
        commands::get_profile_summaries,
        commands::get_profile_as_update_request,
        commands::check_create_request,
        commands::create_profile,
        commands::update_profile,
        commands::update_last_used,
        commands::select_directory,
        commands::list_backup_names,
        commands::check_profile_sanity_for_use,
        commands::create_new_backup_name,
        commands::take_backup,
        commands::restore_from_backup,
        commands::error_cmd_sample,
        commands::suggest_backup_name_format,
        commands::reveal_profile_dir,
        commands::reveal_path,
        commands::delete_profile,
    ])
}

fn ensure_app_config_dir(app: &tauri::App) -> anyhow::Result<()> {
    let config_dir = &app
        .path()
        .app_config_dir()
        .context("Failed to get app config directory")?;
    std::fs::create_dir_all(config_dir).with_context(|| {
        format!(
            "Failed to create app config directory: {}",
            &config_dir.display()
        )
    })?;
    Ok(())
}

fn ensure_app_data_dir(app: &tauri::App) -> anyhow::Result<()> {
    let data_dir = &app
        .path()
        .app_data_dir()
        .context("Failed to get app data directory")?;
    std::fs::create_dir_all(data_dir).with_context(|| {
        format!(
            "Failed to create app data directory: {}",
            &data_dir.display()
        )
    })?;
    Ok(())
}

pub fn setup_config_service(app: &tauri::App) -> anyhow::Result<ConfigService> {
    ensure_app_config_dir(app)?;
    let config_dir = app.path().app_config_dir().unwrap();

    ensure_app_data_dir(app)?;
    let data_dir = app.path().app_data_dir().unwrap();

    let mut service = ConfigService::new(data_dir);
    // FIXME: Load from file
    service.load(config_dir).context("Failed to load config")?;

    Ok(service)
}

fn get_json_profile_store(
    app: &tauri::App,
    config_service: &ConfigService,
) -> anyhow::Result<JsonProfileStore> {
    ensure_app_data_dir(app)?;
    let backup_dir = config_service.profile_backup_dir();

    std::fs::create_dir_all(&backup_dir).with_context(|| {
        format!(
            "Failed to create backup directory for JsonProfileStore: {}",
            &backup_dir.display()
        )
    })?;
    let store = JsonProfileStore {
        path: config_service.profile_path(),
        backup_dir,
    };

    Ok(store)
}

pub fn setup_profile_service(
    app: &tauri::App,
    config_service: &ConfigService,
) -> anyhow::Result<ProfileService> {
    if cfg!(debug_assertions) {
        // Debug persistence
        let store = MemoryProfileStore::new();
        // let store = get_json_profile_store(app, config_service)?;
        let service = ProfileService::new(store);
        Ok(service)
    } else {
        // Production persistence
        // let store = MemoryProfileStore::new();
        let store = get_json_profile_store(app, config_service)?;
        let service = ProfileService::new(store);
        Ok(service)
    }
}

pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn Error + 'static>> {
    // REVISIT: soft fail for log error
    setup_log(app)?;

    setup_internal(app).inspect_err(|e| {
        error!("{:?}", e);
    })?;

    Ok(())
}

fn setup_internal(app: &mut tauri::App) -> anyhow::Result<()> {
    let log_dir = app.path().app_log_dir().unwrap();
    let config_dir = app.path().app_config_dir().unwrap();
    let data_dir = app.path().app_data_dir().unwrap();

    debug!("config {}", config_dir.display());
    debug!("log {}", log_dir.display());
    debug!("data {}", data_dir.display());

    {
        let config_service = setup_config_service(app)?;
        let profile_service = setup_profile_service(app, &config_service)?;

        app.manage::<SharedConfigService>(Mutex::new(config_service));
        app.manage::<SharedProfileService>(Mutex::new(profile_service));
    }

    let state = app.state::<SharedProfileService>();
    let mut service = state
        .lock()
        .map_err(|_| anyhow::anyhow!("Failed to get lock for service during setup"))?;

    service
        .load()
        .context("Failed to load profiles from persistence source during setup")?;

    // Currently takes a backup of profile file succeeded to load
    service
        .backup()
        .context("Failed to take backup of profiles during setup")?;

    #[cfg(debug_assertions)]
    super::dev::setup_dev_data(&mut service).context("Failed to prepare dev data")?;

    Ok(())
}
