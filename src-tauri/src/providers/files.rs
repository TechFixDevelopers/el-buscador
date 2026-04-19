//! File search provider backed by Everything SDK.

use crate::everything::client::EverythingClient;
use crate::everything::ffi::FfiError;
use crate::search::provider::Provider;
use crate::search::result::{ResultKind, SearchResult};
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

const RESULT_LIMIT: usize = 50;

#[derive(Debug)]
pub struct FileProvider {
    client: EverythingClient,
}

impl FileProvider {
    pub fn new(dll_path: impl AsRef<Path>) -> Result<Self, FfiError> {
        Ok(Self { client: EverythingClient::new(dll_path)? })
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
        let hits = match self.client.search(&query, RESULT_LIMIT) {
            Ok(h) => h,
            Err(_) => return Vec::new(),
        };
        if token.is_cancelled() {
            return Vec::new();
        }
        hits.into_iter().enumerate().map(|(i, hit)| {
            let kind = if PathBuf::from(&hit.path).is_dir() {
                ResultKind::Folder
            } else {
                ResultKind::File
            };
            SearchResult {
                id: format!("file:{}", hit.path),
                kind,
                name: hit.name,
                path: hit.path,
                // Naive descending score by index — ranker will recompute.
                score: 1.0 - (i as f32 / RESULT_LIMIT as f32),
            }
        }).collect()
    }
}
