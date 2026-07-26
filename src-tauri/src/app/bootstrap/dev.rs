use std::path::PathBuf;

use anyhow::Context;

use crate::{
    app::profile::{ProfileCreateRequest, ProfileService},
    core::fs_util::copy_tree,
    dev::mock_profiles,
};

fn project_root() -> PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).parent().unwrap().into()
}

fn ensure_dev_data() -> anyhow::Result<()> {
    let dev_data_templade_path = project_root().join("dev_data_template");
    let dev_data_path = project_root().join(".dev_data");
    if dev_data_path.exists() {
        return Ok(());
    }
    copy_tree(&dev_data_templade_path, &dev_data_path).with_context(|| {
        format!(
            "Failed to ensure dev data (copy {} to {})",
            dev_data_templade_path.display(),
            dev_data_path.display()
        )
    })?;
    Ok(())
}

pub fn setup_dev_data(service: &mut ProfileService) -> anyhow::Result<()> {
    ensure_dev_data()?;
    mock_profiles(3).into_iter().for_each(|p| {
        service.add(&p).unwrap();
    });

    let dev_data_path = project_root().join(".dev_data");

    let request = ProfileCreateRequest {
        name: "Dev data".into(),
        backup_method: crate::core::BackupMethod::All,
        backup_name_format: crate::core::BackupNameFormatKind::WithTimestamp,
        backup_root: dev_data_path.join("baks").join("Save_bak"),
        restore_dir: dev_data_path.join("restores").join("Save_restore"),
        source_dir: dev_data_path.join("srcs").join("Save").try_into()?,
    };

    service.create(request)?;

    Ok(())
}
