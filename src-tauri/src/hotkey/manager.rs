//! Registers a global hotkey with a fallback chain and toggles the main window.

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const FALLBACKS: &[&str] = &["Alt+Space", "Ctrl+Space", "Super+Shift+Space"];

pub fn register<R: Runtime>(app: &AppHandle<R>) -> Result<&'static str, String> {
    let gs = app.global_shortcut();
    for combo in FALLBACKS {
        let parsed: Shortcut = match combo.parse() {
            Ok(s) => s,
            Err(_) => continue,
        };
        let app_handle = app.clone();
        let registered = gs.on_shortcut(parsed, move |_app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                toggle_window(&app_handle);
            }
        });
        if registered.is_ok() {
            log::info!("Registered global shortcut: {}", combo);
            return Ok(combo);
        }
    }
    Err("All hotkey fallbacks failed".to_string())
}

fn toggle_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}
