use thiserror::Error;

use crate::app::profile::model::Profile;

pub mod json_profile_store;
pub mod memory_profile_store;

#[derive(Debug, Clone, Error)]
pub enum StoreError {
    #[error("An error occured during store: {0}")]
    CommonError(String),
}

pub trait ProfileStore: Send {
    fn load(&self) -> Result<Vec<Profile>, StoreError>;
    fn save(&mut self, profiles: &[Profile]) -> Result<(), StoreError>;
    fn backup(&self) -> Result<(), StoreError>;
}
