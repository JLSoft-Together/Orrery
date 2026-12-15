use std::collections::BTreeMap;

use serde::Serialize;

use super::model::{ChatFile, TOOL_CATS};

pub const CHAT_WINDOW: usize = 60;
pub const CHAT_STEP: usize = 30;
pub const CHAT_POLL_MS: u64 = 1500;
pub const CHAT_NEAR_TOP: f64 = 120.0;
pub const CHAT_NEAR_BOTTOM: f64 = 48.0;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolPart {
    pub cat: String,
    pub n: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileTotals {
    pub add: u64,
    pub del: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SplitPath {
    pub dir: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TopAction {
    None,
    Grow,
    Fetch,
}

pub fn tool_parts(sum: &BTreeMap<String, u64>) -> Vec<ToolPart> {
    TOOL_CATS.iter().filter_map(|cat| sum.get(*cat).filter(|n| **n > 0).map(|n| ToolPart { cat: (*cat).to_string(), n: *n })).collect()
}

pub fn file_totals(files: &[ChatFile]) -> FileTotals {
    files.iter().fold(FileTotals { add: 0, del: 0 }, |acc, f| FileTotals { add: acc.add + f.add.unwrap_or(0), del: acc.del + f.del.unwrap_or(0) })
}

pub fn split_path(path: &str) -> SplitPath {
    match path.rfind('/') {
        Some(at) => SplitPath { dir: path[..=at].to_string(), name: path[at + 1..].to_string() },
        None => SplitPath { dir: String::new(), name: path.to_string() },
    }
}

pub fn join_root(root: &str, path: &str) -> String {
    if root.is_empty() {
        return path.to_string();
    }
    let back = root.contains('\\') && !root.contains('/');
    let clean = root.trim_end_matches(['\\', '/']);
    if back {
        format!("{clean}\\{}", path.replace('/', "\\"))
    } else {
        format!("{clean}/{path}")
    }
}

pub fn window_of<T: Clone>(items: &[T], shown: i64) -> Vec<T> {
    let n = shown.clamp(0, items.len() as i64) as usize;
    items[items.len() - n..].to_vec()
}

pub fn top_action(total: usize, shown: usize, older: Option<u64>, loading: bool) -> TopAction {
    if shown < total {
        TopAction::Grow
    } else if older.is_some() && !loading {
        TopAction::Fetch
    } else {
        TopAction::None
    }
}

pub fn anchor_top(prev_top: f64, prev_height: f64, next_height: f64) -> f64 {
    (prev_top + (next_height - prev_height)).max(0.0)
}

pub fn near_bottom(top: f64, height: f64, client: f64) -> bool {
    height - top - client <= CHAT_NEAR_BOTTOM
}
