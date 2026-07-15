pub fn split_into_parts(backup_name: &str) -> Option<Vec<&str>> {
    let parts: Vec<_> = backup_name.split("__").collect();

    Some(parts)
}
