use std::{fmt::Display, str::FromStr};

use crate::core::{
    backup::naming::split_into_parts, BackupId, BackupNameError, BackupNameFormat,
    BackupNameFormatKind,
};

#[derive(Debug, Clone, PartialEq)]
pub struct BackupNameLegacy {
    pub source_name: String,
    pub id: BackupId,
    pub memo: Option<String>,
}

impl BackupNameFormat for BackupNameLegacy {
    const KIND: BackupNameFormatKind = BackupNameFormatKind::Legacy;

    fn backup_id(&self) -> BackupId {
        self.id
    }

    fn construct(
        source_name: &str,
        backup_id: BackupId,
        _timestamp: crate::core::Timestamp,
        memo: Option<&str>,
    ) -> Self {
        Self {
            source_name: source_name.to_string(),
            id: backup_id,
            memo: memo.map(|s| s.to_string()),
        }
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
        let parts = split_into_parts(s, 3);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_roundtrip() {
        let inputs = [
            ("Save__0001",),
            ("Save__0001__20240729171530",),
            ("Save__0001__memo",),
            ("Save__0001__some__memo__foo",),
        ];

        for (name,) in inputs {
            let bname: BackupNameLegacy = name.parse().unwrap();
            assert_eq!(bname.to_string(), name, "roundtrip failed on {}", name);
        }
    }
}
