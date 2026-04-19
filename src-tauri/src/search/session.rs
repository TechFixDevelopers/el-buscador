//! Per-session query state — auto-cancels previous query when a new one starts.
//!
//! Typing "i", "in", "inf", "info" fires four queries in rapid succession.
//! Without cancellation, the earlier (slower) results can arrive after the
//! latest ones and pollute the UI. This session wrapper ensures exactly one
//! query is in flight at any given moment: when `search()` is called with a
//! new query, the previous query's `CancellationToken` is cancelled.

use crate::search::orchestrator::Orchestrator;
use crate::search::result::SearchResult;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

pub struct SearchSession {
    orchestrator: Arc<Orchestrator>,
    current_token: Mutex<Option<CancellationToken>>,
}

impl SearchSession {
    pub fn new(orchestrator: Arc<Orchestrator>) -> Self {
        Self { orchestrator, current_token: Mutex::new(None) }
    }

    pub async fn search(&self, query: Arc<str>) -> Vec<SearchResult> {
        let new_token = CancellationToken::new();
        {
            let mut guard = self.current_token.lock().await;
            if let Some(prev) = guard.take() {
                prev.cancel();
            }
            *guard = Some(new_token.clone());
        }
        self.orchestrator.search(query, new_token).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::provider::Provider;
    use crate::search::result::{ResultKind, SearchResult};
    use async_trait::async_trait;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    struct CountingProvider { calls: Arc<AtomicUsize> }

    #[async_trait]
    impl Provider for CountingProvider {
        fn name(&self) -> &'static str { "count" }
        async fn search(&self, q: Arc<str>, t: CancellationToken) -> Vec<SearchResult> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            tokio::select! {
                _ = t.cancelled() => Vec::new(),
                _ = tokio::time::sleep(Duration::from_millis(100)) => vec![SearchResult{
                    id: q.to_string(),
                    kind: ResultKind::File,
                    name: q.to_string(),
                    path: q.to_string(),
                    score: 1.0,
                    icon: None,
                }]
            }
        }
    }

    #[tokio::test]
    async fn concurrent_searches_cancel_previous() {
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Arc::new(CountingProvider { calls: calls.clone() });
        let orch = Arc::new(Orchestrator::new(vec![provider]));
        let session = Arc::new(SearchSession::new(orch));

        let s1 = session.clone();
        let h1 = tokio::spawn(async move { s1.search(Arc::from("first")).await });
        tokio::time::sleep(Duration::from_millis(20)).await;
        let r2 = session.search(Arc::from("second")).await;

        let r1 = h1.await.unwrap();
        assert!(r1.is_empty(), "first query should have been cancelled");
        assert_eq!(r2.len(), 1, "second query should complete");
        assert_eq!(r2[0].path, "second");
    }
}
