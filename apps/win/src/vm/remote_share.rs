use super::channels::{bool_of, list_of, num_of, str_of};
use super::status::Status;
use gpui::{App, Global};
use serde_json::{Value, json};
use std::sync::Arc;

pub const RELAY: &str = "ccm:remote-relay-status";
pub const PUSH: &str = "ccm:remote-push-status";
pub const GUEST: &str = "ccm:remote-guest";
pub const INSTALL: &str = "ccm:remote-install";
pub const TTL_PRESETS: [u64; 4] = [1800, 3600, 14_400, 86_400];
pub const TTL_MIN: u64 = 1800;
pub const TTL_MAX: u64 = 86_400;
pub const PANES_MAX: usize = 16;
pub const AGENTS: [&str; 3] = ["claude", "codex", "shell"];

#[derive(Clone, Debug, PartialEq)]
pub struct Relay {
    pub state: String,
    pub url: Option<String>,
    pub account: Option<String>,
    pub error: Option<String>,
    pub warning: Option<String>,
    pub update: bool,
}

impl Relay {
    pub fn parse(v: &Value) -> Relay {
        let opt = |k: &str| str_of(v, k).filter(|s| !s.is_empty()).map(str::to_owned);
        Relay { state: str_of(v, "state").unwrap_or("none").to_owned(), url: opt("url"), account: opt("account"), error: opt("error"), warning: opt("warning"), update: bool_of(v, "updateAvailable") }
    }

    pub fn on(&self) -> bool {
        self.state == "ready"
    }

    pub fn busy(&self) -> bool {
        self.state == "deploying"
    }

    pub fn status(&self) -> Status {
        match self.state.as_str() {
            "ready" => Status::Done,
            "deploying" => Status::Working,
            "error" => Status::Error,
            _ => Status::Idle,
        }
    }

