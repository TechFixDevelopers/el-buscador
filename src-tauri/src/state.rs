//! Process-wide shared state injected into Tauri commands.

use crate::launcher::executor::Executor;
use crate::search::session::SearchSession;
use std::sync::Arc;

pub struct AppState {
    pub session: Arc<SearchSession>,
    pub executor: Executor,
}
