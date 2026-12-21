use super::channels::{ChannelError, Channels, Reply, hub};
use core_vm::git_refs::LogCommit;
use gpui::{AppContext, Context};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const FETCH: &str = "ccm:git-fetch";
pub const BRANCH_CREATE: &str = "ccm:git-branch-create";
pub const BRANCH_DELETE: &str = "ccm:git-branch-delete";
pub const BRANCH_UPDATE: &str = "ccm:git-branch-update";
pub const PUSH_PREVIEW: &str = "ccm:git-push-preview";
pub const PUSH: &str = "ccm:git-push";
pub const STASH: &str = "ccm:git-stash";
pub const ACCOUNTS: &str = "ccm:gh-accounts";
pub const REPO_ACCOUNT: &str = "ccm:gh-repo-account";
pub const REPO_ACCOUNT_SET: &str = "ccm:gh-repo-account-set";
pub const REGISTER: &str = "ccm:log-refs";
pub const REQUEST_ACCESS: &str = "ccm:request-access";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpError {
    pub code: String,
    pub detail: Option<String>,
}

impl OpError {
    pub fn new(code: &str) -> OpError {
        OpError { code: code.to_owned(), detail: None }
    }

    pub fn cancelled(&self) -> bool {
        self.code == "cancelled"
    }

    fn of_channel(e: &ChannelError) -> OpError {
        OpError { code: "unavailable".to_owned(), detail: Some(e.detail()).filter(|d| !d.is_empty()) }
    }

    fn of_value(v: &Value) -> OpError {
        let pick = |k: &str| v.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
        OpError { code: pick("error").unwrap_or_else(|| "failed".to_owned()), detail: pick("detail") }
    }
}

pub type OpResult = Result<(), OpError>;

pub(crate) fn is_ok(v: &Value) -> bool {
    v.get("ok") == Some(&Value::Bool(true))
}

pub(crate) fn settled(reply: Reply) -> Result<Value, OpError> {
    match reply {
        Ok(v) if is_ok(&v) => Ok(v),
        Ok(v) => Err(OpError::of_value(&v)),
        Err(e) => Err(OpError::of_channel(&e)),
    }
}

fn typed<T: serde::de::DeserializeOwned>(reply: Reply) -> Result<T, OpError> {
    settled(reply).and_then(|v| serde_json::from_value(v).map_err(|e| OpError { code: "failed".to_owned(), detail: Some(e.to_string()) }))
}

