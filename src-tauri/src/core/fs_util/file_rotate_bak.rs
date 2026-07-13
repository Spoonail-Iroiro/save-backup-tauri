use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

use crate::core::fs_util::{FSError, PathExt};

// Constructs backup file name from source name and index
fn bak_path(source_name: &OsStr, dst_dir: &Path, index: usize) -> PathBuf {
    let mut filename = source_name.to_os_string();
    filename.push(format!(".{index}"));

    dst_dir.join(filename)
}

// Rename dst_dir/source_name.1 ~ source_name.max to forward, as long as dst is empty (for example, .3 will be renamed to .4 if .4 doesn't exist)
fn rename_forward(source_name: &OsStr, dst_dir: &Path, max: usize) -> Result<(), FSError> {
    // Try to rename forward
    for i in (1..=max).rev() {
        if i == max {
            continue;
        } else {
            let dst = bak_path(source_name, dst_dir, i + 1);
            let src = bak_path(source_name, dst_dir, i);
            if !dst.exists() && src.exists() {
                fs::rename(&src, &dst).map_err(|e| FSError::io(&[src, dst], e))?;
            }
        }
    }
    Ok(())
}

pub fn backup_file_rotate(source: &Path, dst_dir: &Path, max: usize) -> Result<(), FSError> {
    // Try to rename forward, to recover from pervious rename failure
    let source_name = source.filename_or_err()?;
    rename_forward(source_name, dst_dir, max)?;
    let destination = bak_path(source_name, dst_dir, 1);
    if destination.exists() {
        let oldest = bak_path(source_name, dst_dir, max);
        fs::remove_file(&oldest).map_err(|e| FSError::io(&[oldest], e))?;
        rename_forward(source_name, dst_dir, max)?;
    }

    fs::copy(source, &destination)
        .map_err(|e| FSError::io(&[source.to_owned(), destination], e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn child_names(root: &Path) -> Vec<String> {
        let mut files: Vec<_> = std::fs::read_dir(root)
            .unwrap()
            .map(|re| re.unwrap().file_name().to_str().unwrap().to_owned())
            .collect();
        files.sort();

        files
    }

    #[test]
    fn test_backup_file_rotate() {
        let temp_dir = tempfile::Builder::new().tempdir().unwrap();
        let file_path = temp_dir.path().join("somefile");
        let bak_dir = temp_dir.path().join("bak");
        std::fs::create_dir(&bak_dir).unwrap();
        std::fs::write(&file_path, "foo").unwrap();

        // Expected backup file names
        let all_bak_names = ["somefile.1", "somefile.2", "somefile.3"];

        backup_file_rotate(&file_path, &bak_dir, 3).unwrap();

        let files = child_names(&bak_dir);

        assert_eq!(files, [all_bak_names[0]]);
        assert_eq!(
            std::fs::read_to_string(bak_dir.join(all_bak_names[0])).unwrap(),
            "foo"
        );

        // Change file and take 2 more backups
        std::fs::write(&file_path, "bar").unwrap();
        backup_file_rotate(&file_path, &bak_dir, 3).unwrap();
        backup_file_rotate(&file_path, &bak_dir, 3).unwrap();

        assert_eq!(child_names(&bak_dir), all_bak_names);
        let contents: Vec<_> = child_names(&bak_dir)
            .iter()
            .map(|name| std::fs::read_to_string(bak_dir.join(name)).unwrap())
            .collect();
        assert_eq!(contents, ["bar", "bar", "foo"]);

        // Change file again and take 1 more backup (which will cause rotation)
        std::fs::write(&file_path, "lol").unwrap();
        backup_file_rotate(&file_path, &bak_dir, 3).unwrap();

        assert_eq!(child_names(&bak_dir), all_bak_names);
        let contents: Vec<_> = child_names(&bak_dir)
            .iter()
            .map(|name| std::fs::read_to_string(bak_dir.join(name)).unwrap())
            .collect();
        assert_eq!(contents, ["lol", "bar", "bar"]);
    }
}
