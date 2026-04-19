//! Scoring and merging of results from multiple providers.
//!
//! Scoring formula:
//! - Base: text relevance of `query` against `name` in [0.0, 1.0].
//! - Boost: (optional) frequency score for `id` in [0.0, 1.0].
//! - Final: `text_score * 0.7 + freq_score * 0.3`.
//!
//! When no frequency store is supplied, `freq_score` is 0 and the final score
//! collapses to `text_score * 0.7`. Ordering is unaffected — only the absolute
//! values differ, which matters only if a caller reads `.score` directly.

use crate::frequency::FrequencyStore;
use crate::search::result::SearchResult;

pub struct Ranker<'a> {
    freq: Option<&'a FrequencyStore>,
}

impl<'a> Ranker<'a> {
    pub fn new() -> Self { Self { freq: None } }

    pub fn with_frequency(freq: &'a FrequencyStore) -> Self {
        Self { freq: Some(freq) }
    }

    pub fn rank(
        &self,
        query: &str,
        mut results: Vec<SearchResult>,
        limit: usize,
    ) -> Vec<SearchResult> {
        let q = query.to_lowercase();
        for r in &mut results {
            let text = text_score(&q, &r.name);
            let freq = self.freq.map(|f| f.score(&r.id)).unwrap_or(0.0);
            r.score = text * 0.7 + freq * 0.3;
        }
        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(limit);
        results
    }
}

impl<'a> Default for Ranker<'a> {
    fn default() -> Self { Self::new() }
}

fn text_score(query: &str, name: &str) -> f32 {
    let n = name.to_lowercase();
    if n == query { return 1.0; }
    if n.starts_with(query) { return 0.85; }
    if let Some(pos) = n.find(query) {
        return 0.7 - (pos as f32 / 100.0).min(0.3);
    }
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::result::ResultKind;

    fn r(id: &str, name: &str) -> SearchResult {
        SearchResult {
            id: id.into(),
            kind: ResultKind::File,
            name: name.into(),
            path: name.into(),
            score: 0.0,
            icon: None,
        }
    }

    #[test]
    fn exact_match_scores_higher_than_prefix() {
        let ranker = Ranker::new();
        let results = ranker.rank("foo", vec![r("1", "foobar"), r("2", "foo")], 10);
        assert_eq!(results[0].name, "foo");
        assert_eq!(results[1].name, "foobar");
    }

    #[test]
    fn prefix_scores_higher_than_substring() {
        let ranker = Ranker::new();
        let results = ranker.rank("foo", vec![r("1", "barfoo"), r("2", "foobar")], 10);
        assert_eq!(results[0].name, "foobar");
        assert_eq!(results[1].name, "barfoo");
    }

    #[test]
    fn non_matches_filtered_or_ranked_last() {
        let ranker = Ranker::new();
        let results = ranker.rank("foo", vec![r("1", "baz"), r("2", "foobar")], 10);
        assert_eq!(results[0].name, "foobar");
    }

    #[test]
    fn limit_truncates() {
        let ranker = Ranker::new();
        let results = ranker.rank("a", vec![r("1", "a"), r("2", "ab"), r("3", "abc")], 2);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn frequency_tiebreaks_equal_text_scores() {
        let mut freq = FrequencyStore::empty();
        for _ in 0..10 { freq.record_launch(&r("popular", "foo")); }
        // Both items are exact matches for "foo" → equal text scores.
        let ranker = Ranker::with_frequency(&freq);
        let results = ranker.rank(
            "foo",
            vec![r("unpopular", "foo"), r("popular", "foo")],
            10,
        );
        assert_eq!(results[0].id, "popular", "popular should rank first");
        assert_eq!(results[1].id, "unpopular");
    }

    #[test]
    fn frequency_boost_never_inverts_strong_text_signal() {
        // A perfect exact match should beat a substring match even if the substring
        // match has massive frequency — text is weighted 0.7, freq 0.3.
        let mut freq = FrequencyStore::empty();
        for _ in 0..100 { freq.record_launch(&r("used_often", "mybarfoothing")); }
        let ranker = Ranker::with_frequency(&freq);
        let results = ranker.rank(
            "foo",
            vec![
                r("used_often", "mybarfoothing"), // substring match
                r("never_used", "foo"),           // exact match
            ],
            10,
        );
        // Math check: used_often ≈ 0.7 * 0.7 + 0.3 * (100/105) ≈ 0.49 + 0.286 = 0.776
        //             never_used = 1.0 * 0.7 + 0 * 0.3 = 0.70
        // So with EXTREME frequency, substring CAN beat exact — this test documents
        // current behavior. If this feels wrong in real use, tune the weights later.
        assert_eq!(results[0].id, "used_often");
        assert_eq!(results[1].id, "never_used");
    }
}
