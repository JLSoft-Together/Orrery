use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::layout::{groups_of, leaves, LayoutNode};
use super::num::write_opt_f64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaneState {
    Parked,
    Starting,
    #[default]
    Running,
    Exited,
    Gone,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaneKind {
    Term,
    Browser,
    File,
    Changes,
    Log,
    Run,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Attention {
    Waiting,
    Done,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShellLast {
    #[serde(serialize_with = "super::num::write_f64")]
    pub code: f64,
    #[serde(serialize_with = "super::num::write_f64")]
    pub ms: f64,
    pub command: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pane {
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<PaneKind>,
    pub preset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "write_opt_f64")]
    pub line: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dirty: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "write_opt_f64")]
    pub focused_at: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minted_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untouched_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention: Option<Attention>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shell_last: Option<ShellLast>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ran_command: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_type_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_ticket: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fork: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefill_submit: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefill_now: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_keys: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opened_by: Option<String>,
    pub state: PaneState,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    pub key: String,
    pub root: LayoutNode,
    pub focus: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<String>,
}

impl Pane {
    pub fn new(key: &str, preset: &str, state: PaneState) -> Pane {
        Pane { key: key.to_string(), preset: preset.to_string(), state, ..Pane::default() }
    }

    pub fn is_term(&self) -> bool {
        matches!(self.kind, None | Some(PaneKind::Term))
    }

    pub fn preset_now(&self) -> &str {
        self.agent.as_deref().unwrap_or(&self.preset)
    }

    pub fn work_cwd(&self) -> Option<&str> {
        self.live_cwd.as_deref().or(self.cwd.as_deref())
    }
}

pub fn base_of(p: &str) -> &str {
    match p.rfind(['/', '\\']) {
        Some(i) => &p[i + 1..],
        None => p,
    }
}

pub fn folder_name(dir: &str) -> String {
    dir.split(['/', '\\']).rfind(|s| !s.is_empty()).unwrap_or(dir).to_string()
}

fn is_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

pub fn project_of(dir: Option<&str>) -> Option<String> {
    let dir = dir.filter(|d| !d.is_empty())?;
    if dir.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return Some(dir.to_string());
    }
    let seps: Vec<usize> = dir.char_indices().filter(|(_, c)| is_sep(*c)).map(|(i, _)| i).collect();
    for (n, &i) in seps.iter().enumerate().rev() {
        let Some(&j) = seps.get(n + 1) else { continue };
        let seg = &dir[i + 1..j];
        let Some(name) = seg.strip_suffix("-wt") else { continue };
        let after = &dir[j + 1..];
        let next = after.find(is_sep).map_or(after, |k| &after[..k]);
        if !name.is_empty() && !next.is_empty() {
            return Some(format!("{}{}", &dir[..=i], name));
        }
    }
    Some(dir.to_string())
}

pub fn primary_pane_key<'a>(root: &LayoutNode, pane_of: &dyn Fn(&str) -> Option<&'a Pane>) -> String {
    let keys = leaves(root);
    keys.iter().find(|k| pane_of(k).is_some_and(Pane::is_term)).or(keys.first()).cloned().unwrap_or_default()
}

pub fn tab_project<'a>(tab: &Tab, pane_of: &dyn Fn(&str) -> Option<&'a Pane>) -> Option<String> {
    tab.project.clone().or_else(|| pane_of(&primary_pane_key(&tab.root, pane_of)).and_then(|p| p.cwd.clone()))
}

pub fn pane_project_of<'a>(tab: Option<&Tab>, pane: &Pane, pane_of: &dyn Fn(&str) -> Option<&'a Pane>) -> Option<String> {
    let group = tab.filter(|_| !pane.key.is_empty()).and_then(|t| super::layout::group_of(&t.root, &pane.key)).filter(|g| !g.is_empty());
    group.or_else(|| pane.project.clone()).or_else(|| tab.and_then(|t| tab_project(t, pane_of))).or_else(|| pane.cwd.clone())
}

pub fn tab_title<'a>(tab: &Tab, pane_of: &dyn Fn(&str) -> Option<&'a Pane>, title_of: &dyn Fn(&Pane) -> String) -> String {
    if let Some(name) = tab.name.as_deref().filter(|n| !n.is_empty()) {
        return name.to_string();
    }
    let groups = groups_of(&tab.root);
    if groups.len() > 1 {
        return groups
            .iter()
            .map(|g| g.meta.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| base_of(&g.project).to_string()))
            .collect::<Vec<_>>()
            .join(" + ");
    }
    pane_of(&primary_pane_key(&tab.root, pane_of)).map(title_of).unwrap_or_default()
}
