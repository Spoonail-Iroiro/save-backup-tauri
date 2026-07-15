use crate::core::{
    BackupId, BackupName, BackupNameError, BackupNameFormat, BackupNameFormatKind,
    BackupNameLegacy, BackupNameWithTimestamp, Timestamp,
};

pub fn take_timestamp() -> Timestamp {
    todo!()
}

pub fn get_new_backup_id(
    backup_names: &[impl BackupNameFormat],
) -> Result<BackupId, BackupNameError> {
    let max_id = backup_names
        .iter()
        .map(|bname| bname.backup_id().get())
        .max()
        .unwrap_or(0);

    (max_id + 1).try_into()
}

pub(super) fn detect_backup_name_format(name: &str) -> Option<BackupName> {
    if let Ok(bname) = name.parse::<BackupNameWithTimestamp>() {
        return Some(BackupName::WithTimestamp(bname));
    }

    if let Ok(bname) = name.parse::<BackupNameLegacy>() {
        return Some(BackupName::Legacy(bname));
    }

    None
}

pub fn detect_backup_name_method(name: &str) -> Option<BackupNameFormatKind> {
    let result = detect_backup_name_format(name);
    result.map(|bname| bname.kind())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_detect_backup_name_method() {
        assert_eq!(
            detect_backup_name_method("Save__0001__202407291715"),
            Some(BackupNameFormatKind::WithDate)
        );

        assert_eq!(
            detect_backup_name_method("Save__0123__202407291715__my_memo"),
            Some(BackupNameFormatKind::WithDate)
        );

        assert_eq!(
            detect_backup_name_method("save_my_awesome_game__4080__195408010359"),
            Some(BackupNameFormatKind::WithDate)
        );

        assert_eq!(
            detect_backup_name_method("Save__0123"),
            Some(BackupNameFormatKind::Legacy)
        );

        assert_eq!(
            detect_backup_name_method("Save__0101__my_memo"),
            Some(BackupNameFormatKind::Legacy)
        );

        assert_eq!(detect_backup_name_method("justafile"), None);
        assert_eq!(detect_backup_name_method("Not__backup__202103011929"), None);
    }
}
