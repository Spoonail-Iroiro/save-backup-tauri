use std::str::FromStr;

use crate::core::{backup::naming::split_into_parts, BackupId, BackupNameError};

pub struct BackupNameLegacy {
    pub source_name: String,
    pub id: BackupId,
    pub memo: Option<String>,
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
