use elbuscador_lib::everything::ffi::EverythingDll;
use serial_test::serial;
use std::path::PathBuf;

fn dll_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("native")
        .join("Everything64.dll")
}

#[test]
#[serial]
fn loads_everything_dll() {
    let result = EverythingDll::load(dll_path());
    assert!(result.is_ok(), "DLL load failed: {:?}", result.err());
}

#[test]
#[serial]
fn simple_query_returns_results() {
    let dll = EverythingDll::load(dll_path()).expect("load DLL");
    dll.set_search("notepad").expect("set search");
    dll.query(true).expect("query");
    let count = dll.num_results();
    assert!(count > 0, "expected at least one result for 'notepad'");
}

#[test]
#[serial]
fn retrieves_result_full_paths() {
    let dll = EverythingDll::load(dll_path()).expect("load DLL");
    dll.set_search("notepad.exe").expect("set search");
    dll.query(true).expect("query");
    let count = dll.num_results();
    assert!(count > 0);
    let path = dll.result_full_path(0).expect("get result");
    assert!(path.to_lowercase().contains("notepad.exe"), "path was: {}", path);
}

#[test]
#[serial]
fn unicode_query_does_not_crash() {
    let dll = EverythingDll::load(dll_path()).expect("load DLL");
    // Spanish accents, special chars, emoji — must not panic or corrupt memory
    for query in &["año", "informe_2025", "test (copy)", "café ☕"] {
        dll.set_search(query).expect("set search");
        dll.query(true).expect("query");
        let _count = dll.num_results();
        // No assertion on count — just ensures no crash
    }
}
