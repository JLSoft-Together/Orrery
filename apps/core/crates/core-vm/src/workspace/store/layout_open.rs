use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::super::clean::{same_dir, same_project, within};
use super::super::closed::ViewFields;
use super::super::layout::{groups_of, leaves, map_leaves, remove_leaf, set_group_meta, strict, ungrouped, GroupMetaPatch, LayoutNode};
use super::super::model::{PaneKind, Tab};
use super::open::view;
use super::place::AgentOpen;
use super::WorkspaceModel;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutPane {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "super::super::num::write_opt_f64")]
    pub line: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutGroup {
    pub project: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "super::super::num::write_opt_f64")]
    pub tone: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folded: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutTab {
    pub root: LayoutNode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<LayoutGroup>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenLayout {
    pub project: Option<String>,
    pub panes: BTreeMap<String, LayoutPane>,
    pub tabs: Vec<LayoutTab>,
}

impl WorkspaceModel {
    pub fn open_layout(&mut self, layout: &OpenLayout) -> usize {
        let mut first: Option<String> = None;
        let mut reused: Option<String> = None;
        for tab in &layout.tabs {
            let mut keys: BTreeMap<String, String> = BTreeMap::new();
            let mut root = Some(tab.root.clone());
            for id in leaves(&tab.root) {
                let spec = layout.panes.get(&id);
                let same = spec.and_then(|s| match s.kind.as_deref() {
                    Some("browser") if s.url.as_deref().is_some_and(|u| !u.is_empty()) => self.panes.iter().find(|p| p.kind == Some(PaneKind::Browser) && p.url == s.url),
                    Some("file") => self.panes.iter().find(|p| p.kind == Some(PaneKind::File) && same_dir(p.path.as_deref(), s.path.as_deref())),
                    Some("run") => self.panes.iter().find(|p| p.kind == Some(PaneKind::Run) && same_dir(p.cwd.as_deref(), s.cwd.as_deref())),
                    _ => None,
                });
                let same = same.map(|p| p.key.clone());
                let Some(spec) = spec.filter(|_| same.is_none()) else {
                    if reused.is_none() {
                        reused = same;
                    }
                    root = root.and_then(|r| remove_leaf(&r, &id));
                    continue;
                };
                let key = match spec.kind.as_deref() {
                    Some("term") => self.add_pane(spec.preset.as_deref().unwrap_or("shell"), spec.cwd.clone(), spec.resume.as_deref(), AgentOpen::default()),
                    Some("browser") => self.add_view(ViewFields { url: Some(spec.url.clone().unwrap_or_default()), ..view(PaneKind::Browser) }, spec.cwd.clone()),
                    Some("file") => self.add_view(ViewFields { path: spec.path.clone(), line: spec.line, ..view(PaneKind::File) }, spec.cwd.clone()),
                    Some("log") => self.add_view(view(PaneKind::Log), spec.cwd.clone()),
                    Some("run") => self.add_view(view(PaneKind::Run), spec.cwd.clone()),
                    _ => self.add_view(view(PaneKind::Changes), spec.cwd.clone()),
                };
                keys.insert(id, key);
            }
            let Some(root) = root else { continue };
            let mapped = ungrouped(&map_leaves(&root, &|k| keys.get(k).cloned().unwrap_or_default()));
            let first_leaf = leaves(&mapped).first().cloned().unwrap_or_default();
            let focus = tab.focus.as_ref().filter(|f| !f.is_empty()).and_then(|f| keys.get(f)).filter(|k| !k.is_empty()).cloned().unwrap_or_else(|| first_leaf.clone());
            let project = layout.project.clone().or_else(|| self.pane(&first_leaf).and_then(|p| p.cwd.clone()));
            let made = Tab { key: self.new_key('t'), root: mapped, focus: focus.clone(), project, name: None, folded: None, zoom: None };
            for k in leaves(&made.root) {
                let Some(p) = self.pane(&k).filter(|p| p.project.as_deref().is_none_or(str::is_empty)) else { continue };
                let dir = if matches!(p.kind, Some(PaneKind::Changes | PaneKind::Log)) { p.root.clone().or_else(|| p.cwd.clone()) } else { p.cwd.clone() };
                let v = self.foreign_project(&made, dir.as_deref());
                if let Some(p) = self.pane_mut(&k) {
                    p.project = v;
                }
            }
            self.tabs.push(made);
            let at = self.tabs.len() - 1;
            self.settle(at);
            for meta in &tab.groups {
                let own = groups_of(&self.tabs[at].root).into_iter().find(|g| !g.project.is_empty() && (same_project(&g.project, &meta.project) || within(&g.project, &meta.project)));
                if let Some(own) = own {
                    let patch = GroupMetaPatch { name: Some(meta.name.clone()), tone: Some(meta.tone), folded: Some(meta.folded) };
                    self.tabs[at].root = set_group_meta(&self.tabs[at].root, &own.project, &patch, &strict);
                }
            }
            if first.is_none() {
                first = Some(focus);
            }
        }
        if let Some(t) = first.clone().or(reused) {
            self.activate(&t);
        }
        if first.is_some() {
            self.tabs.len()
        } else {
            0
        }
    }
}