pub fn op_result(reply: Reply) -> OpResult {
    settled(reply).map(|_| ())
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushPreview {
    #[serde(default)]
    pub head: String,
    pub local: String,
    pub remotes: Vec<String>,
    pub remote: String,
    pub branch: String,
    pub has_upstream: bool,
    pub exists: bool,
    pub commits: Vec<LogCommit>,
    #[serde(default)]
    pub more: bool,
}

pub fn preview_result(reply: Reply) -> Result<PushPreview, OpError> {
    typed(reply)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushReq {
    pub root: String,
    #[serde(rename = "ref")]
    pub reference: String,
    pub remote: String,
    pub branch: String,
    pub set_upstream: bool,
    pub scan: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
}

impl PushReq {
    pub fn args(&self) -> Vec<Value> {
        vec![serde_json::to_value(self).unwrap_or(Value::Null)]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretSpot {
    pub path: String,
    pub line: u64,
    pub kind: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SecretStop {
    pub spots: Vec<SecretSpot>,
    pub truncated: bool,
    pub scan_failed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushOutcome {
    Done,
    NoUpstream(String),
    Blocked(SecretStop),
    Failed(OpError),
}

pub fn push_outcome(reply: Reply) -> PushOutcome {
    let detail = reply.as_ref().ok().filter(|v| is_ok(v)).and_then(|v| v.get("detail")).and_then(Value::as_str).map(str::to_owned);
    match &reply {
        _ if detail.is_some() => PushOutcome::NoUpstream(detail.unwrap_or_default()),
        Ok(v) if !is_ok(v) && v.get("error") == Some(&json!("secrets")) => {
            let hits = v.get("hits").and_then(Value::as_array).cloned().unwrap_or_default();
            let spots: Vec<SecretSpot> = hits
                .iter()
                .map(|h| SecretSpot {
                    path: h.get("path").and_then(Value::as_str).unwrap_or_default().to_owned(),
                    line: h.get("line").and_then(Value::as_u64).unwrap_or(0),
                    kind: h.get("kind").and_then(Value::as_str).unwrap_or("other").to_owned(),
                })
                .collect();
            PushOutcome::Blocked(SecretStop { scan_failed: spots.is_empty(), truncated: v.get("truncated") == Some(&Value::Bool(true)), spots })
        }
        _ => match op_result(reply) {
            Ok(()) => PushOutcome::Done,
            Err(e) => PushOutcome::Failed(e),
        },
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct StashItem {
    pub hash: String,
    pub index: i64,
    pub time: i64,
    pub untracked: bool,
    pub branch: String,
    pub message: String,
}

pub fn stash_list(reply: Reply) -> Result<Vec<StashItem>, OpError> {
    let v = settled(reply)?;
    Ok(v.get("stashes").and_then(Value::as_array).map(|a| a.iter().filter_map(|s| serde_json::from_value(s.clone()).ok()).collect()).unwrap_or_default())
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GhAccount {
    pub id: String,
    #[serde(default)]
    pub login: Option<String>,
}

impl GhAccount {
    pub fn label(&self) -> &str {
        self.login.as_deref().unwrap_or(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GhRepo {
    pub owner: String,
    pub repo: String,
    pub choice: String,
    #[serde(default)]
    pub account: Option<GhAccount>,
    #[serde(default)]
    pub access: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GhState {
    pub repo: Option<GhRepo>,
    pub accounts: Vec<GhAccount>,
}

fn gh_state(repo: Reply, accounts: Reply) -> GhState {
    let repo = repo.ok().filter(|v| v.get("github") == Some(&Value::Bool(true))).and_then(|v| serde_json::from_value(v).ok());
    let accounts = settled(accounts).ok().and_then(|v| v.get("accounts").cloned()).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    GhState { repo, accounts }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Ask,
    Quiet,
}

fn denied(reply: &Reply) -> bool {
    matches!(reply, Ok(v) if !is_ok(v) && v.get("error") == Some(&json!("denied")))
}

fn register(hub: &dyn Channels, cwd: &str) -> bool {
    hub.call(REGISTER, &[json!(cwd)]).is_ok_and(|v| is_ok(&v))
}

pub fn call_repo(hub: &dyn Channels, cwd: &str, channel: &str, args: &[Value], access: Access) -> Reply {
    let first = hub.call(channel, args);
    if !denied(&first) {
        return first;
    }
    let open = register(hub, cwd) || (access == Access::Ask && hub.call(REQUEST_ACCESS, &[json!(cwd)]) == Ok(Value::Bool(true)) && register(hub, cwd));
    if !open {
        return first;
    }
    let second = hub.call(channel, args);
    let names_ref = args.first().is_some_and(|a| a.get("ref").is_some());
    if names_ref && denied(&second) { Ok(json!({ "ok": false, "error": "gone" })) } else { second }
}

pub fn ask<V: 'static>(cx: &mut Context<V>, cwd: &str, channel: &'static str, args: Vec<Value>, access: Access, done: impl FnOnce(&mut V, Reply, &mut Context<V>) + 'static) {
    let (hub, cwd) = (hub(cx), cwd.to_owned());
    let task = cx.background_spawn(async move { call_repo(hub.as_ref(), &cwd, channel, &args, access) });
    cx.spawn(async move |this, cx| {
        let reply = task.await;
        let _ = this.update(cx, |v, cx| done(v, reply, cx));
    })
    .detach();
}

pub fn ask_account<V: 'static>(cx: &mut Context<V>, root: &str, remote: &str, choice: Option<String>, done: impl FnOnce(&mut V, bool, GhState, &mut Context<V>) + 'static) {
    let (hub, root, remote) = (hub(cx), root.to_owned(), remote.to_owned());
    let task = cx.background_spawn(async move {
        let saved = choice.is_none_or(|c| hub.call(REPO_ACCOUNT_SET, &[json!({ "root": root, "choice": c })]) == Ok(Value::Bool(true)));
        let repo = hub.call(REPO_ACCOUNT, &[json!({ "root": root, "remote": remote })]);
        (saved, gh_state(repo, hub.call(ACCOUNTS, &[])))
    });
    cx.spawn(async move |this, cx| {
        let (saved, state) = task.await;
        let _ = this.update(cx, |v, cx| done(v, saved, state, cx));
    })
    .detach();
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "denied" => "log.branches.error.denied",
        "gone" => "log.branches.error.gone",
        "stale" => "log.branches.error.stale",
        "account" => "log.branches.error.account",
        "invalid" => "log.branches.error.invalid",
        "exists" => "log.branches.error.exists",
        "not-merged" => "log.branches.error.notMerged",
        "current" => "log.branches.error.current",
        "conflict" => "log.branches.error.conflict",
        "no-upstream" => "log.branches.error.noUpstream",
        "non-ff" => "log.branches.error.nonFf",
        "remote-rejected" => "log.branches.error.remoteRejected",
        "no-remote" => "log.branches.error.noRemote",
        "auth" => "log.branches.error.auth",
        "timeout" => "log.branches.error.timeout",
        "unavailable" => "log.branches.error.unavailable",
        _ => "log.branches.error.failed",
    }
}

pub fn secret_kind_key(kind: &str) -> String {
    let known = super::secret_guard::SECRET_KINDS.contains(&kind);
    format!("secretGuard.kind.{}", if known { kind } else { "other" })
}

#[cfg(test)]
mod tests;
