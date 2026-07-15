use std::path::Path;

use crate::core::{
    fs_util::{get_child_dirnames, FSError, PathExt},
    list::{self, create_new_backup_name_t},
    BackupNameFormat, BackupNameFormatKind, BackupNameLegacy, BackupNameWithTimestamp,
};

/// Suggests auto-detected backup name method (format) for a backup root.
///
/// Returns the latest format if the root is empty.
pub fn suggest_backup_name_format(backup_root: &Path) -> Result<BackupNameFormatKind, FSError> {
    let names = get_child_dirnames(backup_root)?;
    Ok(list::suggest_backup_name_format(&names))
}

pub fn list_backup_names<T>(backup_root: &Path) -> Result<Vec<T>, FSError>
where
    T: BackupNameFormat,
{
    let names = get_child_dirnames(backup_root)?;
    let rtn = list::list_backup_names::<T, _>(&names);
    Ok(rtn)
}
