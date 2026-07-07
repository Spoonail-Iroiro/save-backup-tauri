use std::path::PathBuf;

use crate::{
    app::profile::model::Profile,
    core::{backup_method::BackupMethod, name_method::NameMethod},
};

fn simple_profile_factory(name: &str, path_id: &str) -> Profile {
    Profile::new(
        name,
        PathBuf::from(format!("C:\\{path_id}\\src")),
        PathBuf::from(format!("C:\\{path_id}\\dst")),
        PathBuf::from(format!("C:\\{path_id}\\restore")),
        NameMethod::WithDate,
        BackupMethod::All,
    )
}

pub fn mock_profiles(n: usize) -> Vec<Profile> {
    let mut rtn = Vec::new();
    for i in 0..n {
        rtn.push(simple_profile_factory(
            &format!("New{i}"),
            &format!("new{i}"),
        ));
    }

    rtn
}

#[cfg(test)]
mod tests {
    use std::{ffi::OsStr, fs, io, path::Path};

    use super::*;

    use uuid::Uuid;
    use walkdir::WalkDir;

    use crate::app::{
        error_response::ErrorResponse, file::FileError,
        profile::service::ProfileServiceError::CommonError,
    };

    use serde::{Deserialize, Serialize};
    use specta::Type;

    use crate::app::json_i64_compat;

    fn bak_path(source_name: &OsStr, dst_dir: &Path, index: usize) -> PathBuf {
        let mut filename = source_name.to_os_string();
        filename.push(format!(".{index}"));

        dst_dir.join(filename)
    }

    #[derive(Debug)]
    enum LFileError {
        CommonError(String),
    }
    impl LFileError {
        pub fn cant_file_name(path: &Path) -> Self {
            Self::CommonError(format!("Couldn't retrieve file name: {}", path.display()))
        }
    }

    impl From<io::Error> for LFileError {
        fn from(value: io::Error) -> Self {
            Self::CommonError(format!("Failed to file manipulation: {}", value))
        }
    }

    trait PathExt {
        fn filename_or_err(&self) -> Result<&OsStr, LFileError>;
    }

    impl PathExt for Path {
        fn filename_or_err(&self) -> Result<&OsStr, LFileError> {
            self.file_name().ok_or(LFileError::cant_file_name(self))
        }
    }

    // Rename dst_dir/base_name.1 ~ base.name.max to backward, as long as dst is empty (for example, .3 will be renamed to .4 if .4 doesn't exist)
    fn rename_forward(base_name: &Path, dst_dir: &Path, max: usize) -> Result<(), LFileError> {
        // Try to rename forward
        for i in (1..=max).rev() {
            if i == max {
                continue;
            } else {
                let dst = bak_path(base_name.filename_or_err()?, dst_dir, i + 1);
                let src = bak_path(base_name.filename_or_err()?, dst_dir, i);
                if !dst.exists() && src.exists() {
                    fs::rename(src, dst)?;
                }
            }
        }
        Ok(())
    }

    fn take_bak_safe(source: &Path, dst_dir: &Path, max: usize) -> Result<(), LFileError> {
        // Try to rename backward, to recover from pervious rename failure
        rename_forward(source, dst_dir, max)?;
        let destination = bak_path(source.filename_or_err()?, dst_dir, 1);
        if destination.exists() {
            let oldest = bak_path(source.filename_or_err()?, dst_dir, max);
            fs::remove_file(oldest)?;
            rename_forward(source, dst_dir, max)?;
        }

        fs::copy(source, destination)?;
        Ok(())
    }

    #[test]
    fn test_dev() {
        let test_root = PathBuf::from(r"C:\Users\spoon\Dev\Tauri\test_dir");
        println!("{:?}", test_root);
        println!("{:?}", test_root.parent());

        let test_temp_foo = test_root.join("test_temp").join("foo.txt");
        let test_temp_bak_dir = test_root.join("test_temp").join("bak");
        take_bak_safe(&test_temp_foo, &test_temp_bak_dir, 5).unwrap();

        // for entry in WalkDir::new(test_root) {
        //     let entry = entry.unwrap();
        //     println!("{}", entry.path().display());
        // }
    }

    #[derive(Debug, Clone, Deserialize, Serialize, Type)]
    struct WithSample {
        name: String,
        #[specta(type = String)]
        #[serde(with = "json_i64_compat")]
        created_at: i64,
    }

    #[test]
    fn test_into_error_response() {
        let converted: ErrorResponse = FileError::PathNotUtf8Error.into();
        println!("{}", converted);
        println!("{}", serde_json::to_string(&converted).unwrap());
    }

    #[test]
    fn test_serde_serde_with() {
        let sample_data = WithSample {
            name: "foo".to_string(),
            created_at: 98492289742,
        };

        let json_str = serde_json::to_string(&sample_data).unwrap();
        println!("{json_str}");
        let desered: WithSample = serde_json::from_str(&json_str).unwrap();
        println!("{desered:?}");
    }

    #[test]
    fn test_serialize() {
        let profile = simple_profile_factory("New", "new");

        println!("{}", serde_json::to_string(&profile).unwrap());
    }

    #[test]
    fn test_dev_generate_test_data() {
        let count = 30;

        let ids = (0..count)
            .map(|_| Uuid::new_v4())
            .map(|uid| format!("'{}'", uid))
            .collect::<Vec<_>>()
            .join(",\r\n");

        let result = format!(
            r"
            let uuidv4s = [
              {}
            ]
            ",
            ids
        );

        println!("{result}");
    }
}
