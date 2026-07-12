use std::error::Error;
use std::sync::Mutex;

use anyhow::Context;
use tauri::{Manager, Wry};
use tauri_specta::collect_commands;

use crate::app::commands::*;
use crate::app::log::setup_log;
use crate::app::profile::service::ProfileService;
use crate::app::profile::store::json_profile_store::JsonProfileStore;
use crate::app::profile::store::memory_profile_store::MemoryProfileStore;
use crate::{app::SharedProfileService, dev::mock_profiles};

pub fn collect_tauri_commands() -> tauri_specta::Builder<Wry> {
    tauri_specta::Builder::new().commands(collect_commands![
        get_profile,
        get_profile_summaries,
        get_profile_as_update_request,
        create_profile,
        update_profile,
        select_directory,
        check_create_request,
        update_last_used,
        error_cmd_sample
    ])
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

fn get_json_profile_store(app: &tauri::App) -> anyhow::Result<JsonProfileStore> {
    ensure_app_data_dir(app)?;
    let data_dir = &app
        .path()
        .app_data_dir()
        .context("Failed to get app data directory")?;
    let backup_dir = data_dir.join("profile_bak");

    std::fs::create_dir_all(&backup_dir).with_context(|| {
        format!(
            "Failed to create backup directory for JsonProfileStore: {}",
            &backup_dir.display()
        )
    })?;
    let store = JsonProfileStore {
        path: data_dir.join("profile.json"),
        backup_dir,
    };

    Ok(store)
}

pub fn manage(app: &tauri::App) -> anyhow::Result<SharedProfileService> {
    if cfg!(debug_assertions) {
        // Debug persistence
        let store = MemoryProfileStore::new();
        // let store = get_json_profile_store(app)?;
        let service = ProfileService::new(store);
        Ok(Mutex::new(service))
    } else {
        // Production persistence
        // let store = MemoryProfileStore::new();
        let store = get_json_profile_store(app)?;
        let service = ProfileService::new(store);
        Ok(Mutex::new(service))
    }
}

pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn Error + 'static>> {
    setup_internal(app).inspect_err(|e| {
        eprintln!("{:?}", e);
    })?;

    Ok(())
    // FIXME: returns ordinal error!
}

fn setup_internal(app: &mut tauri::App) -> anyhow::Result<()> {
    app.manage(manage(app)?);

    let log_dir = app
        .path()
        .app_log_dir()
        .context("Couldn't get a log directory during setup")?;
    let config_dir = app.path().app_config_dir().unwrap();
    let data_dir = app.path().app_data_dir().unwrap();

    println!("config {}", config_dir.display());
    println!("log {}", log_dir.display());
    println!("data {}", data_dir.display());

    setup_log(&log_dir);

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

    mock_profiles(3).into_iter().for_each(|p| {
        service.add(&p).unwrap();
    });

    Ok(())
}
