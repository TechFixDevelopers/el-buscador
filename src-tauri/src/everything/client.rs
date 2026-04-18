//! Ergonomic wrapper over the raw FFI.
//!
//! # Thread safety
//!
//! Everything.dll has PROCESS-GLOBAL state: `Everything_SetSearchW` and
//! `Everything_QueryW` affect the whole process, not an instance. Concurrent
//! calls to `search()` from multiple threads corrupt each other's queries.
//!
//! In elBuscador, serialization is enforced at the `SearchSession` layer
//! (only one query in flight at a time). If you hold a bare `EverythingClient`
//! and call it from multiple tasks concurrently, wrap it in a Mutex or
//! serialize access another way.

use std::path::Path;
use crate::everything::ffi::{EverythingDll, FfiError};

#[derive(Debug, Clone)]
pub struct FileHit {
    pub path: String,
    pub name: String,
}

#[derive(Debug)]
pub struct EverythingClient {
    dll: EverythingDll,
}

impl EverythingClient {
    pub fn new(dll_path: impl AsRef<Path>) -> Result<Self, FfiError> {
        let dll = EverythingDll::load(dll_path)?;
        Ok(Self { dll })
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<FileHit>, FfiError> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        self.dll.set_search(query)?;
        self.dll.query(true)?;
        let cap = limit.min(u32::MAX as usize) as u32;
        let count = self.dll.num_results().min(cap);
        let mut hits = Vec::with_capacity(count as usize);
        for i in 0..count {
            let path = self.dll.result_full_path(i)?;
            let name = Path::new(&path)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.clone());
            hits.push(FileHit { path, name });
        }
        Ok(hits)
    }
}
