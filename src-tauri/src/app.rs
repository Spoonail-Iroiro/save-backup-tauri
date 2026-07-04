use std::sync::Mutex;

use crate::app::profile_service::ProfileService;

pub mod file;
pub mod profile;
pub mod profile_service;

pub type SharedProfileService = Mutex<ProfileService>;
