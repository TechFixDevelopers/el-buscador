//! Tauri IPC commands exposed to the frontend.

use crate::search::ranker::Ranker;
use crate::search::result::SearchResult;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

const RESULT_LIMIT: usize = 50;

#[tauri::command]
pub async fn search(query: String, state: State<'_, AppState>) -> Result<Vec<SearchResult>, String> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }
    let raw = state.session.search(Arc::from(query.as_str())).await;
    let ranker = Ranker::new();
    Ok(ranker.rank(&query, raw, RESULT_LIMIT))
}

#[tauri::command]
pub async fn launch(path: String, state: State<'_, AppState>) -> Result<(), String> {
    state.executor.launch(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}
