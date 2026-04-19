//! Process-wide shared state injected into Tauri commands.

use crate::frequency::FrequencyStore;
use crate::icons::IconCache;
use crate::launcher::executor::Executor;
use crate::search::session::SearchSession;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct AppState {
    pub session: Arc<SearchSession>,
    pub executor: Executor,
    pub frequency: Arc<Mutex<FrequencyStore>>,
    pub frequency_path: PathBuf,
    pub icons: Arc<IconCache>,
}
