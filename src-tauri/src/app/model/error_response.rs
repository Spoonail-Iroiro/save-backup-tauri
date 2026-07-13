use std::fmt::Display;

use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Serialize, Type)]
pub struct ErrorResponse {
    // Code to distinguish rust errors in typescript (for example, for additional message for each error)
    kind: String,
    // Error message always displayed to users
    message: String,
}

impl Display for ErrorResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}

pub trait ErrorResponsible {
    fn code(&self) -> String {
        "Error".into()
    }
}

impl<T: Display + ErrorResponsible> From<T> for ErrorResponse {
    fn from(value: T) -> Self {
        Self {
            kind: value.code(),
            message: format!("{}", value),
        }
    }
}

impl ErrorResponsible for anyhow::Error {}
