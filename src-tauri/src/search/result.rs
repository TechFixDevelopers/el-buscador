//! Common result type returned by all providers.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResultKind {
    File,
    Folder,
    App,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub kind: ResultKind,
    pub name: String,
    pub path: String,
    pub score: f32,
    /// Optional `data:image/png;base64,...` URL. `None` for UWP apps and any
    /// result whose icon could not be resolved.
    #[serde(default)]
    pub icon: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_kind_serializes_as_plain_string() {
        let k = ResultKind::File;
        let s = serde_json::to_string(&k).expect("serialize");
        assert_eq!(s, r#""File""#, "got: {}", s);
    }

    #[test]
    fn search_result_serializes_with_string_kind() {
        let r = SearchResult {
            id: "file:C:\\tmp\\x.txt".into(),
            kind: ResultKind::File,
            name: "x.txt".into(),
            path: "C:\\tmp\\x.txt".into(),
            score: 0.5,
            icon: None,
        };
        let s = serde_json::to_string(&r).expect("serialize");
        // The kind field must be the plain string "File", NOT a nested object.
        assert!(s.contains(r#""kind":"File""#), "bad kind serialization: {}", s);
    }
}
