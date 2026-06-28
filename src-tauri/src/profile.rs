use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Profile {
    id: Uuid,
    name: String,
    source_dir: String, // TODO: proper type
    created_at: i64,
}

impl Profile {
    pub fn new(name: &str) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Why can we at the time before unix epoch?")
            .as_millis() as i64;

        let id = Uuid::new_v4();

        Profile {
            id,
            name: name.to_owned(),
            source_dir: "C:\\dummy\\dir".to_string(),
            created_at: now,
        }
    }
}
