pub fn split_into_parts(backup_name: &str, max: usize) -> Option<Vec<&str>> {
    let parts: Vec<_> = backup_name.splitn(max, "__").collect();

    Some(parts)
}
