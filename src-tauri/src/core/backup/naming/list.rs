/// Entrance functions to obtain typed backup names (impl BackupNameFormat)
///
/// Typed backup names are done validated and recognized for the format.
/// Also, some functions may accept only typed backup names, so you might need to
/// convert your names (like directory names under backup root) with these functions first.
use crate::core::{
    BackupName, BackupNameFormat, BackupNameFormatKind, BackupNameLegacy, BackupNameWithTimestamp,
};

/// Suggests auto-detected backup name method (format) for existing backups.
///
/// Returns the latest format if passed `backup_names` are empty.
pub fn suggest_backup_name_format<S>(names: &[S]) -> BackupNameFormatKind
where
    S: AsRef<str>,
{
    let bnames = list_detected_backup_names(names);
    let contains_legacy = bnames
        .iter()
        .any(|bname| bname.kind() == BackupNameFormatKind::Legacy);

    if contains_legacy {
        BackupNameFormatKind::Legacy
    } else {
        BackupNameFormatKind::WithTimestamp
    }
}

pub fn list_backup_names<T, S>(names: &[S]) -> Vec<T>
where
    T: BackupNameFormat,
    S: AsRef<str>,
{
    names
        .iter()
        .filter_map(|name| name.as_ref().parse().ok())
        .collect()
}

pub fn list_detected_backup_names<S>(names: &[S]) -> Vec<BackupName>
where
    S: AsRef<str>,
{
    names
        .iter()
        .filter_map(|name| detect_backup_name(name.as_ref()))
        .collect()
}

pub fn detect_backup_name(name: &str) -> Option<BackupName> {
    if let Ok(bname) = name.parse::<BackupNameWithTimestamp>() {
        return Some(BackupName::WithTimestamp(bname));
    }

    if let Ok(bname) = name.parse::<BackupNameLegacy>() {
        return Some(BackupName::Legacy(bname));
    }

    None
}

#[cfg(test)]
mod tests {
    use crate::core::{BackupNameLegacy, BackupNameWithTimestamp};

    use super::*;

    #[test]
    fn test_suggest_backup_name_format() {
        let dir_names = [
            "Save__0001__20240729171530",
            "Save__0002__20250829171530",
            "Save__0003",
        ];

        let result = suggest_backup_name_format(&dir_names);

        assert_eq!(result, BackupNameFormatKind::Legacy);

        let result = suggest_backup_name_format(&dir_names[0..2]);

        assert_eq!(result, BackupNameFormatKind::WithTimestamp);

        // Should suggest the latest format when empty
        let result = suggest_backup_name_format(&dir_names[0..0]);

        assert_eq!(result, BackupNameFormatKind::WithTimestamp);
    }

    #[test]
    fn test_list_detected_backup_names() {
        let dir_names = [
            "Save__0001__20240729171530",
            "Save__0002__20250829171530",
            "Save__0003",
        ];
        let backup_names = list_detected_backup_names(&dir_names);

        assert_eq!(
            backup_names,
            [
                BackupName::WithTimestamp(dir_names[0].parse().unwrap()),
                BackupName::WithTimestamp(dir_names[1].parse().unwrap()),
                BackupName::Legacy(dir_names[2].parse().unwrap()),
            ]
        )
    }

    #[test]
    fn test_list_detected_backup_names_empty() {
        let dir_names: [&str; 0] = [];

        let result = list_detected_backup_names(&dir_names);

        assert!(result.is_empty());
    }

    #[test]
    fn test_list_backup_names() {
        let dir_names = [
            "Save__0001__20240729171530",
            "Save__0002__20250829171530",
            "Save__0003",
        ];

        let backup_names_with_ts: Vec<BackupNameWithTimestamp> = list_backup_names(&dir_names);

        assert_eq!(
            backup_names_with_ts,
            [dir_names[0].parse().unwrap(), dir_names[1].parse().unwrap()]
        );

        let backup_names_legacy: Vec<BackupNameLegacy> = list_backup_names(&dir_names);
        // WithTimestamp format also can be parsed as Legacy format, so all of the three are included here
        assert_eq!(
            backup_names_legacy,
            [
                dir_names[0].parse().unwrap(),
                dir_names[1].parse().unwrap(),
                dir_names[2].parse().unwrap()
            ]
        );
    }

    #[test]
    fn test_list_backup_names_empty() {
        let dir_names: [&str; 0] = [];

        let backup_names_with_ts: Vec<BackupNameWithTimestamp> = list_backup_names(&dir_names);

        assert!(backup_names_with_ts.is_empty());

        let backup_names_legacy: Vec<BackupNameLegacy> = list_backup_names(&dir_names);

        assert!(backup_names_legacy.is_empty());
    }

    // Helper function to test detect_backup_name for the only kind
    fn detect_backup_name_format_kind(name: &str) -> Option<BackupNameFormatKind> {
        let result = detect_backup_name(name);
        result.map(|bname| bname.kind())
    }

    // TODO: more comprehensive test for detect_backup_name?
    #[test]
    fn test_detect_backup_name() {
        assert_eq!(
            detect_backup_name_format_kind("Save__0001__20240729171530"),
            Some(BackupNameFormatKind::WithTimestamp)
        );

        assert_eq!(
            detect_backup_name_format_kind("Save__0123__20240729171530__my_memo"),
            Some(BackupNameFormatKind::WithTimestamp)
        );

        assert_eq!(
            detect_backup_name_format_kind("save_my_awesome_game__4080__19540801035959"),
            Some(BackupNameFormatKind::WithTimestamp)
        );

        assert_eq!(
            detect_backup_name_format_kind("Save__0123"),
            Some(BackupNameFormatKind::Legacy)
        );

        assert_eq!(
            detect_backup_name_format_kind("Save__0101__my_memo"),
            Some(BackupNameFormatKind::Legacy)
        );

        assert_eq!(detect_backup_name_format_kind("justafile"), None);
        assert_eq!(
            detect_backup_name_format_kind("Not__backup__20210301192914"),
            None
        );
    }
}
