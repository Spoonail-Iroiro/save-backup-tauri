use thiserror::Error;

use crate::core::BackupId;

#[derive(Debug, Error)]
pub enum BackupNameError {
    #[error("Backup id exceeded its limit ({})", BackupId::MAX)]
    ExceedIdLimit,
    #[error("Incorrect format: {0}")]
    IncorrectFormat(String),
    #[error("An error occured during getting timestamp: {0}")]
    TimestampError(String),
}
