use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use crate::{
    app::{json_i64_compat, profile::Profile},
    core::backup_option::BackupOption,
};

#[derive(Debug, Clone, Serialize, Type)]
pub struct ProfileSummary {
    id: Uuid,
    name: String,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    created_at: i64,
}

impl From<&Profile> for ProfileSummary {
    fn from(value: &Profile) -> Self {
        ProfileSummary {
            id: value.id,
            name: value.name.clone(),
            created_at: value.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProfileCreateRequest {
    pub name: String,
    pub source_dir: PathBuf,
    pub backup_option: BackupOption,
}

impl From<ProfileCreateRequest> for Profile {
    fn from(value: ProfileCreateRequest) -> Self {
        Profile::new(&value.name, value.source_dir)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProfileUpdateRequest {
    pub id: Uuid,
    pub name: String,
    pub source_dir: PathBuf,
}

fn apply_update(profile: &mut Profile, request: ProfileUpdateRequest) {
    profile.name = request.name;
    profile.source_dir = request.source_dir;
}
