use elbuscador_lib::launcher::executor::Executor;
use std::env::temp_dir;
use std::fs;

#[test]
fn launches_a_text_file_without_error() {
    let path = temp_dir().join("elbuscador_launcher_test.txt");
    fs::write(&path, b"hello").expect("write tmp file");
    let result = Executor::new().launch(&path.to_string_lossy());
    assert!(result.is_ok(), "launch failed: {:?}", result.err());
    let _ = fs::remove_file(&path);
}
