use std::{
    fmt::Display,
    path::{Path, PathBuf},
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use crate::app::{
    json_i64_compat,
    profile::{ProfileCreateRequest, ProfileServiceError},
};

use crate::core::{BackupMethod, BackupNameFormatKind};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub source_dir: PathBuf,
    pub destination_dir: PathBuf,
    pub restore_dir: PathBuf,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    pub created_at: i64,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    pub last_used_at: i64,
    pub name_method: BackupNameFormatKind, // For legacy backup folder compat
    pub backup_method: BackupMethod,
}

fn get_millisec_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Why can we at the time before unix epoch?")
        .as_millis() as i64
}

impl Profile {
    pub fn new(
        name: &str,
        source_dir: PathBuf,
        destination_dir: PathBuf,
        restore_dir: PathBuf,
        name_method: BackupNameFormatKind,
        backup_method: BackupMethod,
    ) -> Self {
        let id = Uuid::new_v4();

        Profile {
            id,
            name: name.to_owned(),
            source_dir,
            destination_dir,
            restore_dir,
            created_at: get_millisec_now(),
            last_used_at: get_millisec_now(),
            name_method,
            backup_method,
        }
    }

    pub fn new_with_new_id(orig: Profile) -> Self {
        Profile {
            id: Uuid::new_v4(),
            ..orig
        }
    }

    pub fn update(&mut self, request: ProfileCreateRequest) {
        let ProfileCreateRequest {
            name,
            source_dir,
            destination_dir,
            restore_dir,
            name_method,
            backup_method: backup_option,
        } = request;
        self.name = name;
        self.source_dir = source_dir;
        self.destination_dir = destination_dir;
        self.restore_dir = restore_dir;
        self.name_method = name_method;
        self.backup_method = backup_option;
    }

    pub fn update_last_used(&mut self) {
        self.last_used_at = get_millisec_now();
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(try_from = "PathBuf")]
pub struct SourcePathBuf(PathBuf);

impl SourcePathBuf {
    pub fn new(path: PathBuf) -> Result<Self, ProfileServiceError> {
        if path.to_str().is_none() {
            return Err(ProfileServiceError::Validation(format!(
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
}

impl Display for SourcePathBuf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get().display())
    }
}

impl TryFrom<PathBuf> for SourcePathBuf {
    type Error = ProfileServiceError;
    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        SourcePathBuf::new(value)
    }
}

impl FromStr for SourcePathBuf {
    type Err = ProfileServiceError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        SourcePathBuf::new(PathBuf::from(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize() {
        let dummy_path = PathBuf::from("C:\\path\\to\\dummy\\dir");
        let profile = Profile::new(
            "New profile",
            dummy_path.clone(), //
            dummy_path.clone(),
            dummy_path.clone(),
            BackupNameFormatKind::WithDate,
            BackupMethod::All,
        );

        println!("{}", serde_json::to_string(&profile).unwrap());
    }

    #[test]
    fn test_source_path_buf_serde() {
        let path_str = r"C:\somepath\to\dir";
        let json = serde_json::to_string(&path_str.parse::<SourcePathBuf>().unwrap()).unwrap();
        assert_eq!(json, r#""C:\\somepath\\to\\dir""#);
        let deserialized: SourcePathBuf = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, SourcePathBuf::new(path_str.into()).unwrap());
    }
}
