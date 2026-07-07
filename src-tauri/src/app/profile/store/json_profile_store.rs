use std::{fmt::Display, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::app::profile::{
    model::Profile,
    store::{ProfileStore, StoreError},
};

pub struct JsonProfileStore {
    path: PathBuf,
    backup_dir: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
struct ProfileJson {
    profiles: Vec<Profile>,
}

impl From<serde_json::Error> for StoreError {
    fn from(value: serde_json::Error) -> Self {
        Self::CommonError(format!("{}", value))
    }
}

impl From<std::io::Error> for StoreError {
    fn from(value: std::io::Error) -> Self {
        Self::CommonError(format!("{}", value))
    }
    // fn from(value: serde_json::Error) -> Self {
    //     Self::CommonError(format!("{}", value))
    // }
}

impl ProfileStore for JsonProfileStore {
    fn save(&mut self, profiles: &[Profile]) -> Result<(), StoreError> {
        let json = ProfileJson {
            profiles: profiles.to_vec(),
        };

        let json = serde_json::to_string(&json)?;
        std::fs::write(&self.path, json)?;

        Ok(())
    }

    fn load(&self) -> Result<Vec<Profile>, StoreError> {
        if !self.path.is_file() {
            return Ok(vec![]);
        }

        let json = std::fs::read_to_string(&self.path)?;
        let json: ProfileJson = serde_json::from_str(&json)?;

        Ok(json.profiles)
    }

    fn backup(&self) -> Result<(), StoreError> {
        todo!("Rotated backup for profile json")
    }
}
