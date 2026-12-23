use crate::vm::channels::{Channels, Reply};
use crate::vm::git_remote::{self, Access, OpError, settled};
use serde::Deserialize;
use serde_json::{Value, json};

pub const SWEEP: &str = "ccm:wt-sweep";
pub const COMPARE: &str = "ccm:wt-compare";
pub const MERGE: &str = "ccm:wt-merge";
pub const CLEANUP: &str = "ccm:wt-cleanup";
pub const COMPARE_MAX: usize = 12;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Commit {
    pub subject: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WtRow {
    pub root: String,
    pub path: String,
    pub branch: Option<String>,
    pub base: Option<String>,
    pub merged_into: Option<String>,
    pub clean: Option<bool>,
    pub last_commit: Option<Commit>,
    pub eligible: bool,
    pub reasons: Vec<String>,
}

impl WtRow {
    pub fn dirty(&self) -> bool {
        self.clean != Some(true)
    }

    pub fn can_remove(&self) -> bool {
        self.eligible && !self.dirty() && self.branch.is_some()
    }

    pub fn can_merge(&self, cmp: Option<&Compare>) -> bool {
        self.branch.is_some() && self.merged_into.is_none() && cmp.is_some_and(|c| c.ahead.unwrap_or(0) > 0 && !c.merged)
    }

    pub fn name(&self) -> &str {
        self.branch.as_deref().unwrap_or_else(|| self.path.rsplit(['/', '\\']).next().unwrap_or(&self.path))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Activity {
    pub busy: Vec<String>,
    pub sessions: Vec<(String, f64)>,
}

impl Activity {
    fn merge_into(&self, mut v: Value) -> Value {
        v["busy"] = json!(self.busy);
        v["sessions"] = Value::Array(self.sessions.iter().map(|(cwd, at)| json!({ "cwd": cwd, "at": at })).collect());
        v
    }
}

pub fn scan_args(root: &str, act: &Activity) -> Vec<Value> {
    vec![act.merge_into(json!({ "op": "scan", "roots": [root] }))]
}

pub fn parse_scan(reply: Reply) -> Result<Vec<WtRow>, OpError> {
    let v = settled(reply)?;
    let repos = v.get("repos").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(repos.iter().flat_map(|r| r.get("worktrees").and_then(Value::as_array).cloned().unwrap_or_default()).filter_map(|w| serde_json::from_value(w).ok()).collect())
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Compare {
    pub base: String,
    pub ahead: Option<i64>,
    pub behind: Option<i64>,
    pub files: i64,
    pub added: i64,
    pub removed: i64,
    pub merged: bool,
}

pub fn compare_args(root: &str, branch: &str) -> Vec<Value> {
    vec![json!({ "dir": root, "branch": branch })]
}

pub fn parse_compare(reply: Reply) -> Result<Compare, OpError> {
    let v = settled(reply)?;
    serde_json::from_value(v).map_err(|e| OpError { code: "failed".to_owned(), detail: Some(e.to_string()) })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeMode {
    Ff,
    Squash,
}

impl MergeMode {
    pub fn wire(self) -> &'static str {
        match self {
            MergeMode::Ff => "ff",
            MergeMode::Squash => "squash",
        }
    }
}

pub fn merge_args(root: &str, branch: &str, mode: MergeMode) -> Vec<Value> {
    vec![json!({ "dir": root, "branch": branch, "mode": mode.wire(), "keep": false })]
}

pub fn parse_merge(reply: Reply) -> Result<String, OpError> {
    settled(reply).map(|v| v.get("hash").and_then(Value::as_str).unwrap_or_default().to_owned())
}

pub fn cleanup_args(root: &str, branch: &str, run: bool) -> Vec<Value> {
    vec![json!({ "dir": root, "branch": branch, "phase": if run { "run" } else { "check" } })]
}

pub fn parse_cleanup_check(reply: Reply) -> Result<Vec<String>, OpError> {
    let v = settled(reply)?;
    Ok(v.get("cleanup").and_then(Value::as_array).map(|a| a.iter().filter_map(|c| c.as_str().map(str::to_owned)).collect()).unwrap_or_default())
}

pub fn run_cleanups(hub: &dyn Channels, repo: &str, items: &[(String, String)]) -> Result<(), OpError> {
    for (root, branch) in items {
        let checked = git_remote::call_repo(hub, repo, CLEANUP, &cleanup_args(root, branch, false), Access::Ask);
        if parse_cleanup_check(checked)?.is_empty() {
            continue;
        }
        settled(git_remote::call_repo(hub, repo, CLEANUP, &cleanup_args(root, branch, true), Access::Ask))?;
    }
    Ok(())
}

pub fn remove_args(paths: &[String], act: &Activity) -> Vec<Value> {
    vec![act.merge_into(json!({ "op": "remove", "paths": paths }))]
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Removal {
    pub removed: usize,
    pub skipped: Vec<(String, Vec<String>)>,
    pub failed: Vec<(String, String)>,
}

pub fn parse_remove(reply: Reply) -> Result<Removal, OpError> {
    let v = settled(reply)?;
    let text = |x: &Value, k: &str| x.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let mut out = Removal::default();
    for r in v.get("results").and_then(Value::as_array).into_iter().flatten() {
        if r.get("removed") == Some(&Value::Bool(true)) {
            out.removed += 1;
        } else {
            out.failed.push((text(r, "path"), text(r, "error")));
        }
    }
    for s in v.get("skipped").and_then(Value::as_array).into_iter().flatten() {
        let why = s.get("reasons").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default();
        out.skipped.push((text(s, "path"), why));
    }
    Ok(out)
}

pub fn reason_key(reason: &str) -> &'static str {
    match reason {
        "dirty" => "w8.wt.why.dirty",
        "notMerged" => "w8.wt.why.notMerged",
        "recent" => "w8.wt.why.recent",
        "open" => "w8.wt.why.open",
        "locked" => "w8.wt.why.locked",
        "missing" => "w8.wt.why.missing",
        "base" => "w8.wt.why.base",
        "link" => "w8.wt.why.link",
        "tooBig" => "w8.wt.why.tooBig",
        "changed" => "w8.wt.why.changed",
        _ => "w8.wt.why.unknown",
    }
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "dirty" => "w8.wt.err.dirty",
        "dirty-base" => "w8.wt.err.dirtyBase",
        "not-ff" => "w8.wt.err.notFf",
        "conflict" => "w8.wt.err.conflict",
        "empty" => "w8.wt.err.empty",
        "main" => "w8.wt.err.main",
        "unknown" | "not-repo" => "w8.wt.err.unknown",
        "busy" => "w8.wt.err.busy",
        "nothing" => "w8.wt.err.nothing",
        "invalid-name" => "w8.wt.err.invalidName",
        "git" => "w8.wt.err.git",
        "cleanup-failed" => "w8.wt.err.cleanupFailed",
        "timeout" => "w8.wt.err.timeout",
        "denied" => "w8.wt.err.denied",
        "unavailable" => "w8.wt.err.unavailable",
        _ => "w8.wt.err.failed",
    }
}

pub fn eligible_paths(rows: &[WtRow]) -> Vec<String> {
    rows.iter().filter(|r| r.can_remove()).map(|r| r.path.clone()).collect()
}
