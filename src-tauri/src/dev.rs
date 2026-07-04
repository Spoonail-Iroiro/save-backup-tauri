use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::app::{json_i64_compat, profile::Profile};

pub fn mock_profiles(n: usize) -> Vec<Profile> {
    let mut rtn = Vec::new();

    rtn.push(Profile::new("New1", PathBuf::from("C:\\test1")));
    rtn.push(Profile::new("New2", PathBuf::from("C:\\test1")));
    rtn.push(Profile::new("New3", PathBuf::from("C:\\test1")));

    rtn
}

#[derive(Debug, Clone, Deserialize, Serialize, Type)]
struct WithSample {
    name: String,
    #[specta(type = String)]
    #[serde(with = "json_i64_compat")]
    created_at: i64,
}

#[cfg(test)]
mod tests {
    use std::{path::PathBuf, sync::Mutex};

    // use super::*;
    use uuid::Uuid;

    use crate::{
        app::{
            error_response::ErrorResponse, file::FileError, profile::Profile,
            profile_service::ProfileService,
        },
        dev::WithSample,
    };

    #[test]
    fn test_into_error_response() {
        let converted: ErrorResponse = FileError::PathNotUtf8Error.into();
        println!("{}", converted);
        println!("{}", serde_json::to_string(&converted).unwrap());
    }

    #[test]
    fn test_dev() {}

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
    fn test_profile_service() {
        let mut service = Mutex::new(ProfileService::new());
        let mut profile = Profile::new("New", PathBuf::from("C:\\somepath"));
        {
            let service = service.get_mut().unwrap();

            while let Err(failed) = service.add(profile) {
                profile = Profile::new_with_new_id(failed.0);
            }

            println!("{}", service.profiles.len());
        }
    }

    #[test]
    fn test_serialize() {
        let dummy_path = PathBuf::from("C:\\path\\to\\dummy\\dir");
        let profile = Profile::new("New profile", dummy_path);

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
