use elbuscador_lib::everything::client::EverythingClient;
use serial_test::serial;
use std::path::PathBuf;

fn dll_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("native")
        .join("Everything64.dll")
}

#[test]
#[serial]
fn client_returns_vec_of_results() {
    let client = EverythingClient::new(dll_path()).expect("init client");
    let results = client.search("notepad", 10).expect("search");
    assert!(!results.is_empty(), "expected results");
    assert!(results.len() <= 10, "limit should cap results");
    let first = &results[0];
    assert!(!first.path.is_empty());
    assert!(!first.name.is_empty());
}
