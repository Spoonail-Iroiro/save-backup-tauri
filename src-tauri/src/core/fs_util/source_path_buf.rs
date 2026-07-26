use std::{
    borrow::Cow,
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

    /// Returns source name, which is a safe name to use in a backup name
    ///
    /// A source name is basically source filename, but can be different in some cases.
    /// Do not use it to construct a path, since it can be different from the original filename.
    /// To access the original filename, use `get()`
    pub fn source_name(&self) -> Cow<'_, str> {
        let Some(filename) = self.0.file_name() else {
            return Cow::Borrowed("root");
        };

        let filename = filename.to_str().unwrap(); // filename is UTF-8, otherwise this instance doesn't exist

        get_safe_source_name(filename)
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

/// Get a source name, which is safe to use in a backup name, from the original filename.
///
/// Currently it replaces all "__" with "--", and removes a trailing '_', to prevent them
/// from bothering backup names, which uses "__" as its delimiter
fn get_safe_source_name(filename: &str) -> Cow<'_, str> {
    if filename.ends_with("_") || filename.contains("__") {
        let double_replaced = filename.replace("__", "--");
        let end_delim_replaced = double_replaced.trim_end_matches("_");

        Cow::Owned(end_delim_replaced.into())
    } else {
        Cow::Borrowed(filename)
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

    #[test]
    fn test_source_name() {
        let cases = [
            ("C:\\foo\\bar", "bar"),
            ("C:\\", "root"),
            ("C:\\foo\\foo_bar_baf", "foo_bar_baf"),
            ("C:\\foo\\foo__bar", "foo--bar"),
            ("C:\\foo\\foo__bar__baf_____", "foo--bar--baf----"),
        ];

        for (input, expected) in cases {
            let spath = SourcePathBuf::new(PathBuf::from(input))
                .unwrap_or_else(|_| panic!("Failed to create from {}", input));

            assert_eq!(
                spath.source_name(),
                expected,
                "Failed to assert on {}",
                input
            );
        }
    }
}
