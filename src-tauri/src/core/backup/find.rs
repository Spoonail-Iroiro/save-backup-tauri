use std::path::{Path, PathBuf};

use crate::core::{
    detect_backup_name_method,
    fs_util::{get_child_dirnames, FSError},
    NameMethod,
};

pub fn list_backup_names(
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
    fn test_get_backup_names() {
        let root = tempfile::Builder::new().tempdir().unwrap();

        let dir_names = [
            "Save__0001__202407291715",
            "Save__0002__202508291715",
            "Save__0003",
        ];

        dir_names
            .iter()
            .for_each(|name| std::fs::create_dir(root.path().join(name)).unwrap());

        let backup_names_with_ts =
            list_backup_names(root.path(), NameMethod::WithDate).expect("Failed to open directory");

        assert_eq!(backup_names_with_ts, [dir_names[0], dir_names[1]]);

        let backup_names_legacy = list_backup_names(root.path(), NameMethod::Legacy).unwrap();

        assert_eq!(backup_names_legacy, [dir_names[2]]);
    }
}
