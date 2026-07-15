/// interface functions
/// interface-ish features:
///   - type-erased: Receives backup formats as enum (BackupNameFormatKind) and returns backup names as String.
///     - Necessary validations are closed inside
use std::path::Path;

use crate::core::{
    fs_util::{get_child_dirnames, FSError, PathExt},
    list::{self, create_new_backup_name_t},
    list_backup_names, BackupNameFormat, BackupNameFormatKind, BackupNameLegacy,
    BackupNameWithTimestamp, CombinedError,
};

pub fn create_new_backup_name(
    format: BackupNameFormatKind,
    source: &Path,
    backup_root: &Path,
    memo: Option<&str>,
) -> Result<String, CombinedError> {
    // TODO: Guarantee source always UTF-8 filename?
    let source_name = source.filename_or_err()?.to_string_lossy();

    match format {
        BackupNameLegacy::KIND => {
            let existing_backup_names = list_backup_names::<BackupNameLegacy>(backup_root)?;
            create_new_backup_name_t(&source_name, &existing_backup_names, memo)
                .map(|bname| bname.to_string())
                .map_err(|e| e.into())
        }
        BackupNameWithTimestamp::KIND => {
            let existing_backup_names = list_backup_names::<BackupNameWithTimestamp>(backup_root)?;
            create_new_backup_name_t(&source_name, &existing_backup_names, memo)
                .map(|bname| bname.to_string())
                .map_err(|e| e.into())
        }
    }
}
