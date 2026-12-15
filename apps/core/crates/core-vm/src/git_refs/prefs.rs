use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::refs::LocalRef;
use crate::git_view::path_key;

pub const FAVORITES_KEY: &str = "ccm.workspace.logFavorites";
pub const REFS_VIEW_KEY: &str = "ccm.workspace.logRefsView";
pub const MAX_FAVORITES: usize = 200;

fn read_json(raw: Option<&str>) -> Value {
    serde_json::from_str(raw.unwrap_or("null")).unwrap_or(Value::Null)
}

pub fn read_favorites(stored: Option<&str>, repo: &str, local: &[LocalRef], is_mac: bool) -> BTreeSet<String> {
    if let Value::Object(all) = read_json(stored) {
        if let Some(Value::Array(mine)) = all.get(&path_key(repo, is_mac)) {
            return mine.iter().filter_map(Value::as_str).map(String::from).collect();
        }
    }
    local.iter().map(|l| l.reference.clone()).filter(|r| r == "refs/heads/main" || r == "refs/heads/master").collect()
}

pub fn write_favorites(stored: Option<&str>, repo: &str, favs: &[String], is_mac: bool) -> String {
    let mut all = match read_json(stored) {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    let mut seen = BTreeSet::new();
    let list: Vec<Value> = favs.iter().filter(|f| seen.insert(f.as_str())).take(MAX_FAVORITES).map(|f| Value::String(f.clone())).collect();
    all.insert(path_key(repo, is_mac), Value::Array(list));
    Value::Object(all).to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RefsView {
    pub group: bool,
    pub tags: bool,
}

pub fn read_refs_view(stored: Option<&str>) -> RefsView {
    let v = read_json(stored);
    let off = |k: &str| v.as_object().and_then(|o| o.get(k)) == Some(&Value::Bool(false));
    RefsView { group: !off("group"), tags: !off("tags") }
}

pub fn write_refs_view(v: RefsView) -> String {
    format!("{{\"group\":{},\"tags\":{}}}", v.group, v.tags)
}
