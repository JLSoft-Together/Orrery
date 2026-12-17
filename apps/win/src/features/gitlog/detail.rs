use core_vm::git_view::{ChangeEntry, ChangeKind, ChangesTreeRow, changes_tree};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommitInfo {
    pub hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub email: String,
    pub author_time: i64,
    pub committer: String,
    pub message: String,
    pub files: Vec<ChangeEntry>,
    pub truncated: bool,
}

impl CommitInfo {
    pub fn subject(&self) -> &str {
        self.message.lines().next().unwrap_or_default()
    }

    pub fn body(&self) -> String {
        self.message.lines().skip(1).collect::<Vec<_>>().join("\n").trim().to_owned()
    }

    pub fn merge(&self) -> bool {
        self.parents.len() > 1
    }
}

pub fn kind_of(s: &str) -> ChangeKind {
    match s {
        "added" => ChangeKind::Added,
        "deleted" => ChangeKind::Deleted,
        "renamed" | "copied" => ChangeKind::Renamed,
        _ => ChangeKind::Modified,
    }
}

fn text(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn file_of(v: &Value) -> Option<ChangeEntry> {
    let path = v.get("path").and_then(Value::as_str).filter(|p| !p.is_empty())?;
    let kind = kind_of(v.get("kind").and_then(Value::as_str).unwrap_or("modified"));
    let mut e = ChangeEntry::new(path, ".", ".", kind);
    e.orig_path = v.get("origPath").and_then(Value::as_str).map(str::to_owned);
    e.added = v.get("added").and_then(Value::as_i64);
    e.removed = v.get("removed").and_then(Value::as_i64);
    e.binary = v.get("binary").and_then(Value::as_bool);
    Some(e)
}

pub fn parse_detail(v: &Value) -> Option<CommitInfo> {
    if !v.get("ok").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    Some(CommitInfo {
        hash: text(v, "hash"),
        parents: v.get("parents").and_then(Value::as_array).map(|a| a.iter().filter_map(|p| p.as_str().map(str::to_owned)).collect()).unwrap_or_default(),
        author: text(v, "author"),
        email: text(v, "email"),
        author_time: v.get("authorTime").and_then(Value::as_i64).unwrap_or(0),
        committer: text(v, "committer"),
        message: text(v, "message"),
        files: v.get("files").and_then(Value::as_array).map(|a| a.iter().filter_map(file_of).collect()).unwrap_or_default(),
        truncated: v.get("truncated").and_then(Value::as_bool).unwrap_or(false),
    })
}

pub fn tree_rows(files: &[ChangeEntry], collapsed: &BTreeSet<String>) -> Vec<ChangesTreeRow> {
    changes_tree(files, collapsed)
}

pub fn file_paths(rows: &[ChangesTreeRow]) -> Vec<String> {
    rows.iter()
        .filter_map(|r| match r {
            ChangesTreeRow::File { entry, .. } => Some(entry.path.clone()),
            ChangesTreeRow::Dir { .. } => None,
        })
        .collect()
}

pub fn step_path(paths: &[String], cur: Option<&str>, delta: i32) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let at = cur.and_then(|c| paths.iter().position(|p| p == c));
    let next = match (at, delta >= 0) {
        (None, true) => 0,
        (None, false) => paths.len() - 1,
        (Some(i), true) => (i + 1).min(paths.len() - 1),
        (Some(i), false) => i.saturating_sub(1),
    };
    paths.get(next).cloned()
}

pub fn step_hunk(hunks: &[usize], cur_row: usize, delta: i32) -> Option<usize> {
    if delta >= 0 { hunks.iter().copied().find(|h| *h > cur_row) } else { hunks.iter().copied().rev().find(|h| *h < cur_row) }
}

#[cfg(test)]
mod tests;
