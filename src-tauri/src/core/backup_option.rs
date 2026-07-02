use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BackupOption {
    All,
    // For future implementation
    // Pattern {
    //     includes: Vec<String>,
    //     excludes: Vec<String>,
    // },
}
