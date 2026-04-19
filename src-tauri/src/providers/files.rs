//! File search provider backed by Everything SDK.
//!
//! # Send + Sync note
//!
//! `libloading::Library` is NOT `Send` on Windows, which propagates through
//! `EverythingDll` → `EverythingClient` → `FileProvider`.  The `Provider`
//! trait requires `Send + Sync`, so we wrap the client in a
//! `tokio::sync::Mutex`.  The `SearchSession` layer already serialises
//! concurrent callers to one query at a time; this inner Mutex is therefore
//! a defensive belt-and-suspenders measure, not a performance concern.

use crate::everything::client::EverythingClient;
use crate::everything::ffi::FfiError;
use crate::icons::IconCache;
use crate::search::provider::Provider;
use crate::search::result::{ResultKind, SearchResult};
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

const RESULT_LIMIT: usize = 50;

pub struct FileProvider {
    client: Mutex<EverythingClient>,
    icons: Arc<IconCache>,
}

impl FileProvider {
    pub fn new(dll_path: impl AsRef<Path>, icons: Arc<IconCache>) -> Result<Self, FfiError> {
        Ok(Self {
            client: Mutex::new(EverythingClient::new(dll_path)?),
            icons,
        })
    }
}

#[async_trait]
impl Provider for FileProvider {
    fn name(&self) -> &'static str { "files" }

    async fn search(
        &self,
        query: Arc<str>,
        token: CancellationToken,
    ) -> Vec<SearchResult> {
        if token.is_cancelled() {
            return Vec::new();
        }
        let client = self.client.lock().await;
        let hits = match client.search(&query, RESULT_LIMIT) {
            Ok(h) => h,
            Err(_) => return Vec::new(),
        };
        drop(client);
        if token.is_cancelled() {
            return Vec::new();
        }
        hits.into_iter().enumerate().map(|(i, hit)| {
            let kind = if PathBuf::from(&hit.path).is_dir() {
                ResultKind::Folder
            } else {
                ResultKind::File
            };
            let icon = match kind {
                ResultKind::Folder => self.icons.icon_for_folder(),
                ResultKind::File => {
                    let ext = PathBuf::from(&hit.path)
                        .extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.to_string())
                        .unwrap_or_default();
                    if ext.is_empty() { None } else { self.icons.icon_for_extension(&ext) }
                }
                _ => None,
            };
            SearchResult {
                id: format!("file:{}", hit.path),
                kind,
                name: hit.name,
                path: hit.path,
                // Naive descending score by index — ranker will recompute.
                score: 1.0 - (i as f32 / RESULT_LIMIT as f32),
                icon: icon.map(|a| (*a).clone()),
            }
        }).collect()
    }
}
