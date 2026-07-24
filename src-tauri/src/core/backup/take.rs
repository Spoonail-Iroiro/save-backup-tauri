use std::path::Path;

use crate::core::{fs_util::copy_tree, BackupNameFormat, CombinedError};

pub fn take_backup(
    source: &Path,
    backup_root: &Path,
    backup_name: impl BackupNameFormat,
) -> Result<(), CombinedError> {
    copy_tree(source, &backup_root.join(backup_name.to_string()))?;
    Ok(())
}
