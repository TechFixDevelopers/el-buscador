//! `AppsProvider` — implements the `Provider` trait over the cached Start Menu + UWP catalog.

use crate::icons::IconCache;
use crate::providers::apps::start_menu::{scan_start_menu, AppEntry, AppKind};
use crate::providers::apps::uwp::scan_uwp;
use crate::search::provider::Provider;
use crate::search::result::{ResultKind, SearchResult};
use async_trait::async_trait;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

const RESULT_LIMIT: usize = 30;

#[derive(Debug)]
pub struct AppsProvider {
    /// Full catalog scanned once at construction. Re-scan would require a restart or
    /// a future "refresh" command — out of MVP scope.
    entries: Vec<AppEntry>,
    icons: Arc<IconCache>,
}

impl AppsProvider {
    /// Build the provider by scanning both sources. Called once from Tauri setup.
    pub fn new(icons: Arc<IconCache>) -> Self {
        let mut entries = scan_start_menu();
        entries.extend(scan_uwp());
        Self { entries, icons }
    }
}

#[async_trait]
impl Provider for AppsProvider {
    fn name(&self) -> &'static str { "apps" }

    async fn search(
        &self,
        query: Arc<str>,
        token: CancellationToken,
    ) -> Vec<SearchResult> {
        if token.is_cancelled() { return Vec::new(); }
        let q = query.to_lowercase();
        let mut hits: Vec<SearchResult> = Vec::new();
        for entry in &self.entries {
            if token.is_cancelled() { return Vec::new(); }
            if !entry.name.to_lowercase().contains(&q) { continue; }
            let id_prefix = match entry.kind {
                AppKind::Shortcut => "app:lnk:",
                AppKind::Uwp => "app:uwp:",
            };
            let icon = match entry.kind {
                AppKind::Shortcut => self.icons.icon_for_lnk(&entry.launch_target).map(|a| (*a).clone()),
                AppKind::Uwp => None, // UWP icon extraction deferred
            };
            hits.push(SearchResult {
                id: format!("{}{}", id_prefix, entry.launch_target),
                kind: ResultKind::App,
                name: entry.name.clone(),
                path: entry.launch_target.clone(),
                score: 0.0, // Ranker recomputes.
                icon,
            });
            if hits.len() >= RESULT_LIMIT { break; }
        }
        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn returns_results_matching_query() {
        let icons = Arc::new(crate::icons::IconCache::new());
        let provider = AppsProvider::new(icons);
        let results = provider.search(Arc::from("a"), CancellationToken::new()).await;
        assert!(!results.is_empty());
        assert!(results.iter().all(|r| matches!(r.kind, ResultKind::App)));
        assert!(results.iter().all(|r| r.id.starts_with("app:")));
    }

    #[tokio::test]
    async fn empty_query_returns_subset() {
        let icons = Arc::new(crate::icons::IconCache::new());
        let provider = AppsProvider::new(icons);
        let results = provider.search(Arc::from(""), CancellationToken::new()).await;
        assert!(results.len() <= RESULT_LIMIT);
    }

    #[tokio::test]
    async fn cancelled_returns_empty() {
        let icons = Arc::new(crate::icons::IconCache::new());
        let provider = AppsProvider::new(icons);
        let token = CancellationToken::new();
        token.cancel();
        let results = provider.search(Arc::from("anything"), token).await;
        assert!(results.is_empty());
    }

    #[test]
    fn name_is_apps() {
        let icons = Arc::new(crate::icons::IconCache::new());
        let provider = AppsProvider::new(icons);
        assert_eq!(provider.name(), "apps");
    }
}
