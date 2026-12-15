use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::clean::agent_id;
use super::layout::{leaves, LayoutNode, SplitDir, SplitNode};
use super::model::{base_of, Pane, PaneKind};
use super::num::{write_f64, write_opt_f64};

pub const CLOSED_MAX: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewFields {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<PaneKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "write_opt_f64")]
    pub line: Option<f64>,
}

pub fn is_term_kind(kind: Option<PaneKind>) -> bool {
    matches!(kind, None | Some(PaneKind::Term))
}

pub fn view_of(kind: Option<PaneKind>, url: Option<&str>, path: Option<&str>, line: Option<f64>) -> ViewFields {
    if is_term_kind(kind) {
        ViewFields::default()
    } else {
        ViewFields { kind, url: url.map(str::to_string), path: path.map(str::to_string), line }
    }
}

pub fn pane_view(p: &Pane) -> ViewFields {
    view_of(p.kind, p.url.as_deref(), p.path.as_deref(), p.line)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClosedPane {
    pub key: String,
    #[serde(flatten)]
    pub view: ViewFields,
    pub preset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opened_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    A,
    B,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClosedAnchor {
    pub sibling_key: String,
    pub group: Vec<String>,
    pub dir: SplitDir,
    pub side: Side,
    #[serde(serialize_with = "write_f64")]
    pub ratio: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outer: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClosedTab {
    pub root: LayoutNode,
    pub focus: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    pub index: usize,
    pub panes: Vec<ClosedPane>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClosedLoose {
    pub pane: ClosedPane,
    pub anchor: Option<ClosedAnchor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClosedEntry {
    pub id: u64,
    #[serde(serialize_with = "write_f64")]
    pub at: f64,
    pub tabs: Vec<ClosedTab>,
    pub loose: Vec<ClosedLoose>,
}

pub fn closed_panes(e: &ClosedEntry) -> Vec<&ClosedPane> {
    e.tabs.iter().flat_map(|t| t.panes.iter()).chain(e.loose.iter().map(|l| &l.pane)).collect()
}

fn solo(n: &LayoutNode) -> Option<&str> {
    match n {
        LayoutNode::Pane { pane } => Some(pane),
        LayoutNode::Group(g) => match g.node.as_ref() {
            LayoutNode::Pane { pane } => Some(pane),
            _ => None,
        },
        LayoutNode::Split(_) => None,
    }
}

pub fn anchor_of(root: &LayoutNode, key: &str) -> Option<ClosedAnchor> {
    match root {
        LayoutNode::Pane { .. } => None,
        LayoutNode::Group(g) => anchor_of(&g.node, key),
        LayoutNode::Split(s) => {
            for (side, child, other) in [(Side::A, &s.a, &s.b), (Side::B, &s.b, &s.a)] {
                if solo(child) != Some(key) {
                    continue;
                }
                let group = leaves(other);
                let sibling_key = if side == Side::A { group.first() } else { group.last() }.cloned().unwrap_or_default();
                let outer = child.is_group().then_some(true);
                return Some(ClosedAnchor { sibling_key, group, dir: s.dir, side, ratio: s.ratio, outer });
            }
            anchor_of(&s.a, key).or_else(|| anchor_of(&s.b, key))
        }
    }
}

pub fn wrap_group(n: &LayoutNode, want: &BTreeSet<String>, wrap: &dyn Fn(&LayoutNode) -> LayoutNode, outer: bool) -> Option<LayoutNode> {
    let keys = leaves(n);
    if let (LayoutNode::Group(g), false) = (n, outer) {
        if let Some(inner) = wrap_group(&g.node, want, wrap, outer) {
            let mut out = g.clone();
            out.node = Box::new(inner);
            return Some(LayoutNode::Group(out));
        }
    }
    if keys.len() == want.len() && keys.iter().all(|k| want.contains(k)) {
        return Some(wrap(n));
    }
    let LayoutNode::Split(s) = n else { return None };
    if !keys.iter().any(|k| want.contains(k)) {
        return None;
    }
    if let Some(a) = wrap_group(&s.a, want, wrap, outer) {
        return Some(LayoutNode::Split(SplitNode { a: Box::new(a), ..s.clone() }));
    }
    wrap_group(&s.b, want, wrap, outer).map(|b| LayoutNode::Split(SplitNode { b: Box::new(b), ..s.clone() }))
}

pub fn untouched(p: &Pane) -> bool {
    p.agent_session_id.as_deref().is_some_and(|id| !id.is_empty() && (p.minted_session.as_deref() == Some(id) || p.untouched_session.as_deref() == Some(id)))
}

pub fn resume_id_of(p: &Pane) -> Option<String> {
    if untouched(p) {
        p.resume.clone()
    } else {
        p.agent_session_id.clone().or_else(|| p.resume.clone())
    }
}

pub fn agent_live(p: &Pane) -> bool {
    if p.preset == "shell" {
        p.agent.as_deref().is_some_and(|a| !a.is_empty() && a != "shell")
    } else {
        p.agent.as_deref() != Some("shell")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReopenAs {
    pub preset: String,
    pub cwd: Option<String>,
    pub resume: Option<String>,
}

pub fn reopen_as(p: &Pane) -> ReopenAs {
    let work = p.work_cwd().map(str::to_string);
    if !p.is_term() {
        return ReopenAs { preset: p.preset.clone(), cwd: p.cwd.clone(), resume: None };
    }
    if p.preset != "shell" {
        let resume = agent_id(resume_id_of(p).as_deref());
        let cwd = if resume.is_some() { p.cwd.clone() } else { work };
        return ReopenAs { preset: p.preset.clone(), cwd, resume };
    }
    let typed = matches!(p.agent.as_deref(), Some("claude" | "codex")).then(|| agent_id(p.agent_session_id.as_deref())).flatten();
    match typed {
        Some(id) => ReopenAs { preset: p.agent.clone().unwrap_or_default(), cwd: work, resume: (!untouched(p)).then_some(id) },
        None => ReopenAs { preset: "shell".into(), cwd: work, resume: None },
    }
}

pub fn fallback_name(p: &Pane) -> String {
    match p.kind {
        Some(PaneKind::File) => Some(base_of(p.path.as_deref().unwrap_or(""))).filter(|s| !s.is_empty()).unwrap_or("file").to_string(),
        Some(PaneKind::Browser) => [p.title.as_deref(), p.url.as_deref()].into_iter().flatten().find(|s| !s.is_empty()).unwrap_or("browser").to_string(),
        None | Some(PaneKind::Term) => p.preset.clone(),
        Some(k) => serde_json::to_value(k).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_else(|| "pane".into()),
    }
}

pub fn closed_pane(p: &Pane, name: String) -> ClosedPane {
    let r = reopen_as(p);
    let some = |v: &Option<String>| v.clone().filter(|s| !s.is_empty());
    ClosedPane {
        key: p.key.clone(),
        view: pane_view(p),
        preset: r.preset,
        cwd: r.cwd,
        resume: r.resume,
        name,
        opened_by: some(&p.opened_by),
        project: some(&p.project),
        account: some(&p.account),
        job: some(&p.job),
    }
}

pub fn agent_now(preset: &str, agent: Option<&str>, terminal_id: Option<&str>, term: Option<(&str, Option<&str>)>) -> Option<String> {
    if let Some((_, provider)) = term.filter(|(s, _)| *s != "stale") {
        let live = provider.unwrap_or("claude");
        return (live != preset).then(|| live.to_string());
    }
    let linked = terminal_id.is_some_and(|t| !t.is_empty()) || agent.is_some_and(|a| !a.is_empty());
    (preset != "shell" && linked).then(|| "shell".to_string())
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untouched_session: Option<String>,
}

impl LinkPatch {
    pub fn apply(&self, p: &mut Pane) {
        if let Some(id) = &self.agent_session_id {
            p.agent_session_id = Some(id.clone());
        }
        p.minted_session = None;
        p.untouched_session = self.untouched_session.clone();
    }
}

pub fn session_link_patch(p: &Pane, id: &str, turned: bool) -> Option<LinkPatch> {
    if p.agent_session_id.as_deref() != Some(id) {
        return Some(LinkPatch { agent_session_id: Some(id.to_string()), untouched_session: (!turned).then(|| id.to_string()) });
    }
    let pending = p.minted_session.as_deref().is_some_and(|s| !s.is_empty()) || p.untouched_session.as_deref().is_some_and(|s| !s.is_empty());
    (turned && pending).then(LinkPatch::default)
}
