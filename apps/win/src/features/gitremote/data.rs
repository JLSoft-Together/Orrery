use crate::ui::icons::Icon;
use crate::vm::channels::Reply;
use crate::vm::git_remote::{OpError, settled};
use crate::vm::status::Status;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

pub const PR: &str = "ccm:gh-pr";
pub const CI: &str = "ccm:gh-ci";
pub const ISSUES: &str = "ccm:gh-issues";
pub const CI_MIN: Duration = Duration::from_secs(60);
pub const BODY_LINES: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Pr,
    Issues,
}

pub use crate::vm::fetch::Fetch;

#[derive(Clone, Copy, Debug, Default)]
pub struct Throttle {
    last: Option<Instant>,
}

impl Throttle {
    pub fn due(&self, now: Instant, min: Duration) -> bool {
        self.last.is_none_or(|l| now.saturating_duration_since(l) >= min)
    }

    pub fn mark(&mut self, now: Instant) {
        self.last = Some(now);
    }

    pub fn reset(&mut self) {
        self.last = None;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Pr {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub state: String,
    pub draft: bool,
    pub head: String,
    pub head_sha: String,
    pub base: String,
    pub mergeable: Option<bool>,
    pub mergeable_state: Option<String>,
}

pub fn parse_pr(reply: Reply) -> Result<Option<Pr>, OpError> {
    let v = settled(reply)?;
    match v.get("pr") {
        None | Some(Value::Null) => Ok(None),
        Some(p) => serde_json::from_value(p.clone()).map(Some).map_err(|e| OpError { code: "failed".to_owned(), detail: Some(e.to_string()) }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeGate {
    Ready,
    Draft,
    Closed,
    Conflicts,
    Blocked,
    Checking,
}

impl MergeGate {
    pub fn key(self) -> &'static str {
        match self {
            MergeGate::Ready => "w8.pr.gate.ready",
            MergeGate::Draft => "w8.pr.gate.draft",
            MergeGate::Closed => "w8.pr.gate.closed",
            MergeGate::Conflicts => "w8.pr.gate.conflicts",
            MergeGate::Blocked => "w8.pr.gate.blocked",
            MergeGate::Checking => "w8.pr.gate.checking",
        }
    }

    pub fn status(self) -> Status {
        match self {
            MergeGate::Ready => Status::Done,
            MergeGate::Conflicts | MergeGate::Blocked => Status::Error,
            MergeGate::Checking => Status::Working,
            MergeGate::Draft | MergeGate::Closed => Status::Idle,
        }
    }
}

pub fn merge_gate(pr: &Pr) -> MergeGate {
    if !pr.state.eq_ignore_ascii_case("open") {
        return MergeGate::Closed;
    }
    if pr.draft {
        return MergeGate::Draft;
    }
    match (pr.mergeable, pr.mergeable_state.as_deref()) {
        (Some(false), _) | (_, Some("dirty")) => MergeGate::Conflicts,
        (_, Some("blocked")) => MergeGate::Blocked,
        (None, _) => MergeGate::Checking,
        (Some(true), _) => MergeGate::Ready,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MergeMethod {
    #[default]
    Squash,
    Merge,
    Rebase,
}

impl MergeMethod {
    pub const ALL: [MergeMethod; 3] = [MergeMethod::Squash, MergeMethod::Merge, MergeMethod::Rebase];

    pub fn wire(self) -> &'static str {
        match self {
            MergeMethod::Squash => "squash",
            MergeMethod::Merge => "merge",
            MergeMethod::Rebase => "rebase",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            MergeMethod::Squash => "w8.pr.method.squash",
            MergeMethod::Merge => "w8.pr.method.merge",
            MergeMethod::Rebase => "w8.pr.method.rebase",
        }
    }
}

pub fn find_args(root: &str, head: &str) -> Vec<Value> {
    vec![json!({ "op": "find", "root": root, "head": head })]
}

pub fn merge_args(root: &str, pr: &Pr, method: MergeMethod, delete_branch: bool) -> Vec<Value> {
    vec![json!({
        "op": "merge", "root": root, "number": pr.number, "method": method.wire(), "sha": pr.head_sha,
        "base": pr.base, "head": pr.head, "deleteBranch": delete_branch,
    })]
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeOutcome {
    pub merged: bool,
    pub sha: Option<String>,
    pub branch_deleted: bool,
    pub delete_error: Option<String>,
}

pub fn parse_merge(reply: Reply) -> Result<MergeOutcome, OpError> {
    let v = settled(reply)?;
    let text = |x: &Value| x.as_str().map(str::to_owned);
    Ok(MergeOutcome {
        merged: v.get("merged") == Some(&Value::Bool(true)),
        sha: v.get("sha").and_then(text),
        branch_deleted: v.get("branchDeleted") == Some(&Value::Bool(true)),
        delete_error: v.get("deleteError").and_then(|e| e.get("error")).and_then(text),
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CiState {
    #[default]
    None,
    Neutral,
    Success,
    Failure,
    Pending,
}

impl CiState {
    pub fn parse(raw: &str) -> CiState {
        match raw {
            "success" => CiState::Success,
            "failure" => CiState::Failure,
            "pending" => CiState::Pending,
            "neutral" => CiState::Neutral,
            _ => CiState::None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            CiState::None => "w8.ci.none",
            CiState::Neutral => "w8.ci.neutral",
            CiState::Success => "w8.ci.success",
            CiState::Failure => "w8.ci.failure",
            CiState::Pending => "w8.ci.pending",
        }
    }

    pub fn status(self) -> Status {
        match self {
            CiState::Success => Status::Done,
            CiState::Failure => Status::Error,
            CiState::Pending => Status::Working,
            CiState::None | CiState::Neutral => Status::Idle,
        }
    }

    pub fn icon(self) -> Icon {
        self.status().icon()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CiRun {
    pub name: String,
    pub state: CiState,
    pub url: Option<String>,
    pub job_id: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ci {
    pub state: CiState,
    pub runs: Vec<CiRun>,
    pub sha: String,
}

pub fn status_args(root: &str, sha: &str) -> Vec<Value> {
    vec![json!({ "op": "status", "root": root, "sha": sha })]
}

pub fn parse_ci(reply: Reply) -> Result<Ci, OpError> {
    let v = settled(reply)?;
    let text = |x: &Value, k: &str| x.get(k).and_then(Value::as_str).map(str::to_owned);
    let runs = v
        .get("runs")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|r| CiRun { name: text(r, "name").unwrap_or_default(), state: CiState::parse(&text(r, "state").unwrap_or_default()), url: text(r, "url").filter(|u| safe_url(u)), job_id: r.get("jobId").and_then(Value::as_u64).filter(|n| *n > 0) }).collect())
        .unwrap_or_default();
    Ok(Ci { state: CiState::parse(&text(&v, "state").unwrap_or_default()), runs, sha: text(&v, "sha").unwrap_or_default() })
}

pub fn safe_url(url: &str) -> bool {
    url.starts_with("https://")
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub labels: Vec<String>,
    pub url: Option<String>,
    pub author: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct IssueDetail {
    pub number: u64,
    pub title: String,
    pub body: String,
    pub cut: bool,
    pub labels: Vec<String>,
    pub state: Option<String>,
    pub url: Option<String>,
}

pub fn issues_args(root: &str) -> Vec<Value> {
    vec![json!({ "op": "list", "root": root })]
}

pub fn issue_args(root: &str, number: u64) -> Vec<Value> {
    vec![json!({ "op": "view", "root": root, "number": number })]
}

pub fn parse_issues(reply: Reply) -> Result<Vec<Issue>, OpError> {
    let v = settled(reply)?;
    Ok(v.get("issues").and_then(Value::as_array).map(|a| a.iter().filter_map(|i| serde_json::from_value(i.clone()).ok()).collect()).unwrap_or_default())
}

pub fn parse_issue(reply: Reply) -> Result<IssueDetail, OpError> {
    let v = settled(reply)?;
    v.get("issue").and_then(|i| serde_json::from_value(i.clone()).ok()).ok_or(OpError::new("failed"))
}

pub fn body_preview(body: &str) -> String {
    body.lines().take(BODY_LINES).collect::<Vec<_>>().join("\n")
}

pub fn quiet_code(code: &str) -> bool {
    matches!(code, "gh.notGithub" | "no-remote" | "unavailable")
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "gh.notGithub" => "w8.err.notGithub",
        "gh.noAccount" => "w8.err.noAccount",
        "gh.noAccess" => "w8.err.noAccess",
        "gh.auth" => "w8.err.auth",
        "gh.scope" => "w8.err.scope",
        "gh.rateLimit" => "w8.err.rateLimit",
        "gh.notFound" => "w8.err.notFound",
        "gh.notMergeable" => "w8.err.notMergeable",
        "gh.conflict" => "w8.err.conflict",
        "gh.invalid" | "invalid" => "w8.err.invalid",
        "gh.http" | "network" => "w8.err.network",
        "gh.login" => "w8.err.login",
        "gh.missing" => "w8.err.missing",
        "gh.logGone" => "w8.err.logGone",
        "gh.issuesOff" => "w8.err.issuesOff",
        "gh.forkHead" => "w8.err.forkHead",
        "no-remote" => "w8.err.noRemote",
        "timeout" => "w8.err.timeout",
        "denied" => "w8.err.denied",
        "unavailable" => "w8.err.unavailable",
        _ => "w8.err.failed",
    }
}
