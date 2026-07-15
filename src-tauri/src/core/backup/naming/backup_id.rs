use std::{fmt::Display, str::FromStr};

use crate::core::BackupNameError;

/// A backup id is a unique id within the profile
/// Currently it's a zero-padded, 4-digit number like '0123'
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BackupId(usize);

impl BackupId {
    pub const MAX: usize = 9999;

    pub fn get(&self) -> usize {
        self.0
    }
}

impl TryFrom<usize> for BackupId {
    type Error = BackupNameError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value > BackupId::MAX {
            return Err(BackupNameError::ExceedIdLimit);
        }

        Ok(BackupId(value))
    }
}

impl Display for BackupId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("0-padded 4-digit number")
        // write!(f, )
    }
}

impl FromStr for BackupId {
    type Err = BackupNameError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // REVISIT: We only check usize parsability here
        let id: usize = s.parse().map_err(|_| {
            BackupNameError::IncorrectFormat("Backup id is not uint parsable".to_string())
        })?;
        id.try_into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_backup_id(s: &str) -> bool {
        s.parse::<BackupId>().is_ok()
    }

    #[test]
    fn test_is_backup_id() {
        assert!(is_backup_id("0000"));
        assert!(is_backup_id("0123"));

        assert!(!is_backup_id("ABCD"));
    }
}
