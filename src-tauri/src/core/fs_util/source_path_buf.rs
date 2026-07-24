use std::{
    ffi::OsStr,
    fmt::Display,
    path::{Path, PathBuf},
    str::FromStr,
};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::core::fs_util::FSError;

type Error = FSError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(try_from = "PathBuf")]
pub struct SourcePathBuf(PathBuf);

impl SourcePathBuf {
    pub fn new(path: PathBuf) -> Result<Self, Error> {
        if path.to_str().is_none() {
            return Err(Error::Validation(format!(
                "{} is not an UTF-8 path",
                path.display()
            )));
        }

        Ok(SourcePathBuf(path))
    }

    pub fn get(&self) -> &Path {
        &self.0
    }

    pub fn source_name(&self) -> &str {
        let filename = self.0.file_name();
        match filename {
            Some(filename) => filename.to_str().unwrap(),
            None => "root",
        }
    }

    pub fn source_name_os(&self) -> &OsStr {
        OsStr::new(self.source_name())
    }
}

impl Display for SourcePathBuf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get().display())
    }
}

impl TryFrom<PathBuf> for SourcePathBuf {
    type Error = Error;
    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        SourcePathBuf::new(value)
    }
}

impl FromStr for SourcePathBuf {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        SourcePathBuf::new(PathBuf::from(s))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_source_path_buf_serde() {
        let path_str = r"C:\somepath\to\dir";
        let json = serde_json::to_string(&path_str.parse::<SourcePathBuf>().unwrap()).unwrap();
        assert_eq!(json, r#""C:\\somepath\\to\\dir""#);
        let deserialized: SourcePathBuf = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, SourcePathBuf::new(path_str.into()).unwrap());
    }
}
