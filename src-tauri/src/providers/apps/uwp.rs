//! UWP app discovery via PowerShell's `Get-StartApps`.
//!
//! This runs ONCE at app startup to enumerate every Start-menu-visible app
//! (including UWP packages and classic shortcuts). We keep only the entries
//! whose `AppID` looks like a UWP AUMID (contains a `!` separating package
//! family name from entry point). Classic Win32 shortcuts are already covered
//! by `start_menu::scan_start_menu()`.

use crate::providers::apps::start_menu::{AppEntry, AppKind};
use serde::Deserialize;
use std::process::Command;

#[derive(Debug, Deserialize)]
struct RawEntry {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "AppID")]
    app_id: String,
}

/// Run `powershell -NoProfile -Command "Get-StartApps | ConvertTo-Json"` and
/// parse the result. Returns an empty Vec on any error (logged to stderr).
pub fn scan_uwp() -> Vec<AppEntry> {
    let output = match Command::new("powershell")
        .args(["-NoProfile", "-Command", "Get-StartApps | ConvertTo-Json -Compress"])
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            eprintln!("[elbuscador] uwp scan: powershell failed: {e}");
            return Vec::new();
        }
    };
    if !output.status.success() {
        eprintln!("[elbuscador] uwp scan: powershell exit {}", output.status);
        return Vec::new();
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Get-StartApps returns a single object when only one entry, otherwise an array.
    let raw: Vec<RawEntry> = serde_json::from_str(&stdout)
        .or_else(|_| serde_json::from_str::<RawEntry>(&stdout).map(|e| vec![e]))
        .unwrap_or_default();

    raw.into_iter()
        .filter(|e| e.app_id.contains('!')) // UWP AUMID pattern: `<family>!<entry>`
        .map(|e| AppEntry {
            name: e.name,
            launch_target: e.app_id,
            kind: AppKind::Uwp,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_returns_some_uwp_entries() {
        let apps = scan_uwp();
        assert!(!apps.is_empty(), "expected at least one UWP app on a real Windows machine");
        assert!(
            apps.iter().all(|a| a.kind == AppKind::Uwp),
            "all entries should be UWP kind"
        );
        assert!(
            apps.iter().all(|a| a.launch_target.contains('!')),
            "every UWP entry should carry a valid AUMID"
        );
    }
}
