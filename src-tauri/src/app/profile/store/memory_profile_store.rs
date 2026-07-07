use crate::app::profile::{model::Profile, store::ProfileStore};

pub struct MemoryProfileStore {
    profiles: Vec<Profile>,
}

impl MemoryProfileStore {
    pub fn new() -> Self {
        Self { profiles: vec![] }
    }
}

impl ProfileStore for MemoryProfileStore {
    fn save(&mut self, profiles: &[Profile]) -> Result<(), super::StoreError> {
        self.profiles.truncate(0);
        self.profiles.append(&mut profiles.to_vec().clone());

        Ok(())
    }

    fn load(&self) -> Result<Vec<Profile>, super::StoreError> {
        Ok(self.profiles.clone())
    }

    fn backup(&self) -> Result<(), super::StoreError> {
        Ok(())
    }
}
