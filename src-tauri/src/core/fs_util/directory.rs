use std::path::Path;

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
/// `destination` must not exist and its parent must exist
pub fn copy_tree(source: &Path, destination: &Path) -> Result<(), FSError> {
    // FIXME: stub implementation
    std::fs::create_dir(destination)
        .map_err(|e| FSError::io(&[source.into(), destination.into()], e))?;
    Ok(())
}
