use std::path::PathBuf;

use uuid::Uuid;

use crate::{
    app::profile::{dto::ProfileCreateRequest, model::Profile},
    core::{backup_method::BackupMethod, name_method::NameMethod},
};

pub fn simple_profile_factory(name: &str, path_id: &str) -> Profile {
    Profile::new(
        name,
        PathBuf::from(format!("C:\\{path_id}\\src")),
        PathBuf::from(format!("C:\\{path_id}\\dst")),
        PathBuf::from(format!("C:\\{path_id}\\restore")),
        NameMethod::WithDate,
        BackupMethod::All,
    )
}

pub fn fixed_uuid_profile(id: Uuid, name: &str, path_id: &str) -> Profile {
    let mut profile = Profile::new(
        name,
        PathBuf::from(format!("C:\\{path_id}\\src")),
        PathBuf::from(format!("C:\\{path_id}\\dst")),
        PathBuf::from(format!("C:\\{path_id}\\restore")),
        NameMethod::WithDate,
        BackupMethod::All,
    );
    profile.id = id;

    profile
}

pub fn simple_profile_create_request_factory(
    name: &str,
    path_id: &str,
    name_method: NameMethod,
    backup_method: BackupMethod,
) -> ProfileCreateRequest {
    ProfileCreateRequest {
        name: name.to_string(),
        source_dir: PathBuf::from(format!("C:\\{path_id}\\src")),
        destination_dir: PathBuf::from(format!("C:\\{path_id}\\dst")),
        restore_dir: PathBuf::from(format!("C:\\{path_id}\\restore")),
        name_method,
        backup_method,
    }
}
