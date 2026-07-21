use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    profile_root: Option<PathBuf>,
}

#[derive(Debug)]
pub struct ConfigService {
    pub config: Config,
    app_data_dir: PathBuf,
}

impl ConfigService {
    pub fn new(app_data_dir: PathBuf) -> Self {
        Self {
            config: Default::default(),
            app_data_dir,
        }
    }

    pub fn load(&mut self, _app_config_dir: PathBuf) -> anyhow::Result<()> {
        // FIXME: Load from file
        Ok(())
    }

    fn profile_root(&self) -> &Path {
        match &self.config.profile_root {
            Some(profile_root) => profile_root.as_ref(),
            None => self.app_data_dir.as_ref(),
        }
    }

    pub fn profile_path(&self) -> PathBuf {
        self.profile_root().join("profiles.json")
    }

    pub fn profile_backup_dir(&self) -> PathBuf {
        self.profile_root().join("profiles_bak")
    }
}
