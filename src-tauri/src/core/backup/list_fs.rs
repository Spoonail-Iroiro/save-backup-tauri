use std::path::Path;

use crate::core::{
    fs_util::{get_child_dirnames, FSError},
    list::{self},
    BackupNameFormat,
};

pub fn list_backup_names<T>(backup_root: &Path) -> Result<Vec<T>, FSError>
where
    T: BackupNameFormat,
{
    let names = get_child_dirnames(backup_root)?;
    let rtn = list::list_backup_names::<T, _>(&names);
    Ok(rtn)
}
