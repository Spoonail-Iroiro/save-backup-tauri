use std::sync::Mutex;

use crate::app::profile_service::ProfileService;

pub mod error_response;
pub mod file;
pub mod json_i64_compat;
pub mod profile;
pub mod profile_dto;
pub mod profile_service;
pub mod required_action;

pub type SharedProfileService = Mutex<ProfileService>;
