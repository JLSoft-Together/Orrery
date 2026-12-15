use serde_json::Map;

use super::super::closed::{pane_view, reopen_as};
use super::super::model::PaneState;
use super::super::persist::{LastPane, LastWorkspace, SavedPane, SavedWorkspace, LAST_KEY, STORAGE_KEY};
use super::WorkspaceModel;

impl WorkspaceModel {
    pub fn saved(&self) -> SavedWorkspace {
        let kept = self.panes.iter().filter(|p| !p.is_term() || p.state == PaneState::Parked || (p.session_id.as_deref().is_some_and(|s| !s.is_empty()) && p.state != PaneState::Gone));
        let panes = kept
            .map(|p| {
                let v = pane_view(p);
                SavedPane {
                    key: p.key.clone(),
                    preset: p.preset.clone(),
                    cwd: p.cwd.clone(),
                    project: p.project.clone(),
                    session_id: p.session_id.clone(),
                    resume: p.resume.clone(),
                    agent_session_id: p.agent_session_id.clone(),
                    minted_session: p.minted_session.clone(),
                    untouched_session: p.untouched_session.clone(),
                    ran_command: p.ran_command,
                    command: p.command.clone(),
                    opened_by: p.opened_by.clone(),
                    account: p.account.clone(),
                    job: p.job.clone(),
                    parked: (p.state == PaneState::Parked).then_some(true),
                    kind: v.kind,
                    url: v.url,
                    path: v.path,
                    line: v.line,
                    extra: Map::new(),
                }
            })
            .collect();
        SavedWorkspace { panes, tabs: self.tabs.clone(), active: self.active_key.clone() }
    }

    pub fn last_snapshot(&self, at: &str) -> Option<LastWorkspace> {
        if self.panes.is_empty() {
            return None;
        }
        let panes = self
            .panes
            .iter()
            .map(|p| {
                let r = reopen_as(p);
                let v = pane_view(p);
                LastPane {
                    key: p.key.clone(),
                    preset: r.preset,
                    home: if r.cwd != p.cwd { p.cwd.clone() } else { None },
                    cwd: r.cwd,
                    project: p.project.clone(),
                    resume: r.resume,
                    account: p.account.clone(),
                    job: p.job.clone(),
                    kind: v.kind,
                    url: v.url,
                    path: v.path,
                    line: v.line,
                    extra: Map::new(),
                }
            })
            .collect();
        Some(LastWorkspace { at: at.to_string(), panes, tabs: self.tabs.clone() })
    }

    pub fn persist(&mut self, at: &str) -> bool {
        if !self.changed() {
            return false;
        }
        self.mark_clean();
        let saved = serde_json::to_string(&self.saved()).unwrap_or_default();
        self.write(STORAGE_KEY, saved);
        if let Some(last) = self.last_snapshot(at) {
            let text = serde_json::to_string(&last).unwrap_or_default();
            self.write(LAST_KEY, text);
        }
        true
    }
}
