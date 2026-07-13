use std::{
    ffi::OsStr,
    io,
    path::{Path, PathBuf},
};

use thiserror::Error;

mod file_rotate_bak;
pub use file_rotate_bak::*;

#[derive(Debug, Error)]
pub enum FSError {
    // REVISIT: proper source instead of source_display?
    #[error("Failed to manipulate files/directories: caused by '{source_display}' with {paths:?}")]
    IO {
        paths: Vec<PathBuf>,
        source_display: String,
    },
    #[error("No file name for path {path}")]
    NoFileName { path: PathBuf },
}

impl FSError {
    pub fn io(paths: &[PathBuf], err: io::Error) -> Self {
        Self::IO {
            paths: paths.to_vec(),
            source_display: format!("{}", err),
        }
    }
}

trait PathExt {
    fn filename_or_err(&self) -> Result<&OsStr, FSError>;
}

impl PathExt for Path {
    fn filename_or_err(&self) -> Result<&OsStr, FSError> {
        self.file_name().ok_or(FSError::NoFileName {
            path: self.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::core::fs_util::FSError;

    #[test]
    fn test_io_error_to_file_error() {
        let src = PathBuf::from("C:\\TEST\\src");
        let file_error = FSError::io(
            &[src],
            io::Error::new(io::ErrorKind::NotFound, "Test error"),
        );

        println!("{file_error}")
    }
}
