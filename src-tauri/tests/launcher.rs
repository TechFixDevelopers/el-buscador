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

#[test]
fn launch_by_id_dispatches_file_prefix() {
    use std::env::temp_dir;
    use std::fs;
    let path = temp_dir().join("elbuscador_dispatch_test.txt");
    fs::write(&path, b"hi").expect("write tmp");
    let path_str = path.to_string_lossy().into_owned();
    let id = format!("file:{}", path_str);
    let result = Executor::new().launch_by_id(&id, &path_str);
    assert!(result.is_ok(), "launch_by_id(file:...) failed: {:?}", result.err());
    let _ = fs::remove_file(&path);
}
