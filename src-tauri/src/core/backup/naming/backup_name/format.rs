use std::{fmt::Display, str::FromStr};

use crate::core::BackupId;

pub trait BackupNameFormat: Display + FromStr {
    fn backup_id(&self) -> BackupId;
}
