use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

use crate::core::fs_util::{rename_forward, FSError, RotatedPathProvider, SourcePathBuf};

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

pub fn shelve(source: &SourcePathBuf, shelve_root: &Path, max: usize) -> Result<(), FSError> {
    let rot_provider = ShelveRotatedPathProvider::new(max);
    let source_name = source.source_name();
    let source_name = OsStr::new(source_name.as_ref());
    rename_forward(source_name, shelve_root, &rot_provider)?;
    let destination = rot_provider.newest(source_name, shelve_root);
    if destination.exists() {
        let oldest = rot_provider.oldest(source_name, shelve_root);
        trash_shelved(&oldest)?;
        rename_forward(source_name, shelve_root, &rot_provider)?;
    }

    std::fs::rename(source.get(), &destination)
        .map_err(|e| FSError::io(&[source.get().to_owned(), destination], e))?;

    Ok(())
}

fn trash_shelved(directory: &Path) -> Result<(), FSError> {
    trash::delete(directory).map_err(|e| FSError::Trash {
        path: directory.to_owned(),
        source: e,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    use crate::testutil::child_names;

    #[test]
    fn test_trash() {
        let temp_dir = tempfile::Builder::new().tempdir().unwrap();

        let target = temp_dir.path().join("dir_to_trash");
        std::fs::create_dir_all(&target).unwrap();
        assert!(target.exists());

        trash_shelved(&target).unwrap();

        assert!(!target.exists());
        assert!(temp_dir.path().exists());
    }

    fn create_shelve_target_dir(root: &Path) -> SourcePathBuf {
        let target = root.join("dir_to_shelve");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("contents.txt"), "foo").unwrap();

        target.try_into().unwrap()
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

        assert!(target.get().exists());

        shelve(&target, &shelve_root, 3).unwrap();

        assert!(!target.get().exists());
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
