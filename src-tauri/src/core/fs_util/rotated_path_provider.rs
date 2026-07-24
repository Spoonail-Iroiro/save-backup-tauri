use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

pub trait RotatedPathProvider {
    fn provide(&self, source_name: &OsStr, dst_dir: &Path, index: usize) -> PathBuf;

    fn max(&self) -> usize;

    fn newest(&self, source_name: &OsStr, dst_dir: &Path) -> PathBuf {
        self.provide(source_name, dst_dir, 0)
    }

    fn oldest(&self, source_name: &OsStr, dst_dir: &Path) -> PathBuf {
        self.provide(source_name, dst_dir, self.max() - 1)
    }
}
