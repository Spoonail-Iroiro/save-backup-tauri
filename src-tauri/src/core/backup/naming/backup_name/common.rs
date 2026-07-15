use std::{fmt::Display, str::FromStr};

use crate::core::{
    BackupId, BackupNameError, BackupNameLegacy, BackupNameWithTimestamp, NameMethod,
};

pub trait BackupNameLike: Display + FromStr {
    const KIND: NameMethod;
    fn backup_id(&self) -> BackupId;
    fn kind(&self) -> NameMethod {
        Self::KIND
    }
}

/// Backup name unaware of its format
pub enum BackupName {
    Legacy(BackupNameLegacy),
    WithTimestamp(BackupNameWithTimestamp),
}

impl BackupName {
    pub fn kind(&self) -> NameMethod {
        match self {
            BackupName::Legacy(l) => l.kind(),
            BackupName::WithTimestamp(ts) => ts.kind(),
        }
    }

    pub fn backup_id(&self) -> BackupId {
        match self {
            BackupName::Legacy(l) => l.backup_id(),
            BackupName::WithTimestamp(ts) => ts.backup_id(),
        }
    }
}

// BackupName has no implementation of FromStr
// Because in certain cases, there's still ambiguity between backup formats
// External code need to call each format's `parse` based on the context
// (like, detecting the suitable format based on existing backups, or save the format somewhere)

// impl FromStr for BackupName {
//     type Err = BackupNameError;
//     fn from_str(s: &str) -> Result<Self, Self::Err> {
//         if let Ok(bname) = s.parse::<BackupNameWithTimestamp>() {
//             return Ok(BackupName::WithTimestamp(bname));
//         }

//         if let Ok(bname) = s.parse::<BackupNameLegacy>() {
//             return Ok(BackupName::Legacy(bname));
//         }

//         Err(BackupNameError::IncorrectFormat(
//             "Not a backup name".to_string(),
//         ))
//     }
// }
