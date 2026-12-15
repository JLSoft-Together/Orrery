use std::collections::BTreeSet;

use super::closed::{closed_panes, is_term_kind, ClosedEntry};
use super::model::{Pane, PaneState};
use super::store::WorkspaceModel;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloseStep {
    Nothing,
    SaveThenClose(Vec<String>),
    Ask(Vec<String>),
    Remove(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFailure {
    pub key: String,
    pub error: String,
}

pub trait FileSaver {
    fn save(&mut self, key: &str) -> Option<Result<(), String>>;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloseSheet {
    pub panes: Vec<String>,
    pub busy: Vec<String>,
    pub dirty: Vec<String>,
}

pub type RunHook<'a> = Option<&'a dyn Fn(&Pane) -> bool>;

pub fn asks_for(pane: &Pane, busy: &dyn Fn(&Pane) -> bool, hook: RunHook) -> bool {
    busy(pane) || pane.dirty == Some(true) || hook.is_some_and(|h| h(pane))
}

pub fn plan_close(keys: &[String], panes: &[Pane], busy: &dyn Fn(&Pane) -> bool, hook: RunHook, auto_save: bool, dusting: &BTreeSet<String>) -> CloseStep {
    let pane_of = |k: &str| panes.iter().find(|p| p.key == k);
    if auto_save && keys.iter().any(|k| pane_of(k).is_some_and(|p| p.dirty == Some(true))) {
        return CloseStep::SaveThenClose(keys.to_vec());
    }
    plan_close_now(keys, panes, busy, hook, dusting)
}

pub fn plan_close_now(keys: &[String], panes: &[Pane], busy: &dyn Fn(&Pane) -> bool, hook: RunHook, dusting: &BTreeSet<String>) -> CloseStep {
    let open: Vec<String> = keys.iter().filter(|k| !dusting.contains(*k)).cloned().collect();
    if open.is_empty() {
        return CloseStep::Nothing;
    }
    let asks = open.iter().any(|k| panes.iter().find(|p| &p.key == k).is_some_and(|p| asks_for(p, busy, hook)));
    if asks {
        CloseStep::Ask(open)
    } else {
        CloseStep::Remove(open)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UndoInfo {
    pub names: Vec<String>,
    pub shells: usize,
}

impl UndoInfo {
    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn shell_note(&self) -> bool {
        self.shells > 0
    }
}

pub fn undo_info(entry: &ClosedEntry) -> UndoInfo {
    let list = closed_panes(entry);
    UndoInfo { names: list.iter().map(|p| p.name.clone()).collect(), shells: list.iter().filter(|p| is_term_kind(p.view.kind) && p.preset == "shell").count() }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UndoFlow {
    shown: Option<u64>,
    seen: u64,
}

impl UndoFlow {
    pub fn shown(&self) -> Option<u64> {
        self.shown
    }

    pub fn on_stack(&mut self, ids: &[u64]) {
        let top = ids.last().copied().unwrap_or(0);
        if top > self.seen {
            self.seen = top;
            self.shown = Some(top);
        } else if self.shown.is_some_and(|s| !ids.contains(&s)) {
            self.shown = None;
        }
    }

    pub fn on_visible(&mut self, visible: bool) {
        if !visible {
            self.shown = None;
        }
    }

    pub fn dismiss(&mut self) {
        self.shown = None;
    }
}

impl WorkspaceModel {
    pub fn close_sheet(&self, busy: &dyn Fn(&Pane) -> bool) -> Option<CloseSheet> {
        let keys = self.pending_close.as_ref()?;
        let panes: Vec<&Pane> = keys.iter().filter_map(|k| self.pane(k)).collect();
        Some(CloseSheet {
            panes: panes.iter().map(|p| p.key.clone()).collect(),
            busy: panes.iter().filter(|p| busy(p)).map(|p| p.key.clone()).collect(),
            dirty: panes.iter().filter(|p| p.dirty == Some(true)).map(|p| p.key.clone()).collect(),
        })
    }

    pub fn save_files(&self, keys: &[String], saver: &mut dyn FileSaver) -> Vec<SaveFailure> {
        let mut failed = Vec::new();
        for key in keys {
            if !self.pane(key).is_some_and(|p| p.dirty == Some(true)) {
                continue;
            }
            match saver.save(key) {
                Some(Ok(())) => {}
                Some(Err(error)) => failed.push(SaveFailure { key: key.clone(), error }),
                None => failed.push(SaveFailure { key: key.clone(), error: "unavailable".into() }),
            }
        }
        failed
    }

    pub fn save_and_close(&mut self, saver: &mut dyn FileSaver) -> Vec<SaveFailure> {
        let Some(keys) = self.pending_close.clone() else { return Vec::new() };
        let failed = self.save_files(&keys, saver);
        if failed.is_empty() {
            self.confirm_close();
        }
        failed
    }

    pub fn save_all_dirty(&self, saver: &mut dyn FileSaver) -> Vec<SaveFailure> {
        let keys = self.dirty_panes();
        self.save_files(&keys, saver)
    }

    pub fn kill_targets(&self, keys: &[String]) -> Vec<String> {
        keys.iter()
            .filter_map(|k| self.pane(k))
            .filter(|p| p.is_term() && matches!(p.state, PaneState::Running | PaneState::Starting | PaneState::Error))
            .filter_map(|p| p.session_id.clone().filter(|s| !s.is_empty()))
            .collect()
    }
}
