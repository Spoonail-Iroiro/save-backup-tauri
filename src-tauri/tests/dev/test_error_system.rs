use std::fmt::Display;

use serde::Serialize;
use specta::Type;
use tracing::{error, warn};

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

fn log_error<T>(f: impl FnOnce() -> anyhow::Result<T>) -> anyhow::Result<T> {
    f().inspect_err(|e| {
        error!("{:?}", e); //
                           // error!("Backtrace: {:?}", e.backtrace());
    })
}

mod tests {
    use anyhow::Context;
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

    use crate::test_error_system::{basicft::fail_io, submod::use_file_op};

    use super::*;

    fn setup_log() {
        let layer = tracing_subscriber::fmt::layer();

        tracing_subscriber::registry() //
            .with(layer)
            .init();
    }
    #[test]
    fn test_direct_error() {
        setup_log();

        let response: Result<_, ErrorResponse> = log_error(|| {
            println!("Converts internal error to anyhow::Error in-place"); // also for preventing "redundant closure"
            let result = fail_io();
            // result.map_err(Into::into)
            result.context("An error occured during fail_io")
        })
        .map_err(|e| e.into());
        println!("{:?}", response);
    }

    #[test]
    fn test_error_log_context() {
        setup_log();

        let response: Result<_, ErrorResponse> = log_error(|| {
            println!("Running a function that returns anyhow::Result..."); // also for preventing "redundant closure"
            use_file_op()
        })
        .map_err(|e| e.into());
        println!("{:?}", response);
    }

    #[test]
    fn test_anyhow_display() {
        let result = use_file_op();
        match result {
            Err(anyhow_e) => {
                println!("== Normal output ==");
                println!("{}", anyhow_e);
                println!("== Debug output ==");
                println!("{:?}", anyhow_e);
                println!("== Pretty debug output ==");
                println!("{:#?}", anyhow_e);
            }
            Ok(_) => panic!("How can an error test receive Ok!?"),
        }
    }
}

mod submod {
    use std::path::PathBuf;

    use anyhow::Context;

    use crate::test_error_system::basicft::{fail_io, fail_path};

    pub fn use_file_op() -> anyhow::Result<()> {
        let target = PathBuf::from(r"C:\summy\path");
        // let sub_lib_result = fail_path(&target);
        let sub_lib_result = fail_io();
        sub_lib_result
            .with_context(|| format!("Failed to use_file_op with a path {}", target.display()))?;

        Ok(())
    }
}

mod basicft {
    use std::{
        io,
        path::{Path, PathBuf},
    };

    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum SubError {
        #[error("Failed to manipulate path")]
        Path(PathBuf),
        #[error("An error occured during manipulating files/directories")]
        IO(#[source] io::Error),
    }

    pub fn fail_path(path: &Path) -> Result<(), SubError> {
        Err(SubError::Path(PathBuf::from(path)))
    }

    pub fn fail_io() -> Result<(), SubError> {
        Err(SubError::IO(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Already exists",
        )))
    }
}
