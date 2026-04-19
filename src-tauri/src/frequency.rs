//! Per-user launch frequency tracker — persists to `%LocalAppData%\elBuscador\frequency.json`.
//!
//! Stores a full entry per id (name + path + kind + count) so we can reconstruct a
//! full SearchResult for the empty-query "top frequent" view without losing display names.

use crate::search::result::{ResultKind, SearchResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrequencyEntry {
    pub count: u32,
    pub name: String,
    pub path: String,
    pub kind: ResultKind,
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct FrequencyStore {
    entries: HashMap<String, FrequencyEntry>,
}

impl FrequencyStore {
    pub fn empty() -> Self { Self { entries: HashMap::new() } }

    /// Load from `path`, returning an empty store if the file is missing or corrupt.
    pub fn load(path: &PathBuf) -> Self {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(_) => return Self::empty(),
        };
        serde_json::from_slice(&bytes).unwrap_or_else(|_| Self::empty())
    }

    pub fn save(&self, path: &PathBuf) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match serde_json::to_vec_pretty(self) {
            Ok(bytes) => {
                if let Err(e) = std::fs::write(path, bytes) {
                    eprintln!("[elbuscador] frequency save failed: {e}");
                }
            }
            Err(e) => eprintln!("[elbuscador] frequency serialize failed: {e}"),
        }
    }

    /// Record a launch. Bumps count, refreshes name/path/kind so future top_n has
    /// the latest display metadata (e.g. if a file was renamed).
    pub fn record_launch(&mut self, result: &SearchResult) {
        let entry = self.entries.entry(result.id.clone()).or_insert(FrequencyEntry {
            count: 0,
            name: result.name.clone(),
            path: result.path.clone(),
            kind: result.kind.clone(),
            icon: result.icon.clone(),
        });
        entry.count += 1;
        // Always refresh display info — cheap and prevents stale names.
        entry.name = result.name.clone();
        entry.path = result.path.clone();
        entry.kind = result.kind.clone();
        entry.icon = result.icon.clone();
    }

    pub fn count(&self, id: &str) -> u32 {
        self.entries.get(id).map(|e| e.count).unwrap_or(0)
    }

    /// Normalized score in [0, 1): `count / (count + 5)`. Saturates — the first
    /// few launches matter a lot, then diminishes.
    pub fn score(&self, id: &str) -> f32 {
        let c = self.count(id) as f32;
        c / (c + 5.0)
    }

    /// Return up to `n` full SearchResult entries ordered by descending count,
    /// reconstructed from stored metadata. Each result gets score 1.0 so the
    /// empty-query UI preserves their frequency-based order.
    pub fn top_n(&self, n: usize) -> Vec<SearchResult> {
        let mut v: Vec<(&String, &FrequencyEntry)> = self.entries.iter().collect();
        v.sort_by(|a, b| b.1.count.cmp(&a.1.count));
        v.into_iter()
            .take(n)
            .map(|(id, entry)| SearchResult {
                id: id.clone(),
                kind: entry.kind.clone(),
                name: entry.name.clone(),
                path: entry.path.clone(),
                score: 1.0,
                icon: entry.icon.clone(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(id: &str, name: &str, kind: ResultKind) -> SearchResult {
        SearchResult {
            id: id.into(),
            kind,
            name: name.into(),
            path: format!("/fake/{}", name),
            score: 0.0,
            icon: None,
        }
    }

    #[test]
    fn record_launch_bumps_count() {
        let mut s = FrequencyStore::empty();
        s.record_launch(&r("a", "Alpha", ResultKind::File));
        s.record_launch(&r("a", "Alpha", ResultKind::File));
        s.record_launch(&r("b", "Bravo", ResultKind::App));
        assert_eq!(s.count("a"), 2);
        assert_eq!(s.count("b"), 1);
        assert_eq!(s.count("c"), 0);
    }

    #[test]
    fn score_is_monotonic_in_count() {
        let mut s = FrequencyStore::empty();
        assert_eq!(s.score("x"), 0.0);
        s.record_launch(&r("x", "X", ResultKind::File));
        let s1 = s.score("x");
        s.record_launch(&r("x", "X", ResultKind::File));
        let s2 = s.score("x");
        assert!(s1 > 0.0 && s2 > s1 && s2 < 1.0);
    }

    #[test]
    fn top_n_preserves_display_name_and_kind() {
        let mut s = FrequencyStore::empty();
        for _ in 0..3 { s.record_launch(&r("app:uwp:Calc!App", "Calculadora", ResultKind::App)); }
        for _ in 0..5 { s.record_launch(&r("file:/tmp/x", "x.txt", ResultKind::File)); }
        let top = s.top_n(2);
        assert_eq!(top.len(), 2);
        // highest count first
        assert_eq!(top[0].id, "file:/tmp/x");
        assert_eq!(top[0].name, "x.txt");
        assert!(matches!(top[0].kind, ResultKind::File));
        assert_eq!(top[1].name, "Calculadora", "should preserve UWP display name, not package id");
        assert!(matches!(top[1].kind, ResultKind::App));
    }

    #[test]
    fn save_then_load_roundtrip() {
        let tmp = std::env::temp_dir().join("elbuscador_freq_roundtrip.json");
        let _ = std::fs::remove_file(&tmp);
        let mut s = FrequencyStore::empty();
        s.record_launch(&r("alpha", "Alpha", ResultKind::File));
        s.record_launch(&r("alpha", "Alpha", ResultKind::File));
        s.record_launch(&r("beta", "Beta", ResultKind::App));
        s.save(&tmp);
        let loaded = FrequencyStore::load(&tmp);
        assert_eq!(loaded.count("alpha"), 2);
        assert_eq!(loaded.count("beta"), 1);
        let top = loaded.top_n(5);
        assert_eq!(top[0].name, "Alpha");
        assert!(matches!(top[0].kind, ResultKind::File));
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn load_missing_file_returns_empty() {
        let tmp = std::env::temp_dir().join("elbuscador_freq_doesnotexist.json");
        let _ = std::fs::remove_file(&tmp);
        let loaded = FrequencyStore::load(&tmp);
        assert_eq!(loaded.count("anything"), 0);
    }
}
