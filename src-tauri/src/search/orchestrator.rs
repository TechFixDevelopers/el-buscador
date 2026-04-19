//! Coordinates parallel provider dispatch with cancellation and timeout.

use crate::search::provider::Provider;
use crate::search::result::SearchResult;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

pub struct Orchestrator {
    providers: Vec<Arc<dyn Provider>>,
    timeout: Duration,
}

impl Orchestrator {
    pub fn new(providers: Vec<Arc<dyn Provider>>) -> Self {
        Self { providers, timeout: Duration::from_millis(300) }
    }

    pub async fn search(&self, query: Arc<str>, token: CancellationToken) -> Vec<SearchResult> {
        let mut handles = Vec::new();
        for p in &self.providers {
            let p = p.clone();
            let q = query.clone();
            let t = token.clone();
            handles.push(tokio::spawn(async move { p.search(q, t).await }));
        }
        let mut all = Vec::new();
        for h in handles {
            match timeout(self.timeout, h).await {
                Ok(Ok(results)) => all.extend(results),
                _ => {} // timeout or join error → skip
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::result::ResultKind;
    use async_trait::async_trait;

    struct FakeProvider {
        name: &'static str,
        results: Vec<SearchResult>,
    }

    #[async_trait]
    impl Provider for FakeProvider {
        fn name(&self) -> &'static str { self.name }
        async fn search(&self, _q: Arc<str>, _t: CancellationToken) -> Vec<SearchResult> {
            self.results.clone()
        }
    }

    fn fake(id: &str) -> SearchResult {
        SearchResult {
            id: id.into(),
            kind: ResultKind::File,
            name: id.into(),
            path: id.into(),
            score: 1.0,
            icon: None,
        }
    }

    #[tokio::test]
    async fn merges_results_from_all_providers() {
        let p1 = Arc::new(FakeProvider { name: "p1", results: vec![fake("a"), fake("b")] });
        let p2 = Arc::new(FakeProvider { name: "p2", results: vec![fake("c")] });
        let orch = Orchestrator::new(vec![p1, p2]);
        let results = orch.search(Arc::from("query"), CancellationToken::new()).await;
        assert_eq!(results.len(), 3);
    }

    /// Verifies that cancelling the token before provider completes yields no results.
    #[tokio::test]
    async fn cancelled_query_returns_empty() {
        use std::sync::atomic::{AtomicBool, Ordering};

        struct SlowProvider { ran: Arc<AtomicBool> }

        #[async_trait]
        impl Provider for SlowProvider {
            fn name(&self) -> &'static str { "slow" }
            async fn search(&self, _q: Arc<str>, t: CancellationToken) -> Vec<SearchResult> {
                tokio::select! {
                    _ = t.cancelled() => Vec::new(),
                    _ = tokio::time::sleep(Duration::from_millis(500)) => {
                        self.ran.store(true, Ordering::SeqCst);
                        vec![SearchResult {
                            id: "late".into(),
                            kind: ResultKind::File,
                            name: "late".into(),
                            path: "late".into(),
                            score: 1.0,
                            icon: None,
                        }]
                    }
                }
            }
        }

        let ran = Arc::new(AtomicBool::new(false));
        let provider = Arc::new(SlowProvider { ran: ran.clone() });
        let orch = Orchestrator::new(vec![provider]);
        let token = CancellationToken::new();
        let token_clone = token.clone();

        let handle = tokio::spawn(async move {
            orch.search(Arc::from("q"), token_clone).await
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        token.cancel();
        let results = handle.await.unwrap();
        assert!(results.is_empty(), "cancelled query should produce no results");
        assert!(!ran.load(Ordering::SeqCst), "slow path should not have completed");
    }
}
