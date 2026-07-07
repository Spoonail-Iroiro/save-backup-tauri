use std::{collections::HashMap, path::Path};

use uuid::Uuid;

use super::model::Profile;
use crate::app::{
    error_response::ErrorResponsible,
    profile::{
        dto::{ProfileCreateRequest, ProfileSummary},
        store::{ProfileStore, StoreError},
    },
    required_action::RequiredAction,
};
use thiserror::Error;

pub struct ProfileService {
    pub profiles: HashMap<Uuid, Profile>,
    store: Box<dyn ProfileStore>,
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
    pub fn new(store: impl 'static + ProfileStore) -> Self {
        Self {
            profiles: HashMap::new(),
            store: Box::new(store),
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

    fn check_directory(name: &str, dir_path: &Path) -> RequiredAction {
        if !dir_path.has_root() {
            return RequiredAction::ShowError(format!("{name} is not an absolute path."));
        }

        if !dir_path.is_dir() {
            return RequiredAction::NeedConfirm(format!(
                "{name} doesn't exist, or not a directory."
            ));
        }

        RequiredAction::Ok
    }

    fn profiles_to_store(&self) -> Vec<Profile> {
        let mut rtn: Vec<_> = self.profiles.values().cloned().collect();

        rtn.sort_by_key(|p| p.id);

        rtn
    }

    pub fn save(&mut self) -> Result<(), StoreError> {
        self.store.save(&self.profiles_to_store())
    }

    pub fn load(&mut self) -> Result<(), StoreError> {
        let profiles = self.store.load()?;

        self.profiles.clear();

        for v in profiles {
            self.profiles.insert(v.id, v);
        }

        Ok(())
    }

    pub fn check_create_request(&self, request: ProfileCreateRequest) -> RequiredAction {
        println!("{:?}", request);
        if request.name.is_empty() {
            return RequiredAction::ShowError("Name shouldn't be empty.".to_string());
        }

        let source_result = Self::check_directory("Source directory", &request.source_dir);
        let destination_result =
            Self::check_directory("Destination directory", &request.destination_dir);
        let restore_result = Self::check_directory("Restore directory", &request.restore_dir);

        let mut confirm = String::new();

        for result in [source_result, destination_result, restore_result] {
            match &result {
                RequiredAction::ShowError(_) => return result,
                RequiredAction::NeedConfirm(message) => {
                    confirm.push_str(&format!("- {}\n", message))
                }
                RequiredAction::Ok => (),
            }
        }

        // When at least one of them needs confirm
        if !confirm.is_empty() {
            confirm.push_str("Proceed anyway?");
            return RequiredAction::NeedConfirm(confirm);
        }

        // RequiredAction::NeedConfirm("Confirm test".to_string())
        RequiredAction::Ok
    }
}

#[cfg(test)]
mod tests {
    use std::{
        path::PathBuf,
        sync::{Arc, Mutex},
    };

    use crate::{
        app::profile::store::memory_profile_store::MemoryProfileStore,
        core::{backup_method::BackupMethod, name_method::NameMethod},
    };

    use super::*;

    // REVISIT: create() test to make sure no id dup

    fn simple_profile_factory(name: &str, path_id: &str) -> Profile {
        Profile::new(
            name,
            PathBuf::from(format!("C:\\{path_id}\\src")),
            PathBuf::from(format!("C:\\{path_id}\\dst")),
            PathBuf::from(format!("C:\\{path_id}\\restore")),
            NameMethod::WithDate,
            BackupMethod::All,
        )
    }

    fn fixed_uuid_profile(id: Uuid, name: &str, path_id: &str) -> Profile {
        let mut profile = Profile::new(
            name,
            PathBuf::from(format!("C:\\{path_id}\\src")),
            PathBuf::from(format!("C:\\{path_id}\\dst")),
            PathBuf::from(format!("C:\\{path_id}\\restore")),
            NameMethod::WithDate,
            BackupMethod::All,
        );
        profile.id = id;

        profile
    }

    fn simple_profile_create_request_factory(
        name: &str,
        path_id: &str,
        name_method: NameMethod,
        backup_method: BackupMethod,
    ) -> ProfileCreateRequest {
        ProfileCreateRequest {
            name: name.to_string(),
            source_dir: PathBuf::from(format!("C:\\{path_id}\\src")),
            destination_dir: PathBuf::from(format!("C:\\{path_id}\\dst")),
            restore_dir: PathBuf::from(format!("C:\\{path_id}\\restore")),
            name_method,
            backup_method,
        }
    }

    #[test]
    fn test_add() {
        let mut service = ProfileService::new(MemoryProfileStore::new());
        let profile = simple_profile_factory("New", "test_add");

        service.add(&profile).unwrap();
    }

    // Sample to ensure add never fails
    #[test]
    fn test_add_retry_pattern() {
        let mut service = ProfileService::new(MemoryProfileStore::new());
        let mut profile = simple_profile_factory("New", "add_retry");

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
        let mut service = ProfileService::new(MemoryProfileStore::new());
        let req = simple_profile_create_request_factory(
            "Foo",
            "foo",
            NameMethod::WithDate,
            BackupMethod::All,
        );

        let id = service.create(req).expect("Failed to create profile");

        let update_req = simple_profile_create_request_factory(
            "Bar",
            "bar",
            NameMethod::Legacy,
            BackupMethod::Pattern {
                includes: vec![],
                excludes: vec![],
            },
        );

        service
            .update(id, update_req)
            .expect("Failed to update profile");

        let profile = service.get(id).expect("Profile not found");

        assert_eq!(
            profile,
            &Profile {
                id: profile.id,
                name: "Bar".to_string(),
                source_dir: PathBuf::from("C:\\bar\\src"),
                destination_dir: PathBuf::from("C:\\bar\\dst"),
                restore_dir: PathBuf::from("C:\\bar\\restore"),
                created_at: profile.created_at,
                last_used_at: profile.last_used_at, // last used time is not update unless update explicitly
                name_method: NameMethod::Legacy,
                backup_method: BackupMethod::Pattern {
                    includes: vec![],
                    excludes: vec![]
                }
            }
        )
    }

    pub struct MockProfileStore {
        stored: Arc<Mutex<Vec<Profile>>>,
    }

    impl MockProfileStore {
        pub fn new() -> Self {
            Self {
                stored: Arc::new(Mutex::new(vec![])),
            }
        }
    }

    impl ProfileStore for MockProfileStore {
        fn save(&mut self, profiles: &[Profile]) -> Result<(), super::StoreError> {
            let mut stored = self.stored.lock().unwrap();
            stored.truncate(0);
            stored.append(&mut profiles.to_vec());

            Ok(())
        }

        fn load(&self) -> Result<Vec<Profile>, super::StoreError> {
            let stored = self.stored.lock().unwrap();
            Ok(stored.clone())
        }

        fn backup(&self) -> Result<(), super::StoreError> {
            Ok(())
        }
    }

    #[test]
    fn test_save() {
        let store = MockProfileStore::new();
        let stored = store.stored.clone();
        let mut service = ProfileService::new(store);

        service
            .add(&fixed_uuid_profile(Uuid::from_u128(2), "New2", "new2"))
            .unwrap();
        service
            .add(&fixed_uuid_profile(Uuid::from_u128(1), "New1", "new1"))
            .unwrap();

        service.save().unwrap();

        {
            let stored = stored.lock().unwrap();
            let ids: Vec<_> = stored.iter().map(|p| p.id).collect();
            assert_eq!(ids, vec![Uuid::from_u128(1), Uuid::from_u128(2)]);
        }
    }

    #[test]
    fn test_load() {
        let store = MockProfileStore::new();
        let stored = store.stored.clone();
        let mut service = ProfileService::new(store);

        {
            let mut stored = stored.lock().unwrap();
            stored.push(fixed_uuid_profile(Uuid::from_u128(1), "New1", "new1"));
            stored.push(fixed_uuid_profile(Uuid::from_u128(2), "New2", "new2"));
        }

        service.load().unwrap();

        // Data from the store exists
        assert!(service.get(Uuid::from_u128(1)).is_some());
        assert!(service.get(Uuid::from_u128(2)).is_some());
    }
}
