use std::path::{Path, PathBuf};

use crate::core::{
    fs_util::{get_child_dirnames, FSError},
    NameMethod,
};

pub fn detect_backup_name_method(backup_name: &str) -> Option<NameMethod> {
    if is_with_timestamp_backup_name(backup_name) {
        return Some(NameMethod::WithDate);
    }

    if is_legacy_backup_name(backup_name) {
        return Some(NameMethod::Legacy);
    }

    None
}

fn is_legacy_backup_name(backup_name: &str) -> bool {
    let mut parts = backup_name.split("__");

    let Some(_) = parts.next() else {
        return false;
    };

    let Some(id) = parts.next() else {
        return false;
    };

    if !is_backup_id(id) {
        return false;
    }

    true
}

fn is_with_timestamp_backup_name(backup_name: &str) -> bool {
    let mut parts = backup_name.split("__");

    let Some(_) = parts.next() else {
        return false;
    };

    let Some(id) = parts.next() else {
        return false;
    };

    if !is_backup_id(id) {
        return false;
    }

    let Some(timestamp) = parts.next() else {
        return false;
    };

    if !is_timestamp(timestamp) {
        return false;
    }

    true
}

/// A backup id is a unique id within the profile
/// Currently it's a zero-padded, 4-digit number like '0123'
fn is_backup_id(id_str: &str) -> bool {
    // REVISIT: We only check usize parsability here
    id_str.parse::<usize>().is_ok()
}

fn is_timestamp(ts_str: &str) -> bool {
    let len_cond = ts_str.len() == 12;
    let digit_cond = ts_str.chars().all(|c| c.is_ascii_digit());

    len_cond && digit_cond
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_backup_id() {
        assert!(is_backup_id("0000"));
        assert!(is_backup_id("0123"));

        assert!(!is_backup_id("ABCD"));
    }

    #[test]
    fn test_is_timestamp() {
        assert!(is_timestamp("202607150820"));
        assert!(is_timestamp("189507042359"));

        assert!(!is_timestamp("A10239223123"));
    }

    #[test]
    fn test_detect_backup_name_method() {
        assert_eq!(
            detect_backup_name_method("Save__0001__202407291715"),
            Some(NameMethod::WithDate)
        );

        assert_eq!(
            detect_backup_name_method("Save__0123__202407291715__my_memo"),
            Some(NameMethod::WithDate)
        );

        assert_eq!(
            detect_backup_name_method("save_my_awesome_game__4080__195408010359"),
            Some(NameMethod::WithDate)
        );

        assert_eq!(
            detect_backup_name_method("Save__0123"),
            Some(NameMethod::Legacy)
        );

        assert_eq!(
            detect_backup_name_method("Save__0101__my_memo"),
            Some(NameMethod::Legacy)
        );

        assert_eq!(detect_backup_name_method("justafile"), None);
        assert_eq!(detect_backup_name_method("Not__backup__202103011929"), None);
    }
}
