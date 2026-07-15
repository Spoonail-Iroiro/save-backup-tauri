use std::path::{Path, PathBuf};

use crate::core::{
    detect_backup_name_method,
    fs_util::{get_child_dirnames, FSError},
    BackupNameFormat, NameMethod,
};

/// Suggests auto-detected backup name method (format) for a backup root.
///
/// Returns the latest format if the root is empty.
pub fn suggest_backup_name_format(backup_root: &Path) -> Result<NameMethod, FSError> {
    let formats = list_backup_names_and_methods(backup_root)?;
    let contains_legacy = formats
        .iter()
        .any(|(format, _)| *format == NameMethod::Legacy);

    if contains_legacy {
        Ok(NameMethod::Legacy)
    } else {
        Ok(NameMethod::WithDate)
    }
}

pub fn list_backup_names<T>(backup_root: &Path) -> Result<Vec<T>, FSError>
where
    T: BackupNameFormat,
{
    let rtn = get_child_dirnames(backup_root)?
        .into_iter()
        .filter_map(|name| name.parse().ok())
        .collect();
    Ok(rtn)
}

// REVISIT: use list_backup_names?
pub fn list_backup_names_str(
    backup_root: &Path,
    name_method: NameMethod,
) -> Result<Vec<String>, FSError> {
    let rtn = list_backup_names_and_methods(backup_root)?
        .into_iter()
        .filter_map(|(method, name)| {
            if method == name_method {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    Ok(rtn)
}

pub fn list_backup_names_and_methods(
    backup_root: &Path,
) -> Result<Vec<(NameMethod, String)>, FSError> {
    let children = get_child_dirnames(backup_root)?;

    let rtn = children
        .into_iter()
        .filter_map(|ch| {
            let name_method = detect_backup_name_method(&ch)?;
            Some((name_method, ch))
        })
        .collect();

    Ok(rtn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_backup_names_str() {
        let root = tempfile::Builder::new().tempdir().unwrap();

        let dir_names = [
            "Save__0001__202407291715",
            "Save__0002__202508291715",
            "Save__0003",
        ];

        dir_names
            .iter()
            .for_each(|name| std::fs::create_dir(root.path().join(name)).unwrap());

        let backup_names_with_ts = list_backup_names_str(root.path(), NameMethod::WithDate)
            .expect("Failed to open directory");

        assert_eq!(backup_names_with_ts, [dir_names[0], dir_names[1]]);

        let backup_names_legacy = list_backup_names_str(root.path(), NameMethod::Legacy).unwrap();

        assert_eq!(backup_names_legacy, [dir_names[2]]);
    }

    #[test]
    fn test_get_backup_names_empty() {
        let root = tempfile::Builder::new().tempdir().unwrap();

        let backup_names_with_ts = list_backup_names_str(root.path(), NameMethod::WithDate)
            .expect("Failed to open directory");

        assert!(backup_names_with_ts.is_empty());

        let backup_names_legacy = list_backup_names_str(root.path(), NameMethod::Legacy).unwrap();

        assert!(backup_names_legacy.is_empty());
    }
}
