//! Raw FFI bindings to Everything.dll.
//!
//! All functions are unsafe — callers must ensure the DLL is loaded
//! and Everything service is running.

use libloading::Library;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FfiError {
    #[error("failed to load Everything DLL: {0}")]
    LoadFailed(#[from] libloading::Error),
}

pub struct EverythingDll {
    _lib: Library,
}

impl EverythingDll {
    /// Load Everything.dll from the given path.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, FfiError> {
        let lib = unsafe { Library::new(path.as_ref())? };
        Ok(Self { _lib: lib })
    }
}
