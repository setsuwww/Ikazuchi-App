use std::fs;

use tempfile::tempdir;

use crate::engine::file_writer::write_text_file;

#[test]
fn writes_new_file() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("output.js");

    let result = write_text_file(path.to_str().unwrap(), "console.log('hello');", false).unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), "console.log('hello');");
    assert_eq!(result.size, 21);
}

#[test]
fn rejects_existing_file_without_overwrite() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("output.js");

    fs::write(&path, "original").unwrap();

    let result = write_text_file(path.to_str().unwrap(), "replacement", false);

    assert!(result.is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "original");
}

#[test]
fn atomically_replaces_existing_file() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("output.js");

    fs::write(&path, "original").unwrap();

    write_text_file(path.to_str().unwrap(), "optimized", true).unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), "optimized");
}

#[test]
fn rejects_missing_output_directory() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("missing/output.js");

    let result = write_text_file(path.to_str().unwrap(), "content", false);

    assert!(result.is_err());
}
