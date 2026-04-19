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
        let freq = state.frequency.lock().await;
        return Ok(freq.top_n(10));
    }
    let raw = state.session.search(Arc::from(query.as_str())).await;
    let freq = state.frequency.lock().await;
    let ranker = Ranker::with_frequency(&freq);
    Ok(ranker.rank(&query, raw, RESULT_LIMIT))
}

#[tauri::command]
pub async fn launch(
    result: SearchResult,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.executor.launch_by_id(&result.id, &result.path).map_err(|e| e.to_string())?;
    let mut freq = state.frequency.lock().await;
    freq.record_launch(&result);
    freq.save(&state.frequency_path);
    Ok(())
}

#[tauri::command]
pub async fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}
