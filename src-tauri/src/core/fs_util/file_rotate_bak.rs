use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

use crate::core::fs_util::{rename_forward, FSError, PathExt, RotatedPathProvider};

struct DotOneRotatedPathProvider {
    max: usize,
}

impl DotOneRotatedPathProvider {
    pub fn new(max: usize) -> Self {
        Self { max }
    }
}

// Rotated path provider for "source + . + 1-origin" file name
impl RotatedPathProvider for DotOneRotatedPathProvider {
    fn provide(&self, source_name: &OsStr, dst_dir: &Path, index: usize) -> PathBuf {
        // 1-origin index
        let index = index + 1;
        let mut filename = source_name.to_os_string();
        filename.push(format!(".{index}"));

        dst_dir.join(filename)
    }

    fn max(&self) -> usize {
        self.max
    }
}

pub fn backup_file_rotate_dotone(source: &Path, dst_dir: &Path, max: usize) -> Result<(), FSError> {
    // Try to rename forward, to recover from pervious rename failure
    let rot_provider = DotOneRotatedPathProvider::new(max);
    let source_name = source.filename_or_err()?;
    rename_forward(source_name, dst_dir, &rot_provider)?;
    let destination = rot_provider.newest(source_name, dst_dir);
    if destination.exists() {
        let oldest = rot_provider.oldest(source_name, dst_dir);
        fs::remove_file(&oldest).map_err(|e| FSError::io(&[oldest], e))?;
        rename_forward(source_name, dst_dir, &rot_provider)?;
    }

    fs::copy(source, &destination)
        .map_err(|e| FSError::io(&[source.to_owned(), destination], e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testutil::child_names;

    use super::*;

    #[test]
    fn test_backup_file_rotate() {
        let temp_dir = tempfile::Builder::new().tempdir().unwrap();
        let file_path = temp_dir.path().join("somefile");
        let bak_dir = temp_dir.path().join("bak");
        std::fs::create_dir(&bak_dir).unwrap();
        std::fs::write(&file_path, "foo").unwrap();

        // Expected backup file names
        let all_bak_names = ["somefile.1", "somefile.2", "somefile.3"];

        backup_file_rotate_dotone(&file_path, &bak_dir, 3).unwrap();

        let files = child_names(&bak_dir);

        assert_eq!(files, [all_bak_names[0]]);
        assert_eq!(
            std::fs::read_to_string(bak_dir.join(all_bak_names[0])).unwrap(),
            "foo"
        );

        // Change file and take 2 more backups
        std::fs::write(&file_path, "bar").unwrap();
        backup_file_rotate_dotone(&file_path, &bak_dir, 3).unwrap();
        backup_file_rotate_dotone(&file_path, &bak_dir, 3).unwrap();

        assert_eq!(child_names(&bak_dir), all_bak_names);
        let contents: Vec<_> = child_names(&bak_dir)
            .iter()
            .map(|name| std::fs::read_to_string(bak_dir.join(name)).unwrap())
            .collect();
        assert_eq!(contents, ["bar", "bar", "foo"]);

        // Change file again and take 1 more backup (which will cause rotation)
        std::fs::write(&file_path, "lol").unwrap();
        backup_file_rotate_dotone(&file_path, &bak_dir, 3).unwrap();

        assert_eq!(child_names(&bak_dir), all_bak_names);
        let contents: Vec<_> = child_names(&bak_dir)
            .iter()
            .map(|name| std::fs::read_to_string(bak_dir.join(name)).unwrap())
            .collect();
        assert_eq!(contents, ["lol", "bar", "bar"]);
    }
}
