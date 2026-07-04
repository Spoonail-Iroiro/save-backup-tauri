use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use crate::{app::json_i64_compat, core::backup_option::BackupOption};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub source_dir: PathBuf,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    pub created_at: i64,
    pub backup_option: BackupOption,
}

impl Profile {
    pub fn new(name: &str, source_dir: PathBuf) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Why can we at the time before unix epoch?")
            .as_millis() as i64;

        let id = Uuid::new_v4();

        Profile {
            id,
            name: name.to_owned(),
            source_dir,
            created_at: now,
            backup_option: BackupOption::All,
        }
    }

    pub fn new_with_new_id(orig: Profile) -> Self {
        Profile {
            id: Uuid::new_v4(),
            ..orig
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
pub struct ProfileSummary {
    id: Uuid,
    name: String,
}

impl From<&Profile> for ProfileSummary {
    fn from(value: &Profile) -> Self {
        ProfileSummary {
            id: value.id,
            name: value.name.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize() {
        let dummy_path = PathBuf::from("C:\\path\\to\\dummy\\dir");
        let profile = Profile::new("New profile", dummy_path);

        println!("{}", serde_json::to_string(&profile).unwrap());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProfileCreateRequest {
    pub name: String,
    pub source_dir: PathBuf,
    pub backup_option: BackupOption,
}
