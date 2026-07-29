use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::model::Profile;
use crate::app::json_i64_compat;
use crate::core::fs_util::SourcePathBuf;
use crate::core::{BackupMethod, BackupNameFormatKind};

#[derive(Debug, Clone, Serialize, Type)]
pub struct ProfileSummary {
    id: Uuid,
    name: String,
    source_dir: SourcePathBuf,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    created_at: i64,
    #[serde(with = "json_i64_compat")]
    #[specta(type = String)]
    last_used_at: i64,
}

impl From<&Profile> for ProfileSummary {
    fn from(value: &Profile) -> Self {
        ProfileSummary {
            id: value.id,
            name: value.name.clone(),
            source_dir: value.source_dir.clone(),
            created_at: value.created_at,
            last_used_at: value.last_used_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProfileCreateRequest {
    pub name: String,
    pub source_dir: SourcePathBuf, // REVISIT: validate in commands, to show validation errors to users?
    pub backup_root: PathBuf,
    pub restore_dir: PathBuf,
    pub backup_name_format: BackupNameFormatKind,
    pub backup_method: BackupMethod,
}

impl From<ProfileCreateRequest> for Profile {
    fn from(value: ProfileCreateRequest) -> Self {
        Profile::new(
            &value.name,
            value.source_dir,
            value.backup_root,
            value.restore_dir,
            value.backup_name_format,
            value.backup_method,
        )
    }
}

impl From<Profile> for ProfileCreateRequest {
    fn from(profile: Profile) -> Self {
        Self {
            name: profile.name,
            source_dir: profile.source_dir,
            backup_root: profile.backup_root,
            restore_dir: profile.restore_dir,
            backup_name_format: profile.backup_name_format,
            backup_method: profile.backup_method,
        }
    }
}

// #[derive(Debug, Clone, Serialize, Deserialize, Type)]
// pub struct ProfileUpdateRequest {
//     pub name: String,
//     pub source_dir: PathBuf,
// }

// fn apply_update(profile: &mut Profile, request: ProfileUpdateRequest) {
//     profile.name = request.name;
//     profile.source_dir = request.source_dir;
// }
