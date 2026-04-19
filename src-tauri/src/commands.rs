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
        return Ok(top_frequent(&state).await);
    }
    let raw = state.session.search(Arc::from(query.as_str())).await;
    let freq = state.frequency.lock().await;
    let ranker = Ranker::with_frequency(&freq);
    Ok(ranker.rank(&query, raw, RESULT_LIMIT))
}

/// On empty query, return the top 10 most-frequently-launched items. If frequency
/// store is empty (first run), return an empty list.
async fn top_frequent(state: &State<'_, AppState>) -> Vec<SearchResult> {
    let freq = state.frequency.lock().await;
    let top = freq.top_n(10);
    drop(freq);
    top.into_iter()
        .filter_map(|(id, _)| synthetic_result(&id))
        .collect()
}

/// Reconstruct a minimal SearchResult from a known id.
/// - `file:<path>` → File kind
/// - `app:lnk:<path>` → App kind
/// - `app:uwp:<aumid>` → App kind
fn synthetic_result(id: &str) -> Option<SearchResult> {
    use crate::search::result::ResultKind;
    if let Some(path) = id.strip_prefix("file:") {
        let name = std::path::Path::new(path)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        return Some(SearchResult {
            id: id.to_string(),
            kind: ResultKind::File,
            name,
            path: path.to_string(),
            score: 1.0,
        });
    }
    if let Some(path) = id.strip_prefix("app:lnk:") {
        let name = std::path::Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        return Some(SearchResult {
            id: id.to_string(),
            kind: ResultKind::App,
            name,
            path: path.to_string(),
            score: 1.0,
        });
    }
    if let Some(aumid) = id.strip_prefix("app:uwp:") {
        let name = aumid.split('!').next().unwrap_or(aumid).to_string();
        return Some(SearchResult {
            id: id.to_string(),
            kind: ResultKind::App,
            name,
            path: aumid.to_string(),
            score: 1.0,
        });
    }
    None
}

#[tauri::command]
pub async fn launch(
    id: String,
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.executor.launch_by_id(&id, &path).map_err(|e| e.to_string())?;
    let mut freq = state.frequency.lock().await;
    freq.increment(&id);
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
