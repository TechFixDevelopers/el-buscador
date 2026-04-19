//! Scoring and merging of results from multiple providers.

use crate::search::result::SearchResult;

pub struct Ranker;

impl Ranker {
    pub fn new() -> Self { Self }

    /// Re-score results by relevance to the query, then sort descending.
    /// Truncates to `limit`.
    pub fn rank(&self, query: &str, mut results: Vec<SearchResult>, limit: usize) -> Vec<SearchResult> {
        let q = query.to_lowercase();
        for r in &mut results {
            r.score = score(&q, &r.name);
        }
        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(limit);
        results
    }
}

impl Default for Ranker {
    fn default() -> Self { Self::new() }
}

fn score(query: &str, name: &str) -> f32 {
    let n = name.to_lowercase();
    if n == query { return 1.0; }
    if n.starts_with(query) { return 0.85; }
    if let Some(pos) = n.find(query) {
        // Earlier match scores higher.
        return 0.7 - (pos as f32 / 100.0).min(0.3);
    }
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::result::ResultKind;

    fn r(name: &str) -> SearchResult {
        SearchResult {
            id: name.into(),
            kind: ResultKind::File,
            name: name.into(),
            path: name.into(),
            score: 0.0,
        }
    }

    #[test]
    fn exact_match_scores_higher_than_prefix() {
        let ranker = Ranker::new();
        let results = ranker.rank("foo", vec![r("foobar"), r("foo")], 10);
        assert_eq!(results[0].name, "foo");
        assert_eq!(results[1].name, "foobar");
    }

    #[test]
    fn prefix_scores_higher_than_substring() {
        let ranker = Ranker::new();
        let results = ranker.rank("foo", vec![r("barfoo"), r("foobar")], 10);
        assert_eq!(results[0].name, "foobar");
        assert_eq!(results[1].name, "barfoo");
    }

    #[test]
    fn non_matches_filtered_or_ranked_last() {
        let ranker = Ranker::new();
        let results = ranker.rank("foo", vec![r("baz"), r("foobar")], 10);
        assert_eq!(results[0].name, "foobar");
    }

    #[test]
    fn limit_truncates() {
        let ranker = Ranker::new();
        let results = ranker.rank("a", vec![r("a"), r("ab"), r("abc")], 2);
        assert_eq!(results.len(), 2);
    }
}
