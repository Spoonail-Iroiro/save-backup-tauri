use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use crate::{
    app::{json_i64_compat, profile::ProfileCreateRequest},
    core::fs_util::SourcePathBuf,
};

use crate::core::{BackupMethod, BackupNameFormatKind};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub source_dir: SourcePathBuf,
    pub backup_root: PathBuf,
    pub restore_dir: PathBuf,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    pub created_at: i64,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    pub last_used_at: i64,
    pub backup_name_format: BackupNameFormatKind, // For legacy backup folder compat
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
        source_dir: SourcePathBuf,
        backup_root: PathBuf,
        restore_dir: PathBuf,
        backup_name_format: BackupNameFormatKind,
        backup_method: BackupMethod,
    ) -> Self {
        let id = Uuid::new_v4();

        Profile {
            id,
            name: name.to_owned(),
            source_dir,
            backup_root,
            restore_dir,
            created_at: get_millisec_now(),
            last_used_at: get_millisec_now(),
            backup_name_format,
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
            backup_root,
            restore_dir,
            backup_name_format,
            backup_method: backup_option,
        } = request;
        self.name = name;
        self.source_dir = source_dir;
        self.backup_root = backup_root;
        self.restore_dir = restore_dir;
        self.backup_name_format = backup_name_format;
        self.backup_method = backup_option;
    }

    pub fn update_last_used(&mut self) {
        self.last_used_at = get_millisec_now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: unittest
    #[test]
    fn test_serialize() {
        let dummy_path = PathBuf::from("C:\\path\\to\\dummy\\dir");
        let profile = Profile::new(
            "New profile",
            dummy_path.clone().try_into().unwrap(), //
            dummy_path.clone(),
            dummy_path.clone(),
            BackupNameFormatKind::WithTimestamp,
            BackupMethod::All,
        );

        println!("{}", serde_json::to_string(&profile).unwrap());
    }
}
