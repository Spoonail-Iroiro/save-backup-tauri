use std::{ffi::OsStr, path::Path};

use crate::core::fs_util::FSError;

pub trait PathExt {
    fn filename_or_err(&self) -> Result<&OsStr, FSError>;
}

impl PathExt for Path {
    fn filename_or_err(&self) -> Result<&OsStr, FSError> {
        self.file_name().ok_or(FSError::NoFileName {
            path: self.to_owned(),
        })
    }
}
