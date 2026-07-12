use std::sync::Mutex;

use crate::app::profile::service::ProfileService;

pub mod bootstrap;
pub mod commands;
pub mod error_response;
pub mod fs;
pub mod json_i64_compat;
pub mod log;
pub mod profile;
pub mod required_action;

pub type SharedProfileService = Mutex<ProfileService>;
