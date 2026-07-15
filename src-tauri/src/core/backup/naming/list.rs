use crate::core::{
    backup::naming::detect_backup_name_format, detect_backup_name_method, get_new_backup_id,
    take_timestamp, BackupName, BackupNameError, BackupNameFormat, BackupNameFormatKind,
};

pub fn create_new_backup_name_t<T>(
    source_name: &str,
    backup_names: &[T],
    memo: Option<&str>,
) -> Result<T, BackupNameError>
where
    T: BackupNameFormat,
{
    let next_index = get_new_backup_id(&backup_names)?;

    let name = T::construct(
        &source_name,
        next_index,
        take_timestamp(),
        memo.map(|s| s.into()),
    );

    Ok(name)
}

/// Suggests auto-detected backup name method (format) for existing backups.
///
/// Returns the latest format if passed `names` are empty.
pub fn suggest_backup_name_format<S>(names: &[S]) -> BackupNameFormatKind
where
    S: AsRef<str>,
{
    let formats = list_detected_backup_name_formats(names);
    let contains_legacy = formats
        .iter()
        .any(|(format, _)| *format == BackupNameFormatKind::Legacy);

    if contains_legacy {
        BackupNameFormatKind::Legacy
    } else {
        BackupNameFormatKind::WithDate
    }
}

pub fn list_detected_backup_name_formats<S>(names: &[S]) -> Vec<(BackupNameFormatKind, &str)>
where
    S: AsRef<str>,
{
    names
        .iter()
        .filter_map(|ch| {
            let name = ch.as_ref();
            let name_method = detect_backup_name_method(name)?;
            Some((name_method, name))
        })
        .collect()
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

/// List backup names in `names` as **detected** BackupName-s.
///
/// They are detected formats because name itself can't fully determine the format.
/// The result may surprise you - for example, if Legacy format has a timestamp memo, it will be interpreted as WithTimestamp
/// by this function.
///
/// For regular situations, use `suggest_backup_name_format` to know which format should be used, and use list_backup_names<T>
/// to perform listing.
/// This function is for debugging, or just an example for `BackupName` use.
pub fn list_backup_names_as_common<S>(names: &[S]) -> Result<Vec<BackupName>, BackupNameError>
where
    S: AsRef<str>,
{
    let rtn = names
        .iter()
        .filter_map(|name| detect_backup_name_format(name.as_ref()))
        .collect();
    Ok(rtn)
}

#[cfg(test)]
mod tests {
    use crate::core::{BackupNameLegacy, BackupNameWithTimestamp};

    use super::*;

    #[test]
    fn test_suggest_backup_name_format() {
        let dir_names = [
            "Save__0001__202407291715",
            "Save__0002__202508291715",
            "Save__0003",
        ];

        let result = suggest_backup_name_format(&dir_names);

        assert_eq!(result, BackupNameFormatKind::Legacy);

        let result = suggest_backup_name_format(&dir_names[0..2]);

        assert_eq!(result, BackupNameFormatKind::WithDate);

        // Should suggest the latest format when empty
        let result = suggest_backup_name_format(&dir_names[0..0]);

        assert_eq!(result, BackupNameFormatKind::WithDate);
    }

    #[test]
    fn test_list_detected_backup_name_formats() {
        let dir_names = [
            "Save__0001__202407291715",
            "Save__0002__202508291715",
            "Save__0003",
        ];

        let result = list_detected_backup_name_formats(&dir_names);

        assert_eq!(result[0], (BackupNameFormatKind::WithDate, dir_names[0]));
        assert_eq!(result[1], (BackupNameFormatKind::WithDate, dir_names[1]));
        assert_eq!(result[2], (BackupNameFormatKind::Legacy, dir_names[2]));
    }

    #[test]
    fn test_list_detected_backup_name_formats_empty() {
        let dir_names: [&str; 0] = [];

        let result = list_detected_backup_name_formats(&dir_names);

        assert!(result.is_empty());
    }

    #[test]
    fn test_list_backup_names() {
        let dir_names = [
            "Save__0001__202407291715",
            "Save__0002__202508291715",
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
}
