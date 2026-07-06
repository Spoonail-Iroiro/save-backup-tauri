use std::collections::HashMap;

use uuid::Uuid;

use crate::app::{
    error_response::ErrorResponsible,
    profile::Profile,
    profile_dto::{ProfileCreateRequest, ProfileSummary},
    required_action::RequiredAction,
};
use thiserror::Error;

pub struct ProfileService {
    pub profiles: HashMap<Uuid, Profile>,
}

// #[derive(Error, Debug)]
// #[error("Profile id is not unique: {}", self.0.id)]
// pub struct UniqueIdError(pub Profile);

#[derive(Error, Debug)]
pub enum ProfileServiceError {
    #[error("Profile id is not unique")]
    UniqueIdError,
    #[error("Unknown error occured: {0}")]
    CommonError(String),
}

impl ErrorResponsible for ProfileServiceError {}

impl ProfileService {
    pub fn new() -> Self {
        Self {
            profiles: HashMap::new(),
        }
    }

    pub fn create(&mut self, request: ProfileCreateRequest) -> Result<Uuid, ProfileServiceError> {
        let mut profile: Profile = request.into();
        // Retry until adding created profile completed or raise an error (except for dup id, which should be retried)
        loop {
            match self.add(&profile) {
                Err(ProfileServiceError::UniqueIdError) => {
                    profile = Profile::new_with_new_id(profile);
                    continue;
                }
                other => {
                    break other;
                }
            }
        }?;

        Ok(profile.id)
    }

    pub fn add(&mut self, profile: &Profile) -> Result<(), ProfileServiceError> {
        if self.profiles.contains_key(&profile.id) {
            return Err(ProfileServiceError::UniqueIdError);
        }

        self.profiles.insert(profile.id, profile.clone());
        Ok(())
    }

    // For now, update shares request with create
    pub fn update(
        &mut self,
        id: Uuid,
        request: ProfileCreateRequest,
    ) -> Result<(), ProfileServiceError> {
        let profile = self.profiles.get_mut(&id);
        let Some(profile) = profile else {
            return Err(ProfileServiceError::CommonError(format!(
                "No profile with id: {id}"
            )));
        };

        profile.update(request);

        Ok(())
    }

    pub fn get(&self, id: Uuid) -> Option<&Profile> {
        self.profiles.get(&id)
    }

    pub fn get_summaries(&self) -> Vec<ProfileSummary> {
        self.profiles.iter().map(|p| p.1.into()).collect()
    }

    pub fn check_create_request(&self, request: ProfileCreateRequest) -> RequiredAction {
        println!("{:?}", request);
        if request.name.is_empty() {
            return RequiredAction::ShowError("Name shouldn't be empty.".to_string());
        }

        if !request.source_dir.has_root() {
            return RequiredAction::ShowError(
                "Source directory is not an absolute path.".to_string(),
            );
        }

        if !request.source_dir.is_dir() {
            return RequiredAction::NeedConfirm(
                "Source directory doesn't exist, or not a directory. Proceed anyway?".to_string(),
            );
        }

        // TODO: other directory validation

        // RequiredAction::NeedConfirm("Confirm test".to_string())
        RequiredAction::Ok
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::core::backup_option::BackupOption;

    use super::*;

    // REVISIT: create() test to make sure no id dup

    #[test]
    fn test_add() {
        let mut service = ProfileService::new();
        let profile = Profile::new("New", PathBuf::from("C:\\somepath"));

        service.add(&profile).unwrap();
    }

    // Sample to ensure add never fails
    #[test]
    fn test_add_retry_pattern() {
        let mut service = ProfileService::new();
        let mut profile = Profile::new("New", PathBuf::from("C:\\somepath"));

        let result = loop {
            match service.add(&profile) {
                Err(ProfileServiceError::UniqueIdError) => {
                    profile = Profile::new_with_new_id(profile);
                    continue;
                }
                other => break other,
            }
        };

        if result.is_err() {
            panic!("add failed: {:?}", result);
        }
    }

    #[test]
    fn test_update() {
        let mut service = ProfileService::new();
        let req = ProfileCreateRequest {
            name: "Foo".to_string(),
            source_dir: PathBuf::from("C:\\foo"),
            backup_option: BackupOption::All,
        };

        let id = service.create(req).expect("Failed to create profile");

        let update_req = ProfileCreateRequest {
            name: "Bar".to_string(),
            source_dir: PathBuf::from("C:\\bar"),
            backup_option: BackupOption::Pattern {
                includes: vec![],
                excludes: vec![],
            },
        };

        service
            .update(id, update_req)
            .expect("Failed to update profile");

        let profile = service.get(id).expect("Profile not found");

        assert_eq!(
            profile,
            &Profile {
                id,
                name: "Bar".to_string(),
                source_dir: PathBuf::from("C:\\bar"),
                backup_option: BackupOption::Pattern {
                    includes: vec![],
                    excludes: vec![]
                },
                created_at: profile.created_at
            }
        )
    }
}
