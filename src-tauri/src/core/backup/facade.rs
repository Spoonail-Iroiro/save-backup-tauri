/// facade functions, a boundary between untyped-outside and typed-inside
///
/// In untyped outside, backup names are str and backup format is represented as enum (BackupNameFormatKind)
/// But for inner core functions, they should become either of validated `impl BackupName` type objects.
/// Here, that conversion will be performed (and shouldn't be located in the other places)
use std::path::Path;

use anyhow::Context;

use crate::core::{
    self,
    fs_util::{self, PathExt},
    list, BackupNameFormat, BackupNameFormatKind, BackupNameLegacy, BackupNameWithTimestamp,
    CombinedError,
};

// Restore from backup, with shelving to "remove" source safely
pub fn restore_with_shelve(
    source: &Path,
    backup_root: &Path,
    backup_name: &str,
    shelve_root: &Path,
    shelve_max: usize,
) -> Result<(), CombinedError> {
    core::shelve(source, shelve_root, shelve_max)?;
    core::fs_util::copy_tree(&backup_root.join(backup_name), source)?;
    Ok(())
}

pub fn take_backup(
    format: BackupNameFormatKind,
    source: &Path,
    backup_root: &Path,
    backup_name: &str,
) -> Result<(), CombinedError> {
    match format {
        BackupNameLegacy::KIND => {
            let backup_name = backup_name.parse::<BackupNameLegacy>()?;
            core::take_backup(source, backup_root, backup_name)
        }
        BackupNameWithTimestamp::KIND => {
            let backup_name = backup_name.parse::<BackupNameWithTimestamp>()?;
            core::take_backup(source, backup_root, backup_name)
        }
    }
}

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
            let existing_backup_names = core::list_backup_names::<BackupNameLegacy>(backup_root)?;
            core::create_new_backup_name_t(&source_name, &existing_backup_names, memo)
                .map(|bname| bname.to_string())
                .context("Failed to create new backup name")
        }
        BackupNameWithTimestamp::KIND => {
            let existing_backup_names =
                core::list_backup_names::<BackupNameWithTimestamp>(backup_root)?;
            core::create_new_backup_name_t(&source_name, &existing_backup_names, memo)
                .map(|bname| bname.to_string())
                .context("Failed to create new backup name")
        }
    }
}

/// Suggests auto-detected backup name method (format) for a backup root.
///
/// Returns the latest format if the root is empty.
pub fn suggest_backup_name_format_kind(
    backup_root: &Path,
) -> Result<BackupNameFormatKind, CombinedError> {
    let names = fs_util::get_child_dirnames(backup_root)?;
    Ok(list::suggest_backup_name_format(&names))
}

pub fn list_backup_names(
    format: BackupNameFormatKind,
    backup_root: &Path,
) -> Result<Vec<String>, CombinedError> {
    let rtn: Vec<String> = match format {
        BackupNameFormatKind::WithDate => {
            core::list_backup_names::<BackupNameWithTimestamp>(backup_root)?
                .iter()
                .map(|bname| bname.to_string())
                .collect()
        }
        BackupNameFormatKind::Legacy => {
            core::list_backup_names::<BackupNameLegacy>(backup_root)? //
                .iter()
                .map(|bname| bname.to_string())
                .collect()
        }
    };

    Ok(rtn)
}
