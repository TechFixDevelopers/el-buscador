//! Scans `.lnk` shortcuts under the Start Menu roots and returns them as AppEntry records.

use crate::providers::apps::paths::{all_users_start_menu, user_start_menu};
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppKind {
    /// A `.lnk` shortcut — launch by opening the file with the shell.
    Shortcut,
    /// A UWP app — launch via `shell:AppsFolder\<aumid>`.
    Uwp,
}

#[derive(Debug, Clone)]
pub struct AppEntry {
    pub name: String,
    /// For Shortcut: full path to the .lnk. For Uwp: the AUMID.
    pub launch_target: String,
    pub kind: AppKind,
}

/// Recursively scan both Start Menu roots for `.lnk` files. Returns entries deduplicated
/// by `launch_target` (absolute path). Preserves the file name without extension as display name.
pub fn scan_start_menu() -> Vec<AppEntry> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for root in [user_start_menu(), all_users_start_menu()].into_iter().flatten() {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(&root).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let path: PathBuf = entry.into_path();
            if path.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("lnk")) != Some(true) {
                continue;
            }
            let name = match path.file_stem().and_then(|s| s.to_str()) {
                Some(n) if !n.is_empty() => n.to_string(),
                _ => continue,
            };
            let target = path.to_string_lossy().into_owned();
            if !seen.insert(target.clone()) {
                continue;
            }
            out.push(AppEntry { name, launch_target: target, kind: AppKind::Shortcut });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_returns_some_known_shortcuts() {
        let apps = scan_start_menu();
        assert!(!apps.is_empty(), "expected at least one Start Menu entry on a real Windows machine");
        let has_shortcuts = apps.iter().all(|a| a.kind == AppKind::Shortcut);
        assert!(has_shortcuts, "all returned entries should be Shortcut");
    }

    #[test]
    fn scan_deduplicates_by_full_path() {
        let apps = scan_start_menu();
        let mut paths: Vec<&str> = apps.iter().map(|a| a.launch_target.as_str()).collect();
        paths.sort();
        let before = paths.len();
        paths.dedup();
        assert_eq!(before, paths.len(), "duplicate launch_targets returned");
    }
}
