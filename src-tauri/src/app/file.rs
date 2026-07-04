use std::{fmt::Display, path::PathBuf};

use serde::{Deserialize, Serialize};
use tauri::Runtime;
use tauri_plugin_dialog::DialogExt;
use thiserror::Error;

use crate::app::error_response::ErrorResponsible;

#[derive(Debug, Error, Serialize)]
pub enum FileError {
    #[error("The path cannot be interpret as UTF-8. This app is currently not compatible with non-UTF-8 paths")]
    PathNotUtf8Error,
    #[error("Couldn't handle path. This app is currently not compatible with current platform")]
    PlatformError,
}

impl ErrorResponsible for FileError {}

pub fn select_directory_utf8<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<Option<PathBuf>, FileError> {
    let Some(path) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };

    let path = path.into_path().map_err(|_| FileError::PlatformError)?;
    if path.to_str().is_none() {
        return Err(FileError::PathNotUtf8Error);
    }

    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use std::ops::Deref;

    use serde_json::Value::{self, Object};

    use crate::app::error_response::ErrorResponse;

    use super::*;

    fn response_error(error: FileError) -> Result<(), ErrorResponse> {
        Err(error.into())
    }

    fn get_kind_and_message_as_response(error: FileError) -> (String, String) {
        let Err(error_response) = response_error(error) else {
            unreachable!("");
        };
        let response_json =
            serde_json::from_str::<Value>(serde_json::to_string(&error_response).unwrap().deref())
                .unwrap();

        let kind = response_json.get("kind").and_then(Value::as_str).unwrap();
        let message = response_json
            .get("message")
            .and_then(Value::as_str)
            .unwrap();

        (kind.into(), message.into())
    }

    #[test]
    fn test_error_responsible() {
        // println!("{}", response_json);
        let (kind, message) = get_kind_and_message_as_response(FileError::PathNotUtf8Error);

        assert_eq!(kind, "Error");
        assert!(!message.is_empty());

        let (kind, message) = get_kind_and_message_as_response(FileError::PlatformError);

        // println!("{message}");
        assert_eq!(kind, "Error");
        assert!(!message.is_empty());
    }
}
