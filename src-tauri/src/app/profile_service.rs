use std::collections::HashMap;

use uuid::Uuid;

use crate::app::profile::{Profile, ProfileSummary};
use thiserror::Error;

pub struct ProfileService {
    pub profiles: HashMap<Uuid, Profile>,
}

#[derive(Error, Debug)]
#[error("Profile id is not unique: {}", self.0.id)]
pub struct UniqueIdError(pub Profile);

// impl Display for UniqueIdError {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "Profile id is not unique: {}", self.0.id)
//     }
// }
// impl Error for UniqueIdError {}

impl ProfileService {
    pub fn new() -> Self {
        Self {
            profiles: HashMap::new(),
        }
    }

    pub fn add(&mut self, profile: Profile) -> Result<(), UniqueIdError> {
        if self.profiles.contains_key(&profile.id) {
            return Err(UniqueIdError(profile));
        }

        self.profiles.insert(profile.id, profile);
        Ok(())
    }

    pub fn get(&self, id: Uuid) -> Option<&Profile> {
        self.profiles.get(&id)
    }

    pub fn get_summaries(&self) -> Vec<ProfileSummary> {
        self.profiles.iter().map(|p| p.1.into()).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn test_add() {
        let mut service = ProfileService::new();
        let profile = Profile::new("New", PathBuf::from("C:\\somepath"));

        service.add(profile).unwrap();
    }

    // Sample to ensure add never fails
    #[test]
    fn test_add_let_pattern() {
        let mut service = ProfileService::new();
        let mut profile = Profile::new("New", PathBuf::from("C:\\somepath"));

        while let Err(failed) = service.add(profile) {
            profile = Profile::new_with_new_id(failed.0);
        }
    }
}
