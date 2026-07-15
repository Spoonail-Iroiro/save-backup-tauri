use std::{fmt::Display, str::FromStr};

use crate::core::{
    backup::naming::split_into_parts, BackupId, BackupNameError, BackupNameLike, NameMethod,
};

#[derive(Debug, Clone, PartialEq)]
pub struct BackupNameLegacy {
    pub source_name: String,
    pub id: BackupId,
    pub memo: Option<String>,
}

impl BackupNameLike for BackupNameLegacy {
    const KIND: NameMethod = NameMethod::Legacy;
    fn backup_id(&self) -> BackupId {
        self.id
    }
}

impl Display for BackupNameLegacy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.source_name)?;
        write!(f, "__{}", self.id)?;
        if let Some(memo) = &self.memo {
            write!(f, "__{}", memo)?;
        }

        Ok(())
    }
}

impl FromStr for BackupNameLegacy {
    type Err = BackupNameError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts = split_into_parts(s);

        let Some(parts) = parts else {
            return Err(BackupNameError::IncorrectFormat(
                "Failed to split into parts".into(),
            ));
        };

        const PARTS_REQUIRED: usize = 2;

        if parts.len() < PARTS_REQUIRED {
            return Err(BackupNameError::IncorrectFormat(format!(
                "At least {} parts required",
                PARTS_REQUIRED
            )));
        }

        let source_name = parts[0].to_string();
        let id: BackupId = parts[1].parse()?;
        let memo = parts.get(2).map(|v| v.to_string());

        Ok(BackupNameLegacy {
            source_name,
            id,
            memo,
        })
    }
}
