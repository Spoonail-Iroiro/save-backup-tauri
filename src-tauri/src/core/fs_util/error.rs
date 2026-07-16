use std::{io, path::PathBuf};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum FSError {
    // REVISIT: proper source instead of source_display?
    #[error("Failed to manipulate files/directories: caused by '{source_display}' with {paths:?}")]
    IO {
        paths: Vec<PathBuf>,
        source_display: String,
    },
    #[error("Failed to trash item: {path:?}")]
    Trash { path: PathBuf, source: trash::Error },
    #[error("Validation failed: {0}")]
    Validation(String),
    #[error("No file name for path {path:?}")]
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

#[cfg(test)]
mod tests {
    use super::*;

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
