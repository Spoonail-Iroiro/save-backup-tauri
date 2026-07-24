use std::fs::{self};

use anyhow::Context;
use tauri::Manager;
use tracing::{level_filters::LevelFilter, Level};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, Layer};

pub fn setup_log(app: &tauri::App) -> anyhow::Result<()> {
    let log_dir = app
        .path()
        .app_log_dir()
        .context("Couldn't get a log directory during setup")?;
    fs::create_dir_all(&log_dir)
        .context("Couldn't create a log directory. App directory may not be available")?;
    let log_path = log_dir.join("app.log");
    let log_f = std::fs::OpenOptions::new() //
        .write(true)
        .create(true)
        .truncate(true)
        .open(&log_path)
        .with_context(|| format!("Failed to open log file: {}", log_path.display()))?;

    let level_filter = if cfg!(debug_assertions) {
        LevelFilter::from_level(Level::TRACE)
    } else {
        LevelFilter::from_level(Level::WARN)
    };

    let console_layer = tracing_subscriber::fmt::layer() //
        .with_filter(level_filter);
    let file_layer = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(log_f)
        .with_filter(level_filter);

    // FIXME: file log

    tracing_subscriber::registry() //
        .with(console_layer)
        .with(file_layer)
        .init();

    Ok(())
}
