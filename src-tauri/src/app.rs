use std::sync::Mutex;

use crate::app::profile::service::ProfileService;

pub mod error_response;
pub mod file;
pub mod json_i64_compat;
pub mod profile;
pub mod required_action;

pub type SharedProfileService = Mutex<ProfileService>;
