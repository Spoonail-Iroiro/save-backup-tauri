use std::{fs, path::Path};

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn setup_log(log_dir: &Path) {
    fs::create_dir_all(log_dir)
        .expect("Couldn't create a log directory. App directory may not be available");

    let layer = tracing_subscriber::fmt::layer();

    tracing_subscriber::registry() //
        .with(layer)
        .init();
}
