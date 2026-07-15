use std::path::Path;

use crate::core::{
    fs_util::PathExt, get_new_backup_id, list_backup_names, BackupNameFormat, BackupNameFormatKind,
    BackupNameLegacy, BackupNameWithTimestamp, CombinedError, Timestamp,
};

pub fn take_backup(
    source: &Path,
    backup_root: &Path,
    backup_name: impl BackupNameFormat,
) -> Result<(), CombinedError> {
    todo!()
}
