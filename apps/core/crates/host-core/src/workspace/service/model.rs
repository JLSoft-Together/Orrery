use core_vm::workspace::{Pane, WorkspaceModel, WsEnv, WsStorage};

use super::io::ServiceIo;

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
}

impl Default for ModelMirror {
    fn default() -> Self {
        ModelMirror { seen: None, model: WorkspaceModel::load(&WsStorage::default(), WsEnv::default()) }
    }
}

impl ModelMirror {
    pub fn model(&self) -> &WorkspaceModel {
        &self.model
    }

    pub fn load(&mut self, storage: &WsStorage, now: f64) {
        self.model = WorkspaceModel::load(storage, WsEnv { now, ..WsEnv::default() });
    }

    pub fn refresh(&mut self, io: &dyn ServiceIo) -> bool {
        let seen = Seen { session: io.pref(PANES_KEY), last: io.pref(LAST_KEY), recent: io.pref(RECENT_KEY), preset: io.pref(PRESET_KEY) };
        if self.seen.as_ref() == Some(&seen) {
            return false;
        }
        let storage = WsStorage { session: seen.session.clone(), last: seen.last.clone(), preset: seen.preset.clone(), recent: seen.recent.clone() };
        self.load(&storage, io.now_ms() as f64);
        self.seen = Some(seen);
        true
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
