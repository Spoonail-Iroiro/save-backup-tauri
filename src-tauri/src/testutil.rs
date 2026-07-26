use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::app::profile::{Profile, ProfileCreateRequest};
use crate::core::{BackupMethod, BackupNameFormatKind};

pub fn simple_profile_factory(name: &str, path_id: &str) -> Profile {
    Profile::new(
        name,
        PathBuf::from(format!("C:\\{path_id}\\src"))
            .try_into()
            .unwrap(),
        PathBuf::from(format!("C:\\{path_id}\\dst")),
        PathBuf::from(format!("C:\\{path_id}\\restore")),
        BackupNameFormatKind::WithTimestamp,
        BackupMethod::All,
    )
}

pub fn fixed_uuid_profile(id: Uuid, name: &str, path_id: &str) -> Profile {
    let mut profile = Profile::new(
        name,
        PathBuf::from(format!("C:\\{path_id}\\src"))
            .try_into()
            .unwrap(),
        PathBuf::from(format!("C:\\{path_id}\\dst")),
        PathBuf::from(format!("C:\\{path_id}\\restore")),
        BackupNameFormatKind::WithTimestamp,
        BackupMethod::All,
    );
    profile.id = id;

    profile
}

pub fn simple_profile_create_request_factory(
    name: &str,
    path_id: &str,
    backup_name_format: BackupNameFormatKind,
    backup_method: BackupMethod,
) -> ProfileCreateRequest {
    ProfileCreateRequest {
        name: name.to_string(),
        source_dir: PathBuf::from(format!("C:\\{path_id}\\src"))
            .try_into()
            .unwrap(),
        backup_root: PathBuf::from(format!("C:\\{path_id}\\dst")),
        restore_dir: PathBuf::from(format!("C:\\{path_id}\\restore")),
        backup_name_format,
        backup_method,
    }
}

pub fn child_names(root: &Path) -> Vec<String> {
    let mut files: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|re| re.unwrap().file_name().to_str().unwrap().to_owned())
        .collect();
    files.sort();

    files
}
