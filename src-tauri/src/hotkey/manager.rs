//! Registers a global hotkey with a fallback chain and toggles the main window.

use tauri::{AppHandle, Manager, PhysicalPosition, Runtime};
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
            position_on_cursor_monitor(&win);
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

fn position_on_cursor_monitor<R: Runtime>(win: &tauri::WebviewWindow<R>) {
    let cursor = match cursor_screen_position() {
        Some(p) => p,
        None => return,
    };
    let monitors = match win.available_monitors() {
        Ok(ms) => ms,
        Err(_) => return,
    };
    let target = monitors.into_iter().find(|m| {
        let pos = m.position();
        let size = m.size();
        cursor.0 >= pos.x
            && cursor.0 < pos.x + size.width as i32
            && cursor.1 >= pos.y
            && cursor.1 < pos.y + size.height as i32
    });
    let Some(monitor) = target else { return };
    let size = monitor.size();
    let origin = monitor.position();
    let scale = monitor.scale_factor();
    let win_width = (720.0 * scale) as i32;
    let x = origin.x + (size.width as i32 - win_width) / 2;
    let y = origin.y + (size.height as f64 * 0.30) as i32;
    let _ = win.set_position(PhysicalPosition { x, y });
}

/// Return the cursor position in SCREEN coordinates (across all monitors).
fn cursor_screen_position() -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT { x: 0, y: 0 };
    let ok = unsafe { GetCursorPos(&mut pt) };
    if ok != 0 { Some((pt.x, pt.y)) } else { None }
}
