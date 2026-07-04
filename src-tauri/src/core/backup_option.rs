use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Serialize, Deserialize, Clone, Type)]
pub enum BackupOption {
    All,
    // For future implementation
    // Pattern {
    //     includes: Vec<String>,
    //     excludes: Vec<String>,
    // },
}
