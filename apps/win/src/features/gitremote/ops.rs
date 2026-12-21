use super::data::Pr;
use crate::vm::channels::Reply;
use crate::vm::git_remote::{OpError, settled};
use serde_json::{Value, json};

pub const BASES_MAX: usize = 8;
pub const TITLE_MAX: usize = 256;
pub const BODY_MAX: usize = 60_000;
pub const LOG_LINES: u64 = 200;
pub const LOG_SHOWN: usize = 200;

pub fn title_from_branch(branch: &str) -> String {
    let leaf = branch.rsplit('/').next().unwrap_or(branch);
    let spaced = leaf.replace(['-', '_'], " ");
    let mut chars = spaced.trim().chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bases {
    pub default: String,
    pub branches: Vec<String>,
}

impl Bases {
    pub fn choices(&self, head: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for b in std::iter::once(&self.default).chain(self.branches.iter()) {
            if !b.is_empty() && b != head && !out.contains(b) {
                out.push(b.clone());
            }
        }
        out.truncate(BASES_MAX);
        out
    }

    pub fn first(&self, head: &str) -> Option<String> {
        self.choices(head).into_iter().next()
    }
}

pub fn find_closed_args(root: &str, head: &str) -> Vec<Value> {
    vec![json!({ "op": "find", "root": root, "head": head, "closed": true })]
}

pub fn base_args(root: &str) -> Vec<Value> {
    vec![json!({ "op": "base", "root": root })]
}

pub fn parse_bases(reply: Reply) -> Result<Bases, OpError> {
    let v = settled(reply)?;
    let default = v.get("default").and_then(Value::as_str).unwrap_or_default().to_owned();
    let branches = v.get("branches").and_then(Value::as_array).map(|a| a.iter().filter_map(|b| b.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    Ok(Bases { default, branches })
}

pub fn can_create(title: &str, base: Option<&str>, head: &str) -> bool {
    !title.trim().is_empty() && !head.is_empty() && base.is_some_and(|b| !b.is_empty() && b != head)
}

pub fn clip(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

pub fn create_args(root: &str, base: &str, head: &str, title: &str, body: &str) -> Vec<Value> {
    vec![json!({ "op": "create", "root": root, "base": base, "head": head, "title": clip(title.trim(), TITLE_MAX), "body": clip(body, BODY_MAX) })]
}

pub fn parse_created(reply: Reply) -> Result<Pr, OpError> {
    let v = settled(reply)?;
    v.get("pr").and_then(|p| serde_json::from_value(p.clone()).ok()).ok_or(OpError::new("failed"))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Log {
    pub lines: Vec<String>,
    pub cut: bool,
}

pub fn log_args(root: &str, job_id: u64) -> Vec<Value> {
    vec![json!({ "op": "log", "root": root, "jobId": job_id, "lines": LOG_LINES })]
}

pub fn parse_log(reply: Reply) -> Result<Log, OpError> {
    let v = settled(reply)?;
    let lines: Vec<String> = v.get("lines").and_then(Value::as_array).map(|a| a.iter().filter_map(|l| l.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let skip = lines.len().saturating_sub(LOG_SHOWN);
    Ok(Log { cut: v.get("cut") == Some(&Value::Bool(true)) || skip > 0, lines: lines.into_iter().skip(skip).collect() })
}

pub fn watch_args(root: &str, branch: &str, sha: &str, pr: Option<u64>) -> Vec<Value> {
    let mut a = json!({ "op": "watch", "root": root, "branch": branch, "sha": sha });
    if let Some(n) = pr {
        a["pr"] = json!(n);
    }
    vec![a]
}

pub fn unwatch_args(root: &str, branch: &str) -> Vec<Value> {
    vec![json!({ "op": "unwatch", "root": root, "branch": branch })]
}

pub fn delete_branch_args(root: &str, branch: &str) -> Vec<Value> {
    vec![json!({ "op": "deleteBranch", "root": root, "branch": branch })]
}

pub fn parse_deleted(reply: Reply) -> Result<bool, OpError> {
    settled(reply).map(|v| v.get("branchDeleted") == Some(&Value::Bool(true)))
}
