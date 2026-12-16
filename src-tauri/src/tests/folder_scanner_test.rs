use std::fs;

use tempfile::tempdir;

use crate::engine::folder_scanner::scan_folder;

#[test]
fn scans_supported_files_recursively() {
    let temp = tempdir().unwrap();

    let nested = temp.path().join("src/components");
    fs::create_dir_all(&nested).unwrap();

    fs::write(temp.path().join("index.html"), "<h1>Hello</h1>").unwrap();
    fs::write(nested.join("Button.vue"), "<template></template>").unwrap();
    fs::write(temp.path().join("notes.md"), "# Notes").unwrap();

    let result = scan_folder(temp.path().to_str().unwrap()).unwrap();

    assert_eq!(result.len(), 2);
    assert!(result.iter().any(|path| path.ends_with("index.html")));
    assert!(result.iter().any(|path| path.ends_with("Button.vue")));
}

#[test]
fn rejects_non_directory_paths() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("app.js");

    fs::write(&file, "const app = true;").unwrap();

    let result = scan_folder(file.to_str().unwrap());

    assert!(result.is_err());
}
