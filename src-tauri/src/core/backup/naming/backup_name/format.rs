use std::{fmt::Display, str::FromStr};

use crate::core::{BackupId, NameMethod};

pub trait BackupNameFormat: Display + FromStr {
    fn backup_id(&self) -> BackupId;

    fn kind(&self) -> NameMethod;
}
