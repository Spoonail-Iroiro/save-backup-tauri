/// Operations that need typed backup names
use crate::core::{
    BackupId, BackupName, BackupNameError, BackupNameFormat, BackupNameFormatKind,
    BackupNameLegacy, BackupNameWithTimestamp, Timestamp,
};

pub fn take_timestamp() -> Timestamp {
    todo!()
}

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
    use super::*;
}
