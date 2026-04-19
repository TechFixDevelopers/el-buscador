pub mod commands;
pub mod everything;
pub mod frequency;
pub mod icons;
pub mod search;
pub mod providers;
pub mod launcher;
pub mod hotkey;
pub mod state;

use tauri_plugin_autostart::{MacosLauncher, ManagerExt as AutostartManagerExt};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .setup(|app| {
            use std::sync::Arc;
            use crate::providers::files::FileProvider;
            use crate::providers::apps::AppsProvider;
            use crate::search::provider::Provider;
            use crate::search::orchestrator::Orchestrator;
            use crate::search::session::SearchSession;
            use crate::launcher::executor::Executor;
            use crate::state::AppState;
            use crate::frequency::FrequencyStore;
            use tokio::sync::Mutex;
            use tauri::Manager;

            // Production: DLL lives next to the exe in native/ (placed by NSIS hook).
            // Dev: fall back to CARGO_MANIFEST_DIR/native/ where the file sits on disk.
            let exe_dll = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                .map(|d| d.join("native").join("Everything64.dll"))
                .filter(|p| p.exists());
            let dev_dll = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("native")
                .join("Everything64.dll");
            let dll_path = exe_dll.unwrap_or(dev_dll);

            let icons = Arc::new(crate::icons::IconCache::new());

            let file_provider: Arc<dyn Provider> = Arc::new(
                FileProvider::new(&dll_path, icons.clone()).expect("init FileProvider")
            );
            let apps_provider: Arc<dyn Provider> = Arc::new(AppsProvider::new(icons.clone()));
            let orchestrator = Arc::new(Orchestrator::new(vec![file_provider, apps_provider]));
            let session = Arc::new(SearchSession::new(orchestrator));
            let executor = Executor::new();

            let frequency_path = app.path()
                .app_local_data_dir()
                .expect("resolve LocalAppData dir")
                .join("frequency.json");
            let frequency = Arc::new(Mutex::new(FrequencyStore::load(&frequency_path)));

            app.manage(AppState { session, executor, frequency, frequency_path, icons: icons.clone() });

            use window_vibrancy::apply_acrylic;

            if let Some(win) = app.get_webview_window("main") {
                // Tint: near-black translucent — matches dark theme. On light theme we still
                // look OK because acrylic composites with the desktop behind it.
                if let Err(e) = apply_acrylic(&win, Some((18, 18, 18, 125))) {
                    log::warn!("apply_acrylic failed: {e}. Falling back to opaque background.");
                }
            }

            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::TrayIconBuilder;

            crate::hotkey::manager::register(app.handle())
                .expect("register hotkey");

            let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit])?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("elBuscador")
                .on_menu_event(|app, event| {
                    if event.id == "quit" {
                        app.exit(0);
                    }
                })
                .build(app)?;

            // Enable autostart on first launch. No-op if already enabled.
            let autostart = app.autolaunch();
            if let Ok(false) = autostart.is_enabled() {
                if let Err(e) = autostart.enable() {
                    log::warn!("autostart enable failed: {e}");
                } else {
                    log::info!("autostart enabled");
                }
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            crate::commands::search,
            crate::commands::launch,
            crate::commands::hide_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
