use elbuscador_lib::icons::IconCache;
use elbuscador_lib::providers::files::FileProvider;
use elbuscador_lib::search::provider::Provider;
use serial_test::serial;
use std::path::PathBuf;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

fn dll_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("native")
        .join("Everything64.dll")
}

#[tokio::test]
#[serial]
async fn file_provider_returns_results() {
    let icons = Arc::new(IconCache::new());
    let provider = FileProvider::new(dll_path(), icons).expect("init");
    let results = provider.search(
        Arc::from("notepad"),
        CancellationToken::new(),
    ).await;
    assert!(!results.is_empty());
    assert_eq!(provider.name(), "files");
}
