//! Raw FFI bindings to Everything.dll.
//!
//! All functions are unsafe — callers must ensure the DLL is loaded
//! and Everything service is running.

use libloading::{Library, Symbol};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FfiError {
    #[error("failed to load Everything DLL: {0}")]
    LoadFailed(#[from] libloading::Error),
    #[error("query call to Everything failed")]
    QueryFailed,
    #[error("failed to retrieve result path for index {0}")]
    ResultFailed(u32),
}

type SetSearchWFn = unsafe extern "system" fn(*const u16);
type QueryWFn = unsafe extern "system" fn(i32) -> i32;
type GetNumResultsFn = unsafe extern "system" fn() -> u32;
type GetResultFullPathNameWFn = unsafe extern "system" fn(u32, *mut u16, u32) -> u32;

#[derive(Debug)]
pub struct EverythingDll {
    /// Keeps the DLL loaded for the lifetime of this struct.
    /// All raw function pointers below are valid only while this field lives.
    _lib: Library,
    set_search_w: SetSearchWFn,
    query_w: QueryWFn,
    get_num_results: GetNumResultsFn,
    get_result_full_path_w: GetResultFullPathNameWFn,
}

impl EverythingDll {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, FfiError> {
        unsafe {
            let lib = Library::new(path.as_ref())?;
            let set_search_w: Symbol<SetSearchWFn> = lib.get(b"Everything_SetSearchW\0")?;
            let query_w: Symbol<QueryWFn> = lib.get(b"Everything_QueryW\0")?;
            let get_num_results: Symbol<GetNumResultsFn> = lib.get(b"Everything_GetNumResults\0")?;
            let get_result_full_path_w: Symbol<GetResultFullPathNameWFn> =
                lib.get(b"Everything_GetResultFullPathNameW\0")?;
            let set_search_w = *set_search_w;
            let query_w = *query_w;
            let get_num_results = *get_num_results;
            let get_result_full_path_w = *get_result_full_path_w;
            Ok(Self { _lib: lib, set_search_w, query_w, get_num_results, get_result_full_path_w })
        }
    }

    pub fn set_search(&self, query: &str) -> Result<(), FfiError> {
        let wide: Vec<u16> = query.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { (self.set_search_w)(wide.as_ptr()); }
        Ok(())
    }

    pub fn query(&self, wait: bool) -> Result<(), FfiError> {
        let result = unsafe { (self.query_w)(if wait { 1 } else { 0 }) };
        if result == 0 {
            Err(FfiError::QueryFailed)
        } else {
            Ok(())
        }
    }

    pub fn num_results(&self) -> u32 {
        unsafe { (self.get_num_results)() }
    }

    pub fn result_full_path(&self, index: u32) -> Result<String, FfiError> {
        let mut buf = vec![0u16; 1024];
        let written = unsafe {
            (self.get_result_full_path_w)(index, buf.as_mut_ptr(), buf.len() as u32)
        };
        if written == 0 {
            return Err(FfiError::ResultFailed(index));
        }
        let path = String::from_utf16_lossy(&buf[..written as usize]);
        Ok(path)
    }
}
