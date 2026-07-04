use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::Runtime;
use tauri_plugin_dialog::DialogExt;
use thiserror::Error;

#[derive(Debug, Error, Serialize, Deserialize)]
pub enum FileError {
    #[error("The path cannot be interpret as UTF-8. This app is currently not compatible with non-UTF-8 paths.")]
    PathNotUtf8Error,
    // PlatformError(#[from] tauri_plugin_dialog::Error)
}

pub fn select_directory_utf8<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<Option<PathBuf>, FileError> {
    let Some(path) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    // tauri_plugin_dialog::Error;

    // TODO: map error
    let path = path.into_path().unwrap(); //.map_err(|e| File)
    if path.to_str().is_none() {
        return Err(FileError::PathNotUtf8Error);
    }

    Ok(Some(path))
}
