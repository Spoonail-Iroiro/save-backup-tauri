use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, Write},
    path::PathBuf,
};

use tempfile::NamedTempFile;

#[test]
fn test_tempfile() {
    let mut tempf = NamedTempFile::new().unwrap();
    println!("Tempfile created: {}", tempf.path().display());
    tempf.write_all(b"Hello, World!").unwrap();
    tempf.seek(io::SeekFrom::Start(0)).unwrap();
    let mut buf = String::new();
    tempf.read_to_string(&mut buf).unwrap();
    println!("Written: {}", buf);
}

#[test]
fn test_file_options() {
    let target_path = PathBuf::from(r"C:\Users\spoon\Dev\Tauri\test_dir\test_temp\new.txt");
    // Uncomment this line if you want repeatitive calls of this sample to succeed
    // let _ = std::fs::remove_file(&target_path);

    {
        let result = OpenOptions::new() //
            .create_new(true)
            .write(true)
            .open(&target_path);
        let Ok(mut file) = result else {
            println!("Failed to open file: {:?}", result);
            return;
        };
        let result = file.write_all(b"New file!");
        if result.is_err() {
            println!("Failed to write file: {:?}", result);
            return;
        }
    }
}

#[test]
fn test_file_write() {
    let target_path = PathBuf::from(r"C:\Users\spoon\Dev\Tauri\test_dir\test_temp\foo.txt");
    let content = String::from("foofoo2");

    {
        let result = File::create(&target_path);

        let Ok(mut file) = result else {
            println!("Failed to open file: {:?}", result);
            return;
        };
        let result = file.write_all(content.as_bytes());
        if result.is_err() {
            println!("Failed to write file: {:?}", result);
            return;
        }
    }

    println!(
        "Written content: {}",
        std::fs::read_to_string(target_path).unwrap()
    );
}

#[test]
fn test_file_read() {
    let target_path = PathBuf::from(r"C:\Users\spoon\Dev\Tauri\test_dir\test1\foo.txt");
    // let target_path = PathBuf::from(r"C:\Users\spoon\Dev\Tauri\test_dir\test1\bar.txt"); // Will error on opening file
    // let target_path = PathBuf::from(r"C:\Users\spoon\Dev\Tauri\test_dir\test1\savebak_icon.png"); // Will error on reading file

    let mut content = String::new();

    {
        let result = File::open(&target_path);
        let Ok(mut file) = result else {
            println!("Failed to open file: {:?}", result);
            return;
        };
        let result = file.read_to_string(&mut content);
        if result.is_err() {
            println!("Failed to read file: {:?}", result);
            return;
        }
    }

    println!("File content is [{}]", content);
}
