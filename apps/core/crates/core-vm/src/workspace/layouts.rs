use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::closed::reopen_as;
use super::layout::{groups_of, leaves, ungrouped, LayoutNode};
use super::model::{primary_pane_key, tab_project, Pane, PaneKind, Tab};
use super::store::{LayoutGroup, LayoutPane, LayoutTab, OpenLayout};
use crate::js::js_trim;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LayoutDraft {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub project: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_on_start: Option<bool>,
    pub panes: BTreeMap<String, LayoutPane>,
    pub tabs: Vec<DraftTab>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DraftTab {
    pub root: LayoutNode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<LayoutGroup>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SavedLayout {
    pub id: String,
    pub project: String,
    pub name: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_on_start: Option<bool>,
    pub panes: BTreeMap<String, LayoutPane>,
    pub tabs: Vec<DraftTab>,
}

#[derive(Clone, Debug, Default)]
pub struct CaptureOptions {
    pub project: String,
    pub name: String,
    pub resume: bool,
    pub id: Option<String>,
    pub open_on_start: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LayoutCounts {
    pub tabs: usize,
    pub agents: usize,
}

fn spec_of(pane: &Pane, resume: bool) -> LayoutPane {
    let some = |v: &Option<String>| v.clone();
    match pane.kind {
        None | Some(PaneKind::Term) => {
            let again = reopen_as(pane);
            let typed = pane.preset == "shell" && again.preset != "shell";
            let keeps = resume && again.preset != "shell";
            LayoutPane {
                kind: Some("term".into()),
                cwd: if typed { again.cwd.clone() } else { some(&pane.cwd) },
                resume: if keeps { again.resume.clone() } else { None },
                preset: Some(again.preset),
                ..LayoutPane::default()
            }
        }
        Some(PaneKind::Browser) => LayoutPane { kind: Some("browser".into()), url: Some(pane.url.clone().unwrap_or_default()), cwd: some(&pane.cwd), ..LayoutPane::default() },
        Some(PaneKind::File) => LayoutPane { kind: Some("file".into()), path: some(&pane.path), line: pane.line, cwd: some(&pane.cwd), ..LayoutPane::default() },
        Some(PaneKind::Run) => LayoutPane { kind: Some("run".into()), cwd: some(&pane.cwd), ..LayoutPane::default() },
        Some(k) => LayoutPane { kind: Some(if k == PaneKind::Log { "log" } else { "changes" }.into()), cwd: pane.root.clone().or_else(|| pane.cwd.clone()), ..LayoutPane::default() },
    }
}

pub fn capture_layout(tabs: &[Tab], panes: &[Pane], in_project: &dyn Fn(&Pane) -> bool, opts: &CaptureOptions) -> Option<LayoutDraft> {
    let pane_of = |k: &str| panes.iter().find(|p| p.key == k);
    let picked: Vec<&Tab> = tabs
        .iter()
        .filter(|t| {
            let Some(primary) = pane_of(&primary_pane_key(&t.root, &pane_of)) else { return false };
            let mut dirs: Vec<String> = tab_project(t, &pane_of).into_iter().collect();
            dirs.extend(groups_of(&t.root).into_iter().map(|g| g.project));
            dirs.iter().filter(|d| !d.is_empty()).any(|cwd| in_project(&Pane { key: String::new(), cwd: Some(cwd.clone()), project: None, ..primary.clone() }))
        })
        .collect();
    let kept: Vec<DraftTab> = picked
        .iter()
        .map(|t| {
            let groups = groups_of(&t.root)
                .into_iter()
                .map(|g| LayoutGroup { project: g.project, name: g.meta.name, tone: g.meta.tone, folded: g.meta.folded })
                .collect();
            DraftTab { root: ungrouped(&t.root), focus: Some(t.focus.clone()), groups }
        })
        .collect();
    if kept.is_empty() {
        return None;
    }
    let mut specs = BTreeMap::new();
    for tab in &kept {
        for key in leaves(&tab.root) {
            if let Some(p) = pane_of(&key) {
                specs.insert(key, spec_of(p, opts.resume));
            }
        }
    }
    Some(LayoutDraft {
        id: opts.id.clone(),
        project: opts.project.clone(),
        name: js_trim(&opts.name).to_string(),
        open_on_start: opts.open_on_start.then_some(true),
        panes: specs,
        tabs: kept,
    })
}

pub fn layout_counts(panes: &BTreeMap<String, LayoutPane>, tabs: usize) -> LayoutCounts {
    let agents = panes.values().filter(|p| p.kind.as_deref() == Some("term") && p.preset.as_deref() != Some("shell")).count();
    LayoutCounts { tabs, agents }
}

impl SavedLayout {
    pub fn counts(&self) -> LayoutCounts {
        layout_counts(&self.panes, self.tabs.len())
    }

    pub fn to_open(&self) -> OpenLayout {
        OpenLayout {
            project: Some(self.project.clone()).filter(|p| !p.is_empty()),
            panes: self.panes.clone(),
            tabs: self.tabs.iter().map(|t| LayoutTab { root: t.root.clone(), focus: t.focus.clone(), groups: t.groups.clone() }).collect(),
        }
    }
}

pub fn clean_layout_name(text: &str) -> Option<String> {
    Some(js_trim(text).to_string()).filter(|n| !n.is_empty())
}

impl SavedLayout {
    pub fn keeps_resume(&self) -> bool {
        self.panes.values().any(|p| p.resume.as_deref().is_some_and(|r| !r.is_empty()))
    }

    pub fn overwrite_options(&self) -> CaptureOptions {
        CaptureOptions { project: self.project.clone(), name: self.name.clone(), resume: self.keeps_resume(), id: Some(self.id.clone()), open_on_start: self.open_on_start == Some(true) }
    }

    pub fn renamed(&self, text: &str) -> Option<LayoutDraft> {
        let name = clean_layout_name(text)?;
        Some(LayoutDraft {
            id: Some(self.id.clone()),
            project: self.project.clone(),
            name,
            open_on_start: self.open_on_start,
            panes: self.panes.clone(),
            tabs: self.tabs.clone(),
        })
    }

    pub fn start_toggle_target(&self) -> Option<String> {
        if self.open_on_start == Some(true) {
            None
        } else {
            Some(self.id.clone())
        }
    }
}
