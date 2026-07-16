use std::{io::Write, path::Path};

pub fn atomic_write(path: &Path, content: &str) -> std::io::Result<()> {
    let mut tempf = tempfile::Builder::new() //
        .tempfile_in(path.parent().unwrap())?;
    tempf.write_all(content.as_bytes())?;
    tempf.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atomic_write() {
        let tempd = tempfile::Builder::new().tempdir().unwrap();

        let filepath = tempd.path().join("test.txt");

        atomic_write(&filepath, "Hello, World!").unwrap();
        atomic_write(&filepath, "Hello, Foo!").unwrap();

        assert_eq!(std::fs::read_to_string(filepath).unwrap(), "Hello, Foo!");

        let files: Vec<_> = std::fs::read_dir(tempd.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_str().unwrap().to_owned())
            .collect();

        // Tests if no tempfile remains
        assert_eq!(files, ["test.txt"]);
    }
}
