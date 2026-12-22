use crate::vm::channels::Reply;
use crate::vm::git::{GitError, GitSource, is_valid_ref_name, worktree_path};
use crate::vm::git_remote::{OpError, settled};
use serde::Deserialize;
use serde_json::{Value, json};

pub const DIFF: &str = "ccm:wt-diff";
pub const CONFIG: &str = "ccm:wt-config";
pub const SUGGEST: &str = "ccm:wt-suggest";
pub const APPROVE: &str = "ccm:wt-approve";
pub const FILES_SHOWN: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct DiffFile {
    pub path: String,
    pub status: String,
    pub added: i64,
    pub removed: i64,
    pub binary: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Between {
    pub files: Vec<DiffFile>,
    pub truncated: bool,
}

pub fn diff_args(root: &str, base: &str, branch: &str) -> Vec<Value> {
    vec![json!({ "dir": root, "a": base, "b": branch })]
}

pub fn parse_diff(reply: Reply) -> Result<Between, OpError> {
    let v = settled(reply)?;
    let files = v.get("files").and_then(Value::as_array).map(|a| a.iter().filter_map(|f| serde_json::from_value(f.clone()).ok()).collect()).unwrap_or_default();
    Ok(Between { files, truncated: v.get("truncated") == Some(&Value::Bool(true)) })
}

pub fn status_key(status: &str) -> &'static str {
    match status {
        "A" | "added" => "w8.wt.file.added",
        "D" | "deleted" => "w8.wt.file.deleted",
        "R" | "renamed" => "w8.wt.file.renamed",
        _ => "w8.wt.file.modified",
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub exists: bool,
    pub path: String,
    pub copy: Option<Vec<String>>,
    pub setup: Vec<String>,
    pub cleanup: Vec<String>,
    pub errors: Vec<String>,
    pub setup_approved: bool,
    pub cleanup_approved: bool,
    pub suggest: Vec<String>,
}

impl Config {
    pub fn pending(&self, kind: Kind) -> bool {
        match kind {
            Kind::Setup => !self.setup.is_empty() && !self.setup_approved,
            Kind::Cleanup => !self.cleanup.is_empty() && !self.cleanup_approved,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Setup,
    Cleanup,
}

impl Kind {
    pub fn wire(self) -> &'static str {
        match self {
            Kind::Setup => "setup",
            Kind::Cleanup => "cleanup",
        }
    }
}

pub fn dir_args(root: &str) -> Vec<Value> {
    vec![json!({ "dir": root })]
}

pub fn parse_config(reply: Reply) -> Result<Config, OpError> {
    let v = settled(reply)?;
    serde_json::from_value(v).map_err(|e| OpError { code: "failed".to_owned(), detail: Some(e.to_string()) })
}

pub fn approve_args(root: &str, kind: Kind) -> Vec<Value> {
    vec![json!({ "dir": root, "kind": kind.wire() })]
}

pub fn parse_approved(reply: Reply) -> Result<usize, OpError> {
    settled(reply).map(|v| v.get("commands").and_then(Value::as_array).map_or(0, Vec::len))
}

pub fn parse_suggested(reply: Reply) -> Result<(String, bool), OpError> {
    let v = settled(reply)?;
    Ok((v.get("path").and_then(Value::as_str).unwrap_or_default().to_owned(), v.get("existed") == Some(&Value::Bool(true))))
}

pub fn new_path(repo: &str, branch: &str) -> Option<String> {
    let name = branch.trim();
    is_valid_ref_name(name).then(|| worktree_path(repo, name))
}

pub fn main_checkout(git: &dyn GitSource, repo: &str) -> String {
    git.worktrees(repo).ok().and_then(|l| l.into_iter().next()).map_or_else(|| repo.to_owned(), |w| w.path)
}

pub fn git_op_error(e: &GitError) -> OpError {
    match e {
        GitError::InvalidName => OpError::new("invalid-name"),
        GitError::Rejected(s) => OpError { code: "git".to_owned(), detail: Some(s.lines().next().unwrap_or_default().to_owned()) },
        _ => OpError::new("failed"),
    }
}