    pub fn key(&self) -> &'static str {
        match self.state.as_str() {
            "ready" => "remote.relay.state.ready",
            "deploying" => "remote.relay.state.deploying",
            "error" => "remote.relay.state.error",
            _ => "remote.relay.state.none",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub id: String,
    pub name: String,
}

pub fn accounts(v: &Value) -> Vec<Account> {
    list_of(v, "accounts").iter().filter_map(|a| Some(Account { id: str_of(a, "id")?.to_owned(), name: str_of(a, "name").unwrap_or("").to_owned() })).collect()
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Push {
    pub configured: bool,
    pub tokens: u64,
    pub project: Option<String>,
    pub error: Option<String>,
}

impl Push {
    pub fn parse(v: &Value) -> Push {
        Push {
            configured: bool_of(v, "configured"),
            tokens: num_of(v, "tokens").unwrap_or(0.0) as u64,
            project: str_of(v, "projectId").filter(|s| !s.is_empty()).map(str::to_owned),
            error: str_of(v, "error").filter(|s| !s.is_empty()).map(str::to_owned),
        }
    }
}

pub fn push_device_args(id: &str, on: bool) -> Vec<Value> {
    vec![json!({ "deviceId": id, "on": on })]
}

pub fn push_content_args(id: &str, content: bool) -> Vec<Value> {
    vec![json!({ "deviceId": id, "content": content })]
}

pub fn push_test_args(id: &str) -> Vec<Value> {
    vec![json!({ "deviceId": id })]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkState {
    Waiting,
    Open,
    Used,
    Expired,
}

impl LinkState {
    pub fn status(self) -> Status {
        match self {
            LinkState::Waiting => Status::Waiting,
            LinkState::Open => Status::Working,
            LinkState::Used => Status::Idle,
            LinkState::Expired => Status::Stale,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            LinkState::Waiting => "remote.share.state.waiting",
            LinkState::Open => "remote.share.state.open",
            LinkState::Used => "remote.share.state.used",
            LinkState::Expired => "remote.share.state.expired",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuestLink {
    pub id: String,
    pub panes: usize,
    pub exp: u64,
    pub used: bool,
    pub live: bool,
}

impl GuestLink {
    pub fn state(&self, now: u64) -> LinkState {
        if self.live {
            LinkState::Open
        } else if now >= self.exp {
            LinkState::Expired
        } else if self.used {
            LinkState::Used
        } else {
            LinkState::Waiting
        }
    }
}

pub fn guest_links(v: &Value) -> Vec<GuestLink> {
    list_of(v, "links")
        .iter()
        .filter_map(|l| {
            Some(GuestLink { id: str_of(l, "id")?.to_owned(), panes: list_of(l, "panes").len(), exp: num_of(l, "exp").unwrap_or(0.0) as u64, used: bool_of(l, "used"), live: bool_of(l, "live") })
        })
        .collect()
}

pub fn guest_list() -> Vec<Value> {
    vec![json!({ "op": "list" })]
}

pub fn guest_revoke(id: &str) -> Vec<Value> {
    vec![json!({ "op": "revoke", "id": id })]
}

pub fn guest_create(panes: &[String], ttl: u64) -> Option<Vec<Value>> {
    let ok = !panes.is_empty() && panes.len() <= PANES_MAX && (TTL_MIN..=TTL_MAX).contains(&ttl);
    ok.then(|| vec![json!({ "op": "create", "panes": panes, "ttl": ttl })])
}

pub fn ttl_key(ttl: u64) -> (&'static str, u64) {
    if ttl < 3600 { ("remote.share.ttl.min", ttl / 60) } else { ("remote.share.ttl.hour", ttl / 3600) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SharePane {
    pub key: String,
    pub agent: String,
    pub title: String,
}

pub fn share_panes(summary: &Value) -> Vec<SharePane> {
    list_of(summary, "tabs")
        .iter()
        .flat_map(|t| list_of(t, "panes").iter())
        .filter(|p| str_of(p, "kind").unwrap_or("term") == "term")
        .filter_map(|p| {
            let agent = str_of(p, "agent").filter(|a| !a.is_empty()).or_else(|| str_of(p, "preset"))?;
            AGENTS.contains(&agent).then(|| SharePane { key: str_of(p, "key").unwrap_or("").to_owned(), agent: agent.to_owned(), title: str_of(p, "title").unwrap_or("").to_owned() })
        })
        .filter(|p| !p.key.is_empty())
        .take(PANES_MAX * 4)
        .collect()
}

pub trait PaneSource: Send + Sync {
    fn summary(&self) -> Option<Value>;
}

pub struct SharePanes(pub Arc<dyn PaneSource>);

impl Global for SharePanes {}

pub fn install(source: Arc<dyn PaneSource>, cx: &mut App) {
    cx.set_global(SharePanes(source));
}

pub fn panes(cx: &App) -> Vec<SharePane> {
    cx.try_global::<SharePanes>().and_then(|s| s.0.summary()).map(|s| share_panes(&s)).unwrap_or_default()
}

#[cfg(feature = "host")]
pub struct CorePanes(pub Arc<super::core_source::CoreSlot>);

#[cfg(feature = "host")]
impl PaneSource for CorePanes {
    fn summary(&self) -> Option<Value> {
        self.0.core().and_then(|c| c.remote().and_then(|r| r.guest_summary()))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Apk {
    pub name: Option<String>,
    pub size: u64,
    pub source: Option<String>,
    pub version: String,
    pub missing: bool,
    pub running: bool,
}

impl Apk {
    pub fn parse(v: &Value) -> Apk {
        let apk = v.get("apk").filter(|a| a.is_object());
        Apk {
            name: apk.and_then(|a| str_of(a, "name")).map(str::to_owned),
            size: apk.and_then(|a| num_of(a, "size")).unwrap_or(0.0) as u64,
            source: str_of(v, "source").map(str::to_owned),
            version: str_of(v, "version").unwrap_or("").to_owned(),
            missing: bool_of(v, "missing"),
            running: bool_of(v, "running"),
        }
    }
}

pub fn install_op(op: &str) -> Vec<Value> {
    vec![json!({ "op": op })]
}

pub fn install_links(v: &Value) -> Vec<String> {
    let (Some(page), Some(port)) = (str_of(v, "page"), num_of(v, "port").filter(|p| *p > 0.0)) else { return Vec::new() };
    list_of(v, "addresses").iter().filter_map(Value::as_str).map(|a| if a.contains(':') { format!("http://[{a}]:{port:.0}{page}") } else { format!("http://{a}:{port:.0}{page}") }).collect()
}

pub fn megabytes(size: u64) -> String {
    format!("{:.1} MB", size as f64 / 1_048_576.0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Created {
    pub id: String,
    pub url: String,
    pub exp: u64,
}

pub fn created_of(v: &Value) -> Option<Created> {
    Some(Created { id: str_of(v, "id")?.to_owned(), url: str_of(v, "url")?.to_owned(), exp: num_of(v, "exp").unwrap_or(0.0) as u64 })
}

#[derive(Default)]
pub struct RemoteUi {
    pub busy: Option<&'static str>,
    pub failed: Option<String>,
    pub accounts: Vec<Account>,
    pub pick_quick: bool,
    pub picked: Vec<String>,
    pub ttl: u64,
    pub created: Option<Created>,
    pub panes: Vec<SharePane>,
    pub seq: super::remote_model::ReplySeq,
    pub install: Option<(Vec<String>, u64)>,
    pub guard_rev: Option<u64>,
    pub guest_rev: Option<u64>,
    pub log_all: bool,
}

impl RemoteUi {
    pub fn ttl(&self) -> u64 {
        if self.ttl == 0 { TTL_PRESETS[0] } else { self.ttl }
    }

    pub fn toggle_pane(&mut self, key: &str) {
        if let Some(i) = self.picked.iter().position(|k| k == key) {
            self.picked.remove(i);
        } else if self.picked.len() < PANES_MAX {
            self.picked.push(key.to_owned());
        }
    }

    pub fn keep_known(&mut self, known: &[SharePane]) {
        self.picked.retain(|k| known.iter().any(|p| &p.key == k));
    }

    pub fn prune_created(&mut self, links: &[GuestLink], now: u64) {
        let keep = self.created.as_ref().is_some_and(|c| links.iter().any(|l| l.id == c.id && !l.used && l.exp > now && c.exp > now));
        if !keep {
            self.created = None;
        }
    }

    pub fn set_panes(&mut self, panes: Vec<SharePane>) {
        self.keep_known(&panes);
        self.panes = panes;
    }
}

#[cfg(test)]
#[path = "remote_share_tests.rs"]
mod tests;
