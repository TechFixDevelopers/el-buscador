//! Common result type returned by all providers.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum ResultKind {
    File,
    Folder,
    App,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub id: String,
    pub kind: ResultKind,
    pub name: String,
    pub path: String,
    pub score: f32,
}
