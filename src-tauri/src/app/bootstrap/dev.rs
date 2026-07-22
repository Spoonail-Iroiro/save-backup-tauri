use std::{
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

use crate::{app::profile::ProfileService, core::fs_util::create_dir_p, dev::mock_profiles};

fn project_root() -> PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).parent().unwrap().into()
}

fn ensure_dev_data() {
    let dev_data_path = project_root().join(".dev_data");
    create_dir_p(&dev_data_path).unwrap();
}

pub fn setup_dev_data(service: &mut ProfileService) {
    mock_profiles(3).into_iter().for_each(|p| {
        service.add(&p).unwrap();
    });
}
