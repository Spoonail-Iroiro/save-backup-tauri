use std::io::Write;

#[test]
#[ignore = "Creates persistent directory"]
fn test_atomic_write() {
    let dir = tempfile::Builder::new() //
        .disable_cleanup(true)
        .tempdir()
        .unwrap();
    println!("{:?}", dir);
    let mut tempf = tempfile::Builder::new() //
        .tempfile_in(&dir)
        .unwrap();

    tempf.write_all("Hello, world!".as_bytes()).unwrap();
    tempf.persist(dir.path().join("contents.txt")).unwrap();
}
