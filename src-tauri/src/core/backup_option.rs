use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, PartialEq, Serialize, Deserialize, Clone, Type)]
#[serde(tag = "method")]
pub enum BackupOption {
    All,
    // For future implementation
    Pattern {
        includes: Vec<String>,
        excludes: Vec<String>,
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn test_serialize_all() {
        let target = BackupOption::All;
        let value = serde_json::to_value(target).unwrap();

        assert_eq!(
            value,
            json!(
                {
                    "method": "All"
                }
            )
        )
    }

    #[test]
    fn test_serialize_pattern() {
        let target = BackupOption::Pattern {
            includes: vec!["inc1".to_string()],
            excludes: vec!["exc1".to_string()],
        };
        let value = serde_json::to_value(target).unwrap();

        assert_eq!(
            value,
            json!(
                {
                    "method": "Pattern",
                    "includes": ["inc1"],
                    "excludes": ["exc1"]
                }
            )
        )
    }
}
