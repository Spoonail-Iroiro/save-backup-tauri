use std::path::Path;

use crate::core::{
    fs_util::{get_child_dirnames, FSError},
    list, BackupNameLike, NameMethod,
};

/// Suggests auto-detected backup name method (format) for a backup root.
///
/// Returns the latest format if the root is empty.
pub fn suggest_backup_name_format(backup_root: &Path) -> Result<NameMethod, FSError> {
    let names = get_child_dirnames(backup_root)?;
    Ok(list::suggest_backup_name_format(&names))
}

pub fn list_backup_names<T>(backup_root: &Path) -> Result<Vec<T>, FSError>
where
    T: BackupNameLike,
{
    let names = get_child_dirnames(backup_root)?;
    let rtn = list::list_backup_names::<T, _>(&names);
    Ok(rtn)
}
