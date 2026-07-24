use crate::app::profile::Profile;
use thiserror::Error;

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
