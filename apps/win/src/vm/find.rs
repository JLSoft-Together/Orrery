use super::git::GitChangeKind;
use core_vm::devices::inspect::SearchQuery;
use core_vm::todo_view::Match;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub const MAX_FILES: usize = 50_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindError {
    Cancelled,
    NoGit,
    NotRepo,
    BadQuery,
    Failed,
    Unavailable,
}

impl FindError {
    pub fn parse(code: &str) -> FindError {
        match code {
            "cancelled" => FindError::Cancelled,
            "no-git" => FindError::NoGit,
            "not-repo" => FindError::NotRepo,
            "bad-query" => FindError::BadQuery,
            "unavailable" => FindError::Unavailable,
            _ => FindError::Failed,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            FindError::Cancelled | FindError::Failed => "find.err.failed",
            FindError::NoGit => "find.err.noGit",
            FindError::NotRepo => "find.err.notRepo",
            FindError::BadQuery => "find.err.badQuery",
            FindError::Unavailable => "find.err.unavailable",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileList {
    pub files: Vec<String>,
    pub truncated: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchHits {
    pub matches: Vec<Match>,
    pub truncated: bool,
}

pub trait FindSource: Send + Sync {
    fn files(&self, root: &str) -> Result<FileList, FindError>;
    fn search(&self, root: &str, query: &SearchQuery, cancel: Arc<AtomicBool>) -> Result<SearchHits, FindError>;
    fn is_repo(&self, root: &str) -> bool;

    fn marks(&self, _root: &str) -> Vec<(String, GitChangeKind)> {
        Vec::new()
    }
}

pub struct UnavailableFindSource;

impl FindSource for UnavailableFindSource {
    fn files(&self, _: &str) -> Result<FileList, FindError> {
        Err(FindError::Unavailable)
    }

    fn search(&self, _: &str, _: &SearchQuery, _: Arc<AtomicBool>) -> Result<SearchHits, FindError> {
        Err(FindError::Unavailable)
    }

    fn is_repo(&self, _: &str) -> bool {
        false
    }
}

fn is_ok(v: &Value) -> bool {
    v.get("ok").and_then(Value::as_bool).unwrap_or(false)
}

pub fn error_of(v: &Value) -> FindError {
    v.get("error").and_then(Value::as_str).map_or(FindError::Failed, FindError::parse)
}

pub fn parse_files(v: &Value) -> Result<FileList, FindError> {
    let files = v.get("files").and_then(Value::as_array).ok_or(FindError::Failed)?;
    let files = files.iter().filter_map(|f| f.as_str().map(str::to_owned)).collect();
    Ok(FileList { files, truncated: v.get("truncated").and_then(Value::as_bool).unwrap_or(false) })
}

pub fn parse_search(v: &Value) -> Result<SearchHits, FindError> {
    if !is_ok(v) {
        return Err(error_of(v));
    }
    let raw = v.get("matches").and_then(Value::as_array).ok_or(FindError::Failed)?;
    let matches = raw.iter().filter_map(|m| serde_json::from_value::<Match>(m.clone()).ok()).collect();
    Ok(SearchHits { matches, truncated: v.get("truncated").and_then(Value::as_bool).unwrap_or(false) })
}

pub fn join_rel(root: &str, rel: &str) -> String {
    let tail: PathBuf = rel.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    Path::new(root).join(tail).to_string_lossy().into_owned()
}

pub fn line_of(n: f64) -> u32 {
    if n.is_finite() && n >= 1.0 { n.min(f64::from(u32::MAX)) as u32 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn error_codes_map_and_unknown_codes_fail() {
        assert_eq!(FindError::parse("cancelled"), FindError::Cancelled);
        assert_eq!(FindError::parse("not-repo"), FindError::NotRepo);
        assert_eq!(FindError::parse("bad-query"), FindError::BadQuery);
        assert_eq!(FindError::parse("whatever"), FindError::Failed);
        assert_eq!(error_of(&json!({ "ok": false })), FindError::Failed);
        assert_eq!(error_of(&json!({ "ok": false, "error": "no-git" })), FindError::NoGit);
    }

    #[test]
    fn file_lists_parse_with_the_truncated_flag() {
        let list = parse_files(&json!({ "root": "/r", "files": ["a.rs", "src/b.rs", 5], "truncated": true, "source": "git" })).expect("list");
        assert_eq!((list.files, list.truncated), (vec!["a.rs".to_owned(), "src/b.rs".to_owned()], true));
        assert_eq!(parse_files(&json!({ "root": "/r" })), Err(FindError::Failed));
    }

    #[test]
    fn search_replies_parse_matches_and_errors() {
        let ok = json!({ "ok": true, "matches": [{ "path": "a.rs", "line": 3, "col": 5, "text": "x TODO y" }, { "bad": 1 }], "truncated": false });
        let hits = parse_search(&ok).expect("hits");
        assert_eq!(hits.matches.len(), 1);
        assert_eq!((hits.matches[0].path.as_str(), hits.matches[0].line, hits.matches[0].col), ("a.rs", 3.0, 5.0));
        assert_eq!(parse_search(&json!({ "ok": false, "error": "bad-query", "detail": "x" })), Err(FindError::BadQuery));
        assert_eq!(parse_search(&json!({ "ok": true })), Err(FindError::Failed));
    }

    #[test]
    fn relative_paths_join_under_the_root_with_native_separators() {
        let joined = join_rel("root", "src/vm/a.rs");
        assert_eq!(Path::new(&joined), Path::new("root").join("src").join("vm").join("a.rs"));
        assert_eq!(Path::new(&join_rel("root", "a.rs")), Path::new("root").join("a.rs"));
    }

    #[test]
    fn line_numbers_clamp_into_u32() {
        assert_eq!((line_of(42.0), line_of(0.0), line_of(f64::INFINITY), line_of(f64::NAN)), (42, 1, 1, 1));
        assert_eq!(line_of(1e12), u32::MAX);
    }

    #[test]
    fn the_unavailable_source_fails_every_call() {
        let src = UnavailableFindSource;
        assert_eq!(src.files("/r"), Err(FindError::Unavailable));
        assert!(!src.is_repo("/r"));
        let q = SearchQuery { q: "x".into(), regex: false, case_sensitive: false, word: false };
        assert_eq!(src.search("/r", &q, Arc::new(AtomicBool::new(false))), Err(FindError::Unavailable));
    }
}
