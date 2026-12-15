use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::counts::tray_mask_secrets;
use super::inbox::RemoteInbox;
use super::status::{wait_reason, WaitReason};
use crate::js::{collapse_space, cut_utf16, js_trim};
use crate::remote::{num_value, ser_num};
use crate::workspace::layout::{groups_of, leaves, LayoutNode, SplitDir};
use crate::workspace::{Attention, Pane, PaneKind, PaneState, Tab};

pub const REMOTE_TITLE_MAX: usize = 120;
pub const REMOTE_QUESTION_MAX: usize = 300;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PaneFacts {
    pub title: String,
    pub rail: String,
    pub busy: bool,
    pub subagents: f64,
    pub waiting_for: Option<String>,
    pub branch: Option<String>,
}

pub type PaneMap<'a, T> = &'a dyn Fn(&Pane) -> T;

pub struct SummaryInput<'a> {
    pub tabs: &'a [Tab],
    pub panes: &'a [Pane],
    pub closed_count: f64,
    pub facts: PaneMap<'a, PaneFacts>,
    pub inbox: Option<PaneMap<'a, Option<RemoteInbox>>>,
    pub menu: Option<PaneMap<'a, Option<Value>>>,
    pub snoozed: Option<PaneMap<'a, bool>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TreeLike {
    Pane {
        pane: String,
    },
    Split {
        dir: SplitDir,
        #[serde(serialize_with = "ser_num")]
        ratio: f64,
        a: Box<TreeLike>,
        b: Box<TreeLike>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemotePane {
    pub key: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    pub state: PaneState,
    pub rail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_text: Option<WaitReason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention: Option<Attention>,
    #[serde(serialize_with = "ser_num")]
    pub subagents: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_id: Option<String>,
    pub dirty: bool,
    pub busy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inbox: Option<RemoteInbox>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snoozed: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaneGroup {
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "crate::remote::ser_opt_num")]
    pub tone: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folded: Option<bool>,
    pub panes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteTab {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    pub tree: TreeLike,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<PaneGroup>>,
    pub panes: Vec<RemotePane>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSnapshot {
    #[serde(serialize_with = "ser_num")]
    pub rev: f64,
    pub tabs: Vec<RemoteTab>,
    #[serde(serialize_with = "ser_num")]
    pub closed_count: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inbox: Option<bool>,
}

pub fn question_of(waiting_for: Option<&str>) -> Option<String> {
    let text = tray_mask_secrets(js_trim(&collapse_space(waiting_for.unwrap_or(""))));
    (!text.is_empty()).then(|| cut_utf16(&text, REMOTE_QUESTION_MAX).to_string())
}

fn tree_of(n: &LayoutNode) -> TreeLike {
    match n {
        LayoutNode::Pane { pane } => TreeLike::Pane { pane: pane.clone() },
        LayoutNode::Group(g) => tree_of(&g.node),
        LayoutNode::Split(s) => TreeLike::Split { dir: s.dir, ratio: s.ratio, a: Box::new(tree_of(&s.a)), b: Box::new(tree_of(&s.b)) },
    }
}

fn clip(s: &str) -> String {
    cut_utf16(s, REMOTE_TITLE_MAX).to_string()
}

fn base_name(p: &str) -> String {
    let trimmed = p.trim_end_matches(['/', '\\']);
    trimmed.rsplit(['/', '\\']).next().unwrap_or("").to_string()
}

fn view_title(pane: &Pane, fallback: &str) -> String {
    match (&pane.kind, pane.path.as_deref().filter(|p| !p.is_empty())) {
        (Some(PaneKind::File), Some(path)) => base_name(path),
        _ => fallback.to_string(),
    }
}

fn kind_name(k: Option<PaneKind>) -> &'static str {
    match k {
        None | Some(PaneKind::Term) => "term",
        Some(PaneKind::Browser) => "browser",
        Some(PaneKind::File) => "file",
        Some(PaneKind::Changes) => "changes",
        Some(PaneKind::Log) => "log",
        Some(PaneKind::Run) => "run",
    }
}

fn inbox_of(x: Option<RemoteInbox>) -> Option<RemoteInbox> {
    let x = x?;
    let keep = |v: Option<String>| v.filter(|s| !s.is_empty()).map(|s| clip(&s));
    Some(RemoteInbox { reason: x.reason, since: x.since.filter(|s| !s.is_empty()), file: keep(x.file), peer: keep(x.peer) })
}

fn pane_of(pane: &Pane, facts: &PaneFacts, inbox: Option<RemoteInbox>, menu: Option<Value>, snoozed: bool) -> RemotePane {
    let term = pane.is_term();
    let asked = facts.rail == "asked";
    let question = (term && menu.is_none() && asked).then(|| question_of(facts.waiting_for.as_deref())).flatten();
    let cwd = if term {
        pane.work_cwd().map(String::from)
    } else if matches!(pane.kind, Some(PaneKind::Run | PaneKind::Changes | PaneKind::Log)) {
        pane.root.clone().or_else(|| pane.cwd.clone())
    } else {
        None
    }
    .filter(|c| !c.is_empty());
    let branch = facts.branch.clone().or_else(|| pane.branch.clone()).filter(|b| !b.is_empty());
    RemotePane {
        key: pane.key.clone(),
        kind: kind_name(pane.kind).to_string(),
        preset: term.then(|| pane.preset.clone()),
        agent: term.then(|| pane.preset_now().to_string()),
        title: clip(&if term { facts.title.clone() } else { view_title(pane, &facts.title) }),
        cwd,
        branch,
        state: pane.state,
        rail: facts.rail.clone(),
        wait_text: asked.then(|| wait_reason(facts.waiting_for.as_deref())),
        attention: pane.attention,
        subagents: facts.subagents,
        session_id: pane.session_id.clone().filter(|s| !s.is_empty()),
        terminal_id: pane.terminal_id.clone().filter(|s| !s.is_empty()),
        dirty: pane.dirty == Some(true),
        busy: facts.busy,
        inbox,
        menu,
        question,
        snoozed: snoozed.then_some(true),
    }
}

pub fn groups_of_tab(root: &LayoutNode) -> Vec<PaneGroup> {
    groups_of(root)
        .into_iter()
        .map(|g| PaneGroup {
            project: g.project,
            name: g.meta.name.filter(|n| !n.is_empty()).map(|n| clip(&n)),
            tone: g.meta.tone,
            folded: g.meta.folded.filter(|f| *f),
            panes: g.keys,
        })
        .collect()
}

pub fn build_summary(input: &SummaryInput<'_>, rev: f64) -> RemoteSnapshot {
    let tabs = input
        .tabs
        .iter()
        .map(|tab| {
            let groups = groups_of_tab(&tab.root);
            let panes = leaves(&tab.root)
                .iter()
                .filter_map(|k| input.panes.iter().find(|p| &p.key == k))
                .map(|pane| {
                    let menu = if pane.is_term() { input.menu.and_then(|f| f(pane)) } else { None };
                    pane_of(pane, &(input.facts)(pane), input.inbox.and_then(|f| inbox_of(f(pane))), menu, input.snoozed.is_some_and(|f| f(pane)))
                })
                .collect();
            RemoteTab {
                key: tab.key.clone(),
                name: tab.name.clone().filter(|n| !n.is_empty()),
                project: tab.project.clone().filter(|n| !n.is_empty()),
                tree: tree_of(&tab.root),
                zoom: tab.zoom.clone().filter(|n| !n.is_empty()),
                folded: tab.folded.filter(|f| *f),
                groups: (!groups.is_empty()).then_some(groups),
                panes,
            }
        })
        .collect();
    RemoteSnapshot { rev, tabs, closed_count: input.closed_count, inbox: input.inbox.map(|_| true) }
}

pub fn summary_hash(s: &RemoteSnapshot) -> String {
    let closed = num_value(s.closed_count);
    serde_json::to_string(&(&s.tabs, &closed, s.inbox.unwrap_or(false))).unwrap_or_default()
}
