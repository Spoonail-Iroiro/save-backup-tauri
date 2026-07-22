use std::{fs, io::ErrorKind, path::Path};

use crate::core::fs_util::FSError;

/// Gets all child directory names under `root`
///
/// Returns Err when failed to open `root`
///
/// child directories will be skipped if:
/// - Failed to open (while `root` fail will return Err)
/// - Directory name is not UTF-8
pub fn get_child_dirnames(root: &Path) -> Result<Vec<String>, FSError> {
    // TODO: proper context
    let children = std::fs::read_dir(root).map_err(|e| FSError::io(&[root.into()], e))?;

    let filenames = children
        .filter_map(|child| {
            let Ok(child) = child else {
                return None;
            };
            if !child.path().is_dir() {
                return None;
            }
            let dirname = child.file_name();
            let dirname = dirname.to_str()?;

            Some(dirname.to_owned())
        })
        .collect();

    Ok(filenames)
}

/// Copy source directory to destination path, including its contents
///
/// `destination` must not exist or must be an empty dir, and its parent must exist
pub fn copy_tree(_source: &Path, destination: &Path) -> Result<(), FSError> {
    // FIXME: stub implementation
    create_dir_p(destination)?;
    Ok(())
}

pub fn _copy_tree(source: &Path, destination: &Path) -> Result<(), FSError> {
    // let copy_option = CopyOptions::new().overwrite(true);
    // fs_extra::copy_items(&[source], destination, &copy_option);
    dircpy::CopyBuilder::new(source, destination)
        .overwrite(true)
        .run()
        .map_err(|e| FSError::io(&[source.into(), destination.into()], e))?;
    Ok(())
}

pub fn create_dir_p(path: &Path) -> Result<(), FSError> {
    match fs::create_dir(path) {
        Err(e) => {
            if e.kind() == ErrorKind::AlreadyExists {
                Ok(())
            } else {
                Err(FSError::io(&[path.into()], e))
            }
        }
        Ok(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_tree() {
        let tempdir = tempfile::Builder::new().tempdir().unwrap();

        let src_dir = tempdir.path().join("src");
        std::fs::create_dir(&src_dir).unwrap();

        std::fs::write(src_dir.join("file.txt"), "foo").unwrap();
        std::fs::create_dir(src_dir.join("sub")).unwrap();
        std::fs::write(src_dir.join("sub").join("bar.txt"), "bar").unwrap();

        let dst_dir = tempdir.path().join("dst");

        _copy_tree(&src_dir, &dst_dir).unwrap();

        let foo_content = std::fs::read_to_string(dst_dir.join("file.txt")).unwrap();
        assert_eq!(foo_content, "foo");
        let bar_content = std::fs::read_to_string(dst_dir.join("sub").join("bar.txt")).unwrap();
        assert_eq!(bar_content, "bar");
    }

    #[test]
    fn test_create_dir_p() {
        let temp_dir = tempfile::Builder::new().tempdir().unwrap();
        let created_dir = temp_dir.path().join("test");

        assert!(!created_dir.exists());

        create_dir_p(&created_dir).unwrap();

        assert!(created_dir.exists());

        create_dir_p(&created_dir).unwrap();

        assert!(created_dir.exists());
    }
}
