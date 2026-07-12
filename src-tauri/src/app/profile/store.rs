use thiserror::Error;

use crate::app::profile::model::Profile;

pub mod json_profile_store;
pub mod memory_profile_store;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("An error occured during loading store")]
    Load(#[source] anyhow::Error),
    #[error("An error occured during saving store")]
    Save(#[source] anyhow::Error),
    #[error("An error occured during taking store backup")]
    Backup(#[source] anyhow::Error),
}

pub trait ProfileStore: Send {
    fn load(&self) -> Result<Vec<Profile>, StoreError>;
    fn save(&mut self, profiles: &[Profile]) -> Result<(), StoreError>;
    fn backup(&self) -> Result<(), StoreError>;
}
