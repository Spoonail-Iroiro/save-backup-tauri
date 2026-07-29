/// Functions to validate Profile and related DTOs, mainly its directories
///
/// REVISIT: Separate the check results from the required actions. Low-level checks must return state and related info, and
/// high-level checks must return required actions corresponding to the state and the situation
use std::path::Path;

use crate::{
    app::{
        profile::{Profile, ProfileCreateRequest},
        RequiredAction,
    },
    core::fs_util::descendant_exist_simple,
};

fn check_sanity_directory(name: &str, dir_path: &Path) -> RequiredAction {
    if !dir_path.has_root() {
        return RequiredAction::ShowError(format!("{name} is not an absolute path."));
    }

    if !dir_path.is_dir() {
        return RequiredAction::NeedConfirm(format!("{name} doesn't exist, or not a directory."));
    }

    RequiredAction::Ok
}

fn check_sanity_directory_relation(a: &Path, b: &Path, name: &str) -> RequiredAction {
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

fn check_sanity_backup_dirs(
    source_dir: &Path,
    backup_root: &Path,
    restore_dir: &Path,
) -> RequiredAction {
    let relation_results = [
        check_sanity_directory_relation(
            source_dir,
            backup_root,
            "Source directory and Backup root",
        ),
        check_sanity_directory_relation(
            backup_root,
            restore_dir,
            "Backup root and Restore directory",
        ),
        check_sanity_directory_relation(
            restore_dir,
            source_dir,
            "Restore directory and Source directory",
        ),
    ];

    let relation_result = RequiredAction::aggregate_no_cofirm(&relation_results);

    if !relation_result.is_ok() {
        return relation_result;
    }

    let directory_results = [
        check_sanity_directory("Source directory", source_dir),
        check_sanity_directory("Backup root", backup_root),
        check_sanity_directory("Restore directory", restore_dir),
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

pub fn check_create_request(request: ProfileCreateRequest) -> RequiredAction {
    if request.name.is_empty() {
        return RequiredAction::ShowError("Name shouldn't be empty.".to_string());
    }

    check_sanity_backup_dirs(
        request.source_dir.get(),
        &request.backup_root,
        &request.restore_dir,
    )
}

/// Returns check result right before use
///
/// Unlike ProfileCreateRequest, unexisting directories are not allowed
pub fn check_sanity_for_use(profile: &Profile) -> RequiredAction {
    let mut check_result = check_sanity_backup_dirs(
        profile.source_dir.get(),
        &profile.backup_root,
        &profile.restore_dir,
    );

    if let RequiredAction::NeedConfirm(message) = check_result {
        check_result = RequiredAction::ShowError(message);
    }

    check_result
}
