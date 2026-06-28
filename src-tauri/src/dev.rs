#[cfg(test)]
mod tests {
    use crate::profile::Profile;

    use super::*;
    use uuid::Uuid;

    #[test]
    fn test_dev() {
        let profile = Profile::new("New profile");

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
