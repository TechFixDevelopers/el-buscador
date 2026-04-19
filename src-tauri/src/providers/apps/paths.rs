//! Resolves the per-user and all-users Start Menu root paths.

use std::path::PathBuf;

/// Per-user Start Menu: `%AppData%\Microsoft\Windows\Start Menu\Programs`
pub fn user_start_menu() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|v| {
        PathBuf::from(v).join("Microsoft").join("Windows").join("Start Menu").join("Programs")
    })
}

/// All-users Start Menu: `%ProgramData%\Microsoft\Windows\Start Menu\Programs`
pub fn all_users_start_menu() -> Option<PathBuf> {
    std::env::var_os("ProgramData").map(|v| {
        PathBuf::from(v).join("Microsoft").join("Windows").join("Start Menu").join("Programs")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_start_menu_contains_programs_segment() {
        let p = user_start_menu().expect("APPDATA present in test env");
        let s = p.to_string_lossy().to_lowercase();
        assert!(s.contains("microsoft"), "got: {}", s);
        assert!(s.contains("start menu"), "got: {}", s);
        assert!(s.ends_with("programs"), "got: {}", s);
    }

    #[test]
    fn all_users_start_menu_contains_programs_segment() {
        let p = all_users_start_menu().expect("ProgramData present in test env");
        let s = p.to_string_lossy().to_lowercase();
        assert!(s.contains("microsoft"), "got: {}", s);
        assert!(s.ends_with("programs"), "got: {}", s);
    }
}
