use serde::{Deserialize, Serialize};

use super::super::clean::{dir_of_path, same_dir, within};
use super::super::closed::ViewFields;
use super::super::model::{Attention, Pane, PaneKind, PaneState};
use super::action::{AgentPick, ShownPane, WsOut};
use super::place::size_ok;
use super::{WorkspaceModel, AGENT_VIEWERS_MAX};

const HAND_BACK_TO: [&str; 2] = ["claude", "codex"];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowSpec {
    pub path: String,
    pub line: Option<f64>,
    pub diff: bool,
    pub root: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SessionTarget {
    pub project: String,
    pub nested: Vec<String>,
    pub terminal_id: Option<String>,
    pub session_id: Option<String>,
    pub pane: Option<String>,
}

fn filled(v: &Option<String>) -> Option<&str> {
    v.as_deref().filter(|s| !s.is_empty())
}

fn is_agent_pane(p: &Pane) -> bool {
    p.is_term() && p.preset_now() != "shell" && matches!(p.state, PaneState::Running | PaneState::Starting)
}

impl WorkspaceModel {
    fn caller_of(&self, from: &str) -> Option<&Pane> {
        (!from.is_empty()).then(|| self.panes.iter().find(|p| p.is_term() && p.session_id.as_deref() == Some(from))).flatten()
    }

    pub fn show_for_agent(&mut self, from: &str, spec: &ShowSpec) -> WsOut {
        let Some(caller) = self.caller_of(from).cloned() else { return WsOut::Text("caller".into()) };
        let inside = caller.cwd.as_deref().filter(|c| !c.is_empty()).is_some_and(|c| within(&spec.path, c) || spec.root.as_deref().is_some_and(|r| !r.is_empty() && within(&spec.path, r)));
        if !inside {
            return WsOut::Text("caller".into());
        }
        let caller_tab = self.tab_of(&caller.key);
        let project = self.pane_project_of(caller_tab.map(|i| &self.tabs[i]), &caller);
        let existing = if spec.diff {
            project.as_deref().filter(|p| !p.is_empty()).and_then(|pr| {
                self.panes.iter().find(|p| p.kind == Some(PaneKind::Changes) && (same_dir(p.root.as_deref(), Some(pr)) || same_dir(p.cwd.as_deref(), Some(pr))))
            })
        } else {
            self.panes.iter().find(|p| p.kind == Some(PaneKind::File) && same_dir(p.path.as_deref(), Some(&spec.path)))
        }
        .map(|p| p.key.clone());
        if let Some(k) = existing {
            if let Some(p) = self.pane_mut(&k) {
                if spec.diff {
                    p.select = Some(spec.path.clone());
                } else {
                    p.line = spec.line;
                }
            }
            return WsOut::Shown(ShownPane { pane_key: k, reused: true });
        }
        if !spec.diff {
            let mine: Vec<&Pane> = self.panes.iter().filter(|p| p.kind == Some(PaneKind::File) && p.opened_by.as_deref() == Some(&caller.key)).collect();
            let count = mine.len();
            if let Some(k) = mine.iter().find(|p| p.dirty != Some(true)).map(|p| p.key.clone()) {
                if let Some(p) = self.pane_mut(&k) {
                    p.path = Some(spec.path.clone());
                    p.line = spec.line;
                }
                return WsOut::Shown(ShownPane { pane_key: k, reused: true });
            }
            if count >= AGENT_VIEWERS_MAX {
                return WsOut::Text("limit".into());
            }
        }
        let key = if spec.diff {
            self.add_view(ViewFields { kind: Some(PaneKind::Changes), ..ViewFields::default() }, project.clone())
        } else {
            let dir = project.clone().unwrap_or_else(|| dir_of_path(&spec.path));
            self.add_view(ViewFields { kind: Some(PaneKind::File), path: Some(spec.path.clone()), line: spec.line, ..ViewFields::default() }, Some(dir))
        };
        if let Some(p) = self.pane_mut(&key) {
            if spec.diff {
                p.select = Some(spec.path.clone());
            } else {
                p.opened_by = Some(caller.key.clone());
            }
        }
        let docked = match caller_tab {
            Some(ti) if size_ok(self.env.canvas) && self.dock_near(ti, &key, Some(&caller.key), None) => {
                self.unzoom(ti);
                true
            }
            _ => false,
        };
        if !docked {
            self.push_tab(&key, project);
        }
        WsOut::Shown(ShownPane { pane_key: key, reused: false })
    }

    pub fn hand_back(&mut self, from: &str, prompt: &str) -> WsOut {
        let caller = self.caller_of(from).filter(|c| c.preset == "deepseek").and_then(|c| filled(&c.opened_by).map(str::to_string));
        let Some(origin_key) = caller else { return WsOut::Text("caller".into()) };
        let Some(origin) = self.pane(&origin_key) else { return WsOut::Text("caller".into()) };
        if !origin.is_term() || origin.state != PaneState::Running || !HAND_BACK_TO.contains(&origin.preset_now()) {
            return WsOut::Text("caller".into());
        }
        if filled(&origin.prefill).is_some() || origin.compact.as_ref().is_some_and(|c| !c.is_null()) {
            return WsOut::Text("limit".into());
        }
        self.wakes.push(origin_key.clone());
        if let Some(p) = self.pane_mut(&origin_key) {
            p.prefill = Some(prompt.to_string());
            p.prefill_submit = Some(true);
        }
        WsOut::Key(origin_key)
    }

    pub fn session_panes(&self, project: &str, nested: &[String]) -> Vec<String> {
        self.panes
            .iter()
            .filter(|p| {
                let dir = if p.is_term() { p.work_cwd().or(p.cwd.as_deref()) } else { None };
                dir.filter(|d| !d.is_empty()).is_some_and(|d| {
                    p.state == PaneState::Running && HAND_BACK_TO.contains(&p.preset_now()) && within(d, project) && !nested.iter().any(|n| within(n, project) && within(d, n))
                })
            })
            .map(|p| p.key.clone())
            .collect()
    }

    pub fn resolve_target(&self, t: &SessionTarget) -> Result<String, &'static str> {
        let candidates = self.session_panes(&t.project, &t.nested);
        let (term, sess, pane) = (filled(&t.terminal_id), filled(&t.session_id), filled(&t.pane));
        if term.is_some() || sess.is_some() || pane.is_some() {
            return candidates
                .into_iter()
                .find(|k| {
                    let p = self.pane(k);
                    match (term, sess) {
                        (Some(x), _) => p.and_then(|p| p.terminal_id.as_deref()) == Some(x),
                        (None, Some(x)) => p.and_then(|p| p.session_id.as_deref()) == Some(x),
                        _ => pane == Some(k.as_str()),
                    }
                })
                .ok_or("gone");
        }
        match candidates.len() {
            1 => Ok(candidates[0].clone()),
            0 => Err("none"),
            _ => Err("many"),
        }
    }

    pub fn send_prompt(&mut self, t: &SessionTarget, prompt: &str) -> WsOut {
        let key = match self.resolve_target(t) {
            Ok(k) => k,
            Err(e) => return WsOut::Text(e.into()),
        };
        let busy = self.pane(&key).is_some_and(|p| filled(&p.prefill).is_some() || p.compact.as_ref().is_some_and(|c| !c.is_null()));
        if busy {
            return WsOut::Busy { busy: key };
        }
        self.wakes.push(key.clone());
        if let Some(p) = self.pane_mut(&key) {
            p.prefill = Some(prompt.to_string());
            p.prefill_submit = Some(true);
            p.prefill_now = Some(true);
        }
        WsOut::Key(key)
    }

    pub fn type_keys(&mut self, t: &SessionTarget, keys: &str) -> WsOut {
        let key = match self.resolve_target(t) {
            Ok(k) => k,
            Err(e) => return WsOut::Text(e.into()),
        };
        if self.pane(&key).is_some_and(|p| filled(&p.type_keys).is_some()) {
            return WsOut::Text("busy".into());
        }
        self.wakes.push(key.clone());
        if let Some(p) = self.pane_mut(&key) {
            p.type_keys = Some(keys.to_string());
        }
        WsOut::Key(key)
    }

    pub fn resolve_agent_pane(&self, browser: &str) -> AgentPick {
        let focus = |p: &Pane| p.focused_at.unwrap_or(0.0);
        let linked = |p: &Pane| if p.terminal_id.as_deref().is_some_and(|t| !t.is_empty()) { 1.0 } else { 0.0 };
        let local: Vec<&Pane> = match self.tab_of(browser) {
            Some(ti) => super::super::layout::leaves(&self.tabs[ti].root).iter().filter_map(|k| self.pane(k)).filter(|p| is_agent_pane(p)).collect(),
            None => Vec::new(),
        };
        if !local.is_empty() {
            let mut list = local;
            list.sort_by(|a, b| {
                let d = linked(b) - linked(a);
                let d = if d != 0.0 { d } else { focus(b) - focus(a) };
                d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
            });
            return AgentPick::Pane { pane: list[0].key.clone() };
        }
        let mut all: Vec<&Pane> = self.panes.iter().filter(|p| is_agent_pane(p)).collect();
        all.sort_by(|a, b| (focus(b) - focus(a)).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
        match all.iter().find(|p| focus(p) != 0.0) {
            Some(p) => AgentPick::Pane { pane: p.key.clone() },
            None => AgentPick::Choices { choices: all.iter().map(|p| p.key.clone()).collect() },
        }
    }

    pub fn next_attention(&mut self) -> Option<String> {
        let order: Vec<String> = self.tabs.iter().flat_map(|t| super::super::layout::leaves(&t.root)).collect();
        let pick = |kind: Attention| order.iter().filter_map(|k| self.pane(k)).find(|p| p.attention == Some(kind) && self.active_key.as_deref() != Some(&p.key)).map(|p| p.key.clone());
        let next = pick(Attention::Waiting).or_else(|| pick(Attention::Done))?;
        self.activate(&next);
        Some(next)
    }
}
