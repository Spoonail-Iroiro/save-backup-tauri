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
    rename_forward(source.filename_or_err()?, dst_dir, max)?;
    let destination = bak_path(source.filename_or_err()?, dst_dir, 1);
    if destination.exists() {
        let oldest = bak_path(source.filename_or_err()?, dst_dir, max);
        fs::remove_file(&oldest).map_err(|e| FSError::io(&[oldest], e))?;
        rename_forward(source.filename_or_err()?, dst_dir, max)?;
    }

    fs::copy(source, &destination)
        .map_err(|e| FSError::io(&[source.to_owned(), destination], e))?;
    Ok(())
}
