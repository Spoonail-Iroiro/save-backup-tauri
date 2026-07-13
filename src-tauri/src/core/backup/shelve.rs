use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

use uuid::Uuid;

use crate::core::fs_util::{rename_forward, FSError, PathExt, RotatedPathProvider};

struct ShelveRotatedPathProvider {
    max: usize,
}

impl ShelveRotatedPathProvider {
    pub fn new(max: usize) -> Self {
        Self { max }
    }
}

// Rotated path provider for "source + . + 1-origin" file name
impl RotatedPathProvider for ShelveRotatedPathProvider {
    fn provide(&self, source_name: &OsStr, dst_dir: &Path, index: usize) -> PathBuf {
        let mut new_filename = OsString::from(format!("{}__", index));
        new_filename.push(source_name);

        dst_dir.join(new_filename)
    }

    fn max(&self) -> usize {
        self.max
    }
}

pub fn shelve(source: &Path, shelve_root: &Path, max: usize) -> Result<(), FSError> {
    let rot_provider = ShelveRotatedPathProvider::new(max);
    let source_name = source.filename_or_err()?;
    rename_forward(source_name, shelve_root, &rot_provider)?;
    let destination = rot_provider.newest(source_name, shelve_root);
    if destination.exists() {
        let oldest = rot_provider.oldest(source_name, shelve_root);
        trash_shelved(&oldest);
        rename_forward(source_name, shelve_root, &rot_provider)?;
    }

    std::fs::rename(source, &destination)
        .map_err(|e| FSError::io(&[source.to_owned(), destination], e))?;

    Ok(())
}

fn trash_shelved(directory: &Path) {
    // FIXME: mock implementation
    let Some(filename) = directory.file_name() else {
        return;
    };
    let mut new_name = OsString::new();
    new_name.push(filename);
    new_name.push(format!("_{}", Uuid::new_v4()));
    let dst = directory.with_file_name(new_name);
    let _ignore = std::fs::rename(directory, dst);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    use crate::testutil::child_names;

    #[test]
    fn test_trash() {
        let temp_dir = tempfile::Builder::new().tempdir().unwrap();

        let target = temp_dir.path().join("dir_to_trash");
        std::fs::create_dir_all(&target).unwrap();
        assert!(target.exists());

        trash_shelved(&target);

        assert!(!target.exists());
        assert!(temp_dir.path().exists());
    }

    fn create_shelve_target_dir(root: &Path) -> PathBuf {
        let target = root.join("dir_to_shelve");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("contents.txt"), "foo").unwrap();

        target
    }

    fn get_shelved_content(shelve_dir: &Path) -> String {
        std::fs::read_to_string(shelve_dir.join("contents.txt")).unwrap()
    }

    #[test]
    fn test_shelve() {
        let temp_dir = tempfile::Builder::new() //
            // .disable_cleanup(true)
            .tempdir()
            .unwrap();
        // println!("dir: {}", temp_dir.path().display());
        let shelve_root = temp_dir.path().join("restore");
        std::fs::create_dir_all(&shelve_root).unwrap();

        let target = create_shelve_target_dir(temp_dir.path());

        assert!(target.exists());

        shelve(&target, &shelve_root, 3).unwrap();

        assert!(!target.exists());
        assert_eq!(
            get_shelved_content(&shelve_root.join("0__dir_to_shelve")),
            "foo"
        );

        let target = create_shelve_target_dir(temp_dir.path());
        shelve(&target, &shelve_root, 3).unwrap();

        let target = create_shelve_target_dir(temp_dir.path());
        shelve(&target, &shelve_root, 3).unwrap();

        let target = create_shelve_target_dir(temp_dir.path());
        shelve(&target, &shelve_root, 3).unwrap();

        assert_eq!(
            child_names(&shelve_root),
            ["0__dir_to_shelve", "1__dir_to_shelve", "2__dir_to_shelve",]
        )
    }
}
