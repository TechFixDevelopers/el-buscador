//! Open files / launch apps via Win32 ShellExecuteW.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use thiserror::Error;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

#[derive(Debug, Error)]
pub enum LaunchError {
    #[error("ShellExecuteW returned error code {0}")]
    ShellExecuteFailed(isize),
}

#[derive(Debug, Default)]
pub struct Executor;

impl Executor {
    pub fn new() -> Self { Self }

    pub fn launch(&self, path: &str) -> Result<(), LaunchError> {
        let wide_path: Vec<u16> = OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect();
        let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(std::iter::once(0)).collect();
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                wide_path.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        // ShellExecuteW returns >32 on success; <=32 indicates error.
        if (result as isize) > 32 {
            Ok(())
        } else {
            Err(LaunchError::ShellExecuteFailed(result as isize))
        }
    }
}
