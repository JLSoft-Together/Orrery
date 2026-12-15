use serde::{Deserialize, Serialize};

use crate::workspace::num::write_f64;
use crate::workspace::Pane;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RailState {
    Failed,
    Asked,
    Ended,
    Working,
    Subagents,
    Done,
    Starting,
    #[default]
    Idle,
    Parked,
}

impl RailState {
    pub fn as_str(self) -> &'static str {
        match self {
            RailState::Failed => "failed",
            RailState::Asked => "asked",
            RailState::Ended => "ended",
            RailState::Working => "working",
            RailState::Subagents => "subagents",
            RailState::Done => "done",
            RailState::Starting => "starting",
            RailState::Idle => "idle",
            RailState::Parked => "parked",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunBadge {
    Busy,
    Running,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RailSession {
    pub status: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(default)]
    pub subagents: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeerDir {
    Out,
    In,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeerKind {
    Message,
    Opened,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RailPeer {
    pub dir: PeerDir,
    pub kind: PeerKind,
    pub other: Option<String>,
    pub name: String,
    pub inside: bool,
    #[serde(serialize_with = "write_f64")]
    pub peers: f64,
    #[serde(serialize_with = "write_f64")]
    pub n: f64,
    #[serde(serialize_with = "write_f64")]
    pub at: f64,
    #[serde(serialize_with = "write_f64")]
    pub until: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowKind {
    #[default]
    Agent,
    Shell,
    Other,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[serde(rename_all = "camelCase")]
pub struct RailRow {
    pub key: String,
    pub pane_key: String,
    pub tab_key: String,
    pub kind: RowKind,
    pub pane: Pane,
    pub preset: String,
    pub agent: String,
    pub task: Option<String>,
    pub ordinal: String,
    pub state: RailState,
    #[serde(serialize_with = "write_f64")]
    pub subagents: f64,
    pub run: Option<RunBadge>,
    #[serde(serialize_with = "write_f64")]
    pub since: f64,
    pub focused: bool,
    pub tab_active: bool,
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<RailPeer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RailGroupProject {
    pub key: String,
    pub name: String,
    #[serde(serialize_with = "write_f64")]
    pub tone: f64,
    pub count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RailGroup {
    pub key: String,
    pub tab_key: String,
    pub title: String,
    pub named: bool,
    pub count: usize,
    pub state: RailState,
    #[serde(serialize_with = "write_f64")]
    pub subagents: f64,
    pub folded: bool,
    pub tab_active: bool,
    pub focused: bool,
    pub pane_keys: Vec<String>,
    pub lead: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<RailPeer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projects: Option<Vec<RailGroupProject>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum RailItem {
    Group { key: String, group: RailGroup },
    Sub { key: String, project: RailGroupProject, group: RailGroup },
    Row { key: String, row: Box<RailRow>, group: Option<RailGroup> },
}

impl RailItem {
    pub fn key(&self) -> &str {
        match self {
            RailItem::Group { key, .. } | RailItem::Sub { key, .. } | RailItem::Row { key, .. } => key,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckoutTag {
    Worktree,
    Folder,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RailCheckout {
    pub key: String,
    pub path: Option<String>,
    pub branch: Option<String>,
    pub tag: Option<CheckoutTag>,
    pub primary: bool,
    pub active: bool,
    pub rows: Vec<RailRow>,
    pub groups: Vec<RailGroup>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[serde(rename_all = "camelCase")]
pub struct RailCluster {
    pub key: String,
    pub aliases: Vec<String>,
    pub name: String,
    pub root: Option<String>,
    pub live: bool,
    pub active: bool,
    pub needs: usize,
    pub failed: usize,
    pub checkouts: Vec<RailCheckout>,
    pub tab_keys: Vec<String>,
    pub history: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<RailPeer>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepoFacts {
    pub key: String,
    pub top: String,
    pub main: Option<String>,
    pub repo: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateWord {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "crate::workspace::num::write_opt_f64")]
    pub n: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lines {
    pub first: String,
    pub second: String,
}
