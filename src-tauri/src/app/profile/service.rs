use std::{collections::HashMap, path::Path};

use uuid::Uuid;

use super::model::Profile;
use crate::{
    app::{
        profile::{
            store::{ProfileStore, StoreError},
            ProfileCreateRequest, ProfileSummary,
        },
        ErrorResponsible, RequiredAction,
    },
    core::fs_util::descendant_exist_simple,
};
use thiserror::Error;

pub struct ProfileService {
    pub profiles: HashMap<Uuid, Profile>,
    store: Box<dyn ProfileStore>,
}

// TODO: move to error.rs
#[derive(Error, Debug)]
pub enum ProfileServiceError {
    #[error("Profile id is not unique")]
    NotUniqueId,
    #[error("No profile with id {0}")]
    ProfileNotFound(Uuid),
    // #[error("Unknown error occured: {0}")]
    // Common(String),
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
                Err(ProfileServiceError::NotUniqueId) => {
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
            return Err(ProfileServiceError::NotUniqueId);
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
        let profile = self.get_mut_or_err(id)?;

        profile.update(request);

        Ok(())
    }

    pub fn delete(&mut self, id: Uuid) -> Result<(), ProfileServiceError> {
        let removed = self.profiles.remove(&id);
        if removed.is_none() {
            return Err(ProfileServiceError::ProfileNotFound(id));
        };
        Ok(())
    }

    pub fn get(&self, id: Uuid) -> Option<&Profile> {
        self.profiles.get(&id)
    }

    pub fn get_or_err(&self, id: Uuid) -> Result<&Profile, ProfileServiceError> {
        self.get(id).ok_or(ProfileServiceError::ProfileNotFound(id))
    }

    // pub fn get_mut(&mut self, id: Uuid) -> Option<&mut Profile> {
    //     self.profiles.get_mut(&id)
    // }

    pub fn get_mut_or_err(&mut self, id: Uuid) -> Result<&mut Profile, ProfileServiceError> {
        self.profiles
            .get_mut(&id)
            .ok_or(ProfileServiceError::ProfileNotFound(id))
    }

    pub fn get_summaries(&self) -> Vec<ProfileSummary> {
        self.profiles.iter().map(|p| p.1.into()).collect()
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

    pub fn backup(&mut self) -> Result<(), StoreError> {
        self.store.backup()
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

    fn check_directory_relation(a: &Path, b: &Path, name: &str) -> RequiredAction {
        if descendant_exist_simple(a, b) {
            return RequiredAction::ShowError(format!(
                "{} must not be the same directory or nested within each other:\n{}\n{}",
                name,
                a.display(),
                b.display()
            ));
        }

        RequiredAction::Ok
    }

    pub fn check_create_request(&self, request: ProfileCreateRequest) -> RequiredAction {
        if request.name.is_empty() {
            return RequiredAction::ShowError("Name shouldn't be empty.".to_string());
        }

        let relation_results = [
            Self::check_directory_relation(
                request.source_dir.get(),
                &request.backup_root,
                "Source directory and Backup root",
            ),
            Self::check_directory_relation(
                &request.backup_root,
                &request.restore_dir,
                "Backup root and Restore directory",
            ),
            Self::check_directory_relation(
                &request.restore_dir,
                request.source_dir.get(),
                "Restore directory and Source directory",
            ),
        ];

        let relation_result = RequiredAction::aggregate_no_cofirm(&relation_results);

        if !relation_result.is_ok() {
            return relation_result;
        }

        let directory_results = [
            Self::check_directory("Source directory", request.source_dir.get()),
            Self::check_directory("Backup root", &request.backup_root),
            Self::check_directory("Restore directory", &request.restore_dir),
        ];

        let directory_result = RequiredAction::aggregate(&directory_results, |messages| {
            let mut confirm = String::new();
            for message in messages {
                confirm.push_str(&format!("- {}\n", message))
            }
            confirm
        });

        if !directory_result.is_ok() {
            return directory_result;
        }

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
        app::profile::store::MemoryProfileStore,
        core::{BackupMethod, BackupNameFormatKind},
        testutil::{
            fixed_uuid_profile, simple_profile_create_request_factory, simple_profile_factory,
        },
    };

    use super::*;

    // REVISIT: create() test to make sure no id dup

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
                Err(ProfileServiceError::NotUniqueId) => {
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
            BackupNameFormatKind::WithTimestamp,
            BackupMethod::All,
        );

        let id = service.create(req).expect("Failed to create profile");

        let update_req = simple_profile_create_request_factory(
            "Bar",
            "bar",
            BackupNameFormatKind::Legacy,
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
                source_dir: PathBuf::from("C:\\bar\\src").try_into().unwrap(),
                backup_root: PathBuf::from("C:\\bar\\dst"),
                restore_dir: PathBuf::from("C:\\bar\\restore"),
                created_at: profile.created_at,
                last_used_at: profile.last_used_at, // last used time is not update unless update explicitly
                backup_name_format: BackupNameFormatKind::Legacy,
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
