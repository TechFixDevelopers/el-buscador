use elbuscador_lib::everything::ffi::EverythingDll;
use std::path::PathBuf;

fn dll_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("native")
        .join("Everything64.dll")
}

#[test]
fn loads_everything_dll() {
    let result = EverythingDll::load(dll_path());
    assert!(result.is_ok(), "DLL load failed: {:?}", result.err());
}
