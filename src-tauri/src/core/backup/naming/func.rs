use time::{format_description::FormatDescriptionV3, macros::format_description, OffsetDateTime};

/// Operations that need typed backup names
use crate::core::{BackupId, BackupNameError, BackupNameFormat, Timestamp};

const TIMESTAMP_FORMATTER: FormatDescriptionV3<'_> = format_description!(
    version = 3,
    "[year base:calendar][month][day][hour][minute][second]"
);

pub fn take_timestamp() -> Result<Timestamp, BackupNameError> {
    let now = OffsetDateTime::now_local()
        .map_err(|e| BackupNameError::TimestampError(format!("Failed to get time now - {}", e)))?;
    take_timestamp_specified(&now)
}

fn take_timestamp_specified(datetime: &OffsetDateTime) -> Result<Timestamp, BackupNameError> {
    let ts_str = datetime
        .format(&TIMESTAMP_FORMATTER)
        .map_err(|e| BackupNameError::TimestampError(format!("Failed to format time - {}", e)))?;
    ts_str.parse()
}

pub fn create_new_backup_name_t<T>(
    source_name: &str,
    backup_names: &[T],
    memo: Option<&str>,
) -> Result<T, BackupNameError>
where
    T: BackupNameFormat,
{
    let next_index = get_new_backup_id(backup_names)?;

    let name = T::construct(source_name, next_index, take_timestamp()?, memo);

    Ok(name)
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

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    #[test]
    fn test_take_timestamp() {
        take_timestamp().expect("Failed to get a timestamp now");
    }

    #[test]
    fn test_take_timestamp_specified() {
        let ts = take_timestamp_specified(&datetime!(2022-08-03 09:08:07 UTC)).unwrap();
        assert_eq!(ts, "20220803090807".parse().unwrap());

        let ts = take_timestamp_specified(&datetime!(1954-11-17 23:59:59 +09:00)).unwrap();
        assert_eq!(ts, "19541117235959".parse().unwrap());
    }
}
