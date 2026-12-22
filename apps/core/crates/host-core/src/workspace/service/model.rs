use core_vm::workspace::store::WsTerminal;
use core_vm::workspace::{Pane, PaneState, WorkspaceModel, WsAction, WsChanges, WsEnv, WsStorage};

use super::io::ServiceIo;
use super::mirror_carry::Tracked;
use super::requests::PaneRequest;

pub const PANES_KEY: &str = "ccm.workspace.panes";
pub const LAST_KEY: &str = "ccm.workspace.last";
pub const RECENT_KEY: &str = "ccm.workspace.recent";
pub const PRESET_KEY: &str = "ccm.workspace.preset";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Seen {
    session: Option<String>,
    last: Option<String>,
    recent: Option<String>,
    preset: Option<String>,
}

pub struct ModelMirror {
    seen: Option<Seen>,
    model: WorkspaceModel,
    rev: u64,
    tracked: Tracked,
}

impl Default for ModelMirror {
    fn default() -> Self {
        ModelMirror { seen: None, model: WorkspaceModel::load(&WsStorage::default(), WsEnv::default()), rev: 0, tracked: Tracked::default() }
    }
}

impl ModelMirror {
    pub fn model(&self) -> &WorkspaceModel {
        &self.model
    }

    pub fn load(&mut self, storage: &WsStorage, now: f64) {
        let env = WsEnv { now, ..std::mem::take(&mut self.model.env) };
        let old = std::mem::replace(&mut self.model, WorkspaceModel::load(storage, env));
        self.tracked.carry(&old, &mut self.model, storage.session.as_deref());
    }

    pub fn adopt(&mut self, doc: &serde_json::Value) {
        self.tracked.adopt(&mut self.model, doc);
        self.seen = None;
    }

    pub fn requested(&mut self, r: &PaneRequest, seq: u64) {
        self.tracked.requested(r, seq);
    }

    pub fn actual<'k>(&'k self, key: &'k str) -> &'k str {
        self.tracked.actual(key)
    }

    pub fn model_mut(&mut self) -> &mut WorkspaceModel {
        &mut self.model
    }

    pub fn rev(&self) -> u64 {
        self.rev
    }

    fn read_seen(io: &dyn ServiceIo) -> Seen {
        Seen { session: io.pref(PANES_KEY), last: io.pref(LAST_KEY), recent: io.pref(RECENT_KEY), preset: io.pref(PRESET_KEY) }
    }

    pub fn refresh(&mut self, io: &dyn ServiceIo) -> bool {
        let seen = Self::read_seen(io);
        let changed = self.seen.as_ref() != Some(&seen);
        if changed {
            if self.seen.as_ref().is_some_and(|s| s.session != seen.session) {
                self.tracked = Tracked::default();
            }
            let storage = WsStorage { session: seen.session.clone(), last: seen.last.clone(), preset: seen.preset.clone(), recent: seen.recent.clone() };
            self.load(&storage, io.now_ms() as f64);
            self.seen = Some(seen);
            self.rev += 1;
        }
        self.link(io);
        changed
    }

    fn link(&mut self, io: &dyn ServiceIo) {
        let terms: Vec<WsTerminal> = io.terminals().into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect();
        if !terms.is_empty() || !self.model.terminals.is_empty() {
            self.model.terminals = terms;
        }
        let keys: Vec<String> = self.model.panes.iter().filter(|p| p.is_term()).map(|p| p.key.clone()).collect();
        for key in keys {
            let Some(link) = io.pane_link(&key) else { continue };
            if let Some(p) = self.model.pane_mut(&key) {
                if p.session_id.as_deref() != Some(link.session_id.as_str()) {
                    p.session_id = Some(link.session_id.clone());
                }
                if link.terminal_id.is_some() && p.terminal_id != link.terminal_id {
                    p.terminal_id = link.terminal_id.clone();
                }
                if link.running && matches!(p.state, PaneState::Starting | PaneState::Parked) {
                    p.state = PaneState::Running;
                }
                if !link.running && p.state == PaneState::Running {
                    p.state = PaneState::Exited;
                }
            }
        }
    }

    pub fn dispatch(&mut self, io: &dyn ServiceIo, action: WsAction) -> WsChanges {
        let mut out = self.model.dispatch(action);
        self.settle(io, &mut out);
        out
    }

    pub fn mutate<T>(&mut self, io: &dyn ServiceIo, f: impl FnOnce(&mut WorkspaceModel) -> T) -> T {
        let out = f(&mut self.model);
        let mut changes = WsChanges::default();
        self.settle(io, &mut changes);
        out
    }

    fn settle(&mut self, io: &dyn ServiceIo, out: &mut WsChanges) {
        let at = core_prefs::iso(io.now_ms());
        self.model.persist(&at);
        let mut writes = std::mem::take(&mut out.writes);
        writes.extend(self.model.take_writes());
        for (k, v) in &writes {
            io.set_pref(k, v);
        }
        if !writes.is_empty() {
            self.seen = Some(Self::read_seen(io));
            self.rev += 1;
            io.changed(self.rev);
        }
    }

    pub fn term_of_session(&self, from: &str) -> Option<&Pane> {
        if from.is_empty() {
            return None;
        }
        self.model.panes.iter().find(|p| p.is_term() && p.session_id.as_deref() == Some(from))
    }

    pub fn tab_name(&self, pane_key: &str) -> Option<&str> {
        let ti = self.model.tab_of(pane_key)?;
        self.model.tabs.get(ti)?.name.as_deref().filter(|n| !n.is_empty())
    }
}
