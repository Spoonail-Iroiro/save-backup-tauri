use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

use crate::core::fs_util::{FSError, RotatedPathProvider};

// Rename dst_dir/source_name.1 ~ source_name.max to forward, as long as dst is empty (for example, .3 will be renamed to .4 if .4 doesn't exist)
pub fn rename_forward(
    source_name: &OsStr,
    dst_dir: &Path,
    rot_provider: &impl RotatedPathProvider,
) -> Result<(), FSError> {
    let max = rot_provider.max();
    // Try to rename forward
    for i in (0..max).rev() {
        if i == max - 1 {
            continue;
        } else {
            let dst = rot_provider.provide(source_name, dst_dir, i + 1);
            let src = rot_provider.provide(source_name, dst_dir, i);
            if !dst.exists() && src.exists() {
                fs::rename(&src, &dst).map_err(|e| FSError::io(&[src, dst], e))?;
            }
        }
    }
    Ok(())
}
