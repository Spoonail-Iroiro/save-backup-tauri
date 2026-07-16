use std::{
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::{
    app::profile::{
        model::Profile,
        store::{ProfileStore, StoreError},
    },
    core::fs_util::{atomic_write, backup_file_rotate_dotone},
};

pub struct JsonProfileStore {
    pub path: PathBuf,
    pub backup_dir: PathBuf,
}

impl JsonProfileStore {
    /// Returns `true` if the profile file has not been created yet.
    ///
    /// This is different from simply checking `!path.exists()`.
    /// If the parent directory itself does not exist, this method returns `false`,
    /// because that is considered an unexpected state rather than a
    /// "first use" scenario (therefore it would fall into a following io error).
    fn file_still_not_created(&self) -> bool {
        let parent = self.path.parent();
        let Some(parent) = parent else {
            return false;
        };
        let parent_exists = parent.exists();

        parent_exists && !self.path.exists()
    }
}

impl ProfileStore for JsonProfileStore {
    /// Saves the passed profiles into the profile file (self.path)
    fn save(&mut self, profiles: &[Profile]) -> Result<(), StoreError> {
        let json = ProfileJson {
            profiles: profiles.to_vec(),
        };

        // REVISIT: make the related paths as custom error? (like .map_err(|e| WithPathError(e.into(), [&self.path])))
        let json = serde_json::to_string(&json)
            .with_context(|| format!("Error path: {}", &self.path.display()))
            .map_local_err(StoreError::Save)?;

        // REVISIT: .tmp file cleanup
        atomic_write(&self.path, &json)
            .with_context(|| format!("Error path: {}", &self.path.display()))
            .map_local_err(StoreError::Save)?;

        // std::fs::write(&self.path, json)
        //     .with_context(|| format!("Error path: {}", &self.path.display()))
        //     .map_local_err(StoreError::Save)?;

        Ok(())
    }

    /// Loads all profiles from the profile file.
    ///
    /// It returns an empty profile list if the profile file hasn't been created yet (= first use), instead of an error.
    fn load(&self) -> Result<Vec<Profile>, StoreError> {
        // Let's start with an empty data
        if self.file_still_not_created() {
            return Ok(vec![]);
        }

        let json = std::fs::read_to_string(&self.path)
            .with_context(|| format!("Error path: {}", &self.path.display()))
            .map_local_err(StoreError::Load)?;
        let json: ProfileJson = serde_json::from_str(&json)
            .with_context(|| format!("Error path: {}", &self.path.display()))
            .map_local_err(StoreError::Load)?;

        Ok(json.profiles)
    }

    /// Takes a backup of the profile file into `self.bak_path`.
    ///
    /// It does nothing if the profile file hasn't been created yet (= first use), instead of an error.
    ///
    /// Note that it doesn't take a backup for the current profiles: it takes a backup for the profile file.
    /// Use `save` to save the current profiles into the file.
    fn backup(&self) -> Result<(), StoreError> {
        // No file to take a backup
        if self.file_still_not_created() {
            return Ok(());
        }
        backup_file_rotate_dotone(&self.path, &self.backup_dir, 5).map_local_err(StoreError::Backup)
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct ProfileJson {
    profiles: Vec<Profile>,
}

trait ResultExt<T, E> {
    fn map_local_err(self, f: impl FnOnce(anyhow::Error) -> StoreError) -> Result<T, StoreError>;
}

impl<T, E> ResultExt<T, E> for Result<T, E>
where
    E: Into<anyhow::Error>,
{
    fn map_local_err(self, f: impl FnOnce(anyhow::Error) -> StoreError) -> Result<T, StoreError> {
        self.map_err(|e| f(e.into()))
    }
}

#[cfg(test)]
mod tests {

    use serde_json::json;

    use crate::testutil::simple_profile_factory;

    use super::*;

    #[test]
    fn test_save_load() -> Result<(), Box<dyn std::error::Error>> {
        let test_dir_handle = tempfile::Builder::new() //
            // .disable_cleanup(true)
            .tempdir()?;
        let test_dir_root = test_dir_handle.path();
        println!("Test dir: {}", test_dir_root.display());

        let json_path = test_dir_root.join("profiles.json");
        let bak_path = test_dir_root.join("profiles_bak");
        std::fs::create_dir(&bak_path)?;

        let mut store = JsonProfileStore {
            path: json_path.clone(),
            backup_dir: bak_path,
        };

        let profile = simple_profile_factory("New1", "new1");

        store.save(std::slice::from_ref(&profile))?;

        // Loaded from file
        let loaded_from_file: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&json_path)?)?;

        assert_eq!(
            loaded_from_file,
            json!({
                "profiles": [profile],
            })
        );

        // Loaded from method
        let loaded = store.load()?;
        assert_eq!(loaded, vec![profile]);

        Ok(())
    }

    #[test]
    fn test_load_io_error() -> Result<(), Box<dyn std::error::Error>> {
        let store = JsonProfileStore {
            path: PathBuf::from("C:\\do\\not\\exist"),
            backup_dir: PathBuf::from("C:\\do\\not\\exist"),
        };
        let result = store.load();

        match &result {
            // REVISIT: tests internal error?
            Err(StoreError::Load(_)) => (),
            other => panic!("Not an expected error. Actual: {:?}", other),
        };

        // println!("{:?}", result.context("context"));

        Ok(())
    }

    #[test]
    fn test_load_json_error() -> Result<(), Box<dyn std::error::Error>> {
        let tempf = tempfile::Builder::new() //
            .tempfile()?;

        std::fs::write(&tempf, "123abc")?;

        let store = JsonProfileStore {
            path: PathBuf::from(&tempf.path()),
            backup_dir: PathBuf::from("C:\\do\\not\\exist"),
        };
        let result = store.load();

        match &result {
            // REVISIT: tests internal error?
            Err(StoreError::Load(_)) => (),
            other => panic!("Not an expected error. Actual: {:?}", other),
        };

        // println!("{:?}", result.context("context"));

        Ok(())
    }

    #[test]
    fn test_backup_error() -> Result<(), Box<dyn std::error::Error>> {
        let store = JsonProfileStore {
            path: PathBuf::from("C:\\do\\not\\exist"),
            backup_dir: PathBuf::from("C:\\do\\not\\exist"),
        };

        let result = store.backup();

        match &result {
            // REVISIT: tests internal error?
            Err(StoreError::Backup(_)) => (),
            other => panic!("Not an expected error. Actual: {:?}", other),
        };

        // println!("{:?}", result.context("context"));

        Ok(())
    }
}
