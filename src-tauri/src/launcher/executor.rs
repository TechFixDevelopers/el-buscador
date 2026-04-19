//! Open files / launch apps via Win32 ShellExecuteW.
//!
//! We route based on the result ID prefix:
//! - `file:<path>` → ShellExecuteW on the path
//! - `app:lnk:<path>` → ShellExecuteW on the path (Windows handles `.lnk` natively)
//! - `app:uwp:<aumid>` → ShellExecuteW on `shell:AppsFolder\<aumid>`
//! - anything else: treat as a raw path and try to open it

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

    /// Launch based on result id. `raw_path_fallback` is used when the id has no recognized
    /// prefix — this is the `path` field of the SearchResult.
    pub fn launch_by_id(&self, id: &str, raw_path_fallback: &str) -> Result<(), LaunchError> {
        if let Some(aumid) = id.strip_prefix("app:uwp:") {
            let shell_path = format!("shell:AppsFolder\\{aumid}");
            return self.shell_execute(&shell_path);
        }
        if let Some(path) = id.strip_prefix("app:lnk:") {
            return self.shell_execute(path);
        }
        if let Some(path) = id.strip_prefix("file:") {
            return self.shell_execute(path);
        }
        // Fallback: use the supplied path directly.
        self.shell_execute(raw_path_fallback)
    }

    /// Open a raw filesystem path or shell: URL.
    pub fn launch(&self, path: &str) -> Result<(), LaunchError> {
        self.shell_execute(path)
    }

    fn shell_execute(&self, path: &str) -> Result<(), LaunchError> {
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
        if (result as isize) > 32 {
            Ok(())
        } else {
            Err(LaunchError::ShellExecuteFailed(result as isize))
        }
    }
}
