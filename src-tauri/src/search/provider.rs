//! Trait implemented by every search backend.

use crate::search::result::SearchResult;
use async_trait::async_trait;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

#[async_trait]
pub trait Provider: Send + Sync {
    /// A short identifier used for logging and debugging.
    fn name(&self) -> &'static str;

    /// Run the search. The cancellation token is checked between iterations.
    async fn search(
        &self,
        query: Arc<str>,
        token: CancellationToken,
    ) -> Vec<SearchResult>;
}
