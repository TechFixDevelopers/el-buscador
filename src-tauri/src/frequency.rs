//! Per-user launch frequency tracker — persists to `%LocalAppData%\elBuscador\frequency.json`.
//!
//! Used by the ranker to boost frequently launched items and by the empty-query path
//! to show "most used" when the user opens the launcher with no input.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct FrequencyStore {
    counts: HashMap<String, u32>,
}

impl FrequencyStore {
    /// Build an empty store.
    pub fn empty() -> Self {
        Self { counts: HashMap::new() }
    }

    /// Load from `path`, returning an empty store if the file is missing or corrupt.
    pub fn load(path: &PathBuf) -> Self {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(_) => return Self::empty(),
        };
        serde_json::from_slice(&bytes).unwrap_or_else(|_| Self::empty())
    }

    /// Write to `path`. Creates parent directories if needed. Errors are logged to stderr.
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

    /// Bump the counter for `id` by 1.
    pub fn increment(&mut self, id: &str) {
        *self.counts.entry(id.to_string()).or_insert(0) += 1;
    }

    /// Look up the raw count for `id`.
    pub fn count(&self, id: &str) -> u32 {
        self.counts.get(id).copied().unwrap_or(0)
    }

    /// Return a normalized score in [0.0, 1.0]. Currently: `count / (count + 5)`.
    /// This saturates — the first few launches matter a lot, then diminishes.
    pub fn score(&self, id: &str) -> f32 {
        let c = self.count(id) as f32;
        c / (c + 5.0)
    }

    /// Return up to `n` ids ordered by descending count.
    pub fn top_n(&self, n: usize) -> Vec<(String, u32)> {
        let mut v: Vec<(String, u32)> = self.counts.iter().map(|(k, v)| (k.clone(), *v)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.truncate(n);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_then_count() {
        let mut s = FrequencyStore::empty();
        s.increment("a");
        s.increment("a");
        s.increment("b");
        assert_eq!(s.count("a"), 2);
        assert_eq!(s.count("b"), 1);
        assert_eq!(s.count("c"), 0);
    }

    #[test]
    fn score_is_monotonic_in_count() {
        let mut s = FrequencyStore::empty();
        assert_eq!(s.score("x"), 0.0);
        s.increment("x");
        let s1 = s.score("x");
        s.increment("x");
        let s2 = s.score("x");
        assert!(s1 > 0.0 && s2 > s1 && s2 < 1.0);
    }

    #[test]
    fn top_n_orders_by_count_desc() {
        let mut s = FrequencyStore::empty();
        for _ in 0..3 { s.increment("a"); }
        for _ in 0..5 { s.increment("b"); }
        for _ in 0..1 { s.increment("c"); }
        let top = s.top_n(2);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].0, "b");
        assert_eq!(top[1].0, "a");
    }

    #[test]
    fn save_then_load_roundtrip() {
        let tmp = std::env::temp_dir().join("elbuscador_freq_roundtrip.json");
        let _ = std::fs::remove_file(&tmp);
        let mut s = FrequencyStore::empty();
        s.increment("alpha");
        s.increment("alpha");
        s.increment("beta");
        s.save(&tmp);
        let loaded = FrequencyStore::load(&tmp);
        assert_eq!(loaded.count("alpha"), 2);
        assert_eq!(loaded.count("beta"), 1);
        assert_eq!(loaded.count("missing"), 0);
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
