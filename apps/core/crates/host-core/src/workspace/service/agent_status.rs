use std::collections::HashMap;

use core_vm::derive::status::{parse_status_event, WorkflowStatus};
use core_vm::workspace::PaneState;
use serde_json::Value;

use super::io::ServiceIo;
use super::model::ModelMirror;

#[derive(Default)]
pub struct AgentStatuses {
    asked: HashMap<String, String>,
    by_key: HashMap<String, WorkflowStatus>,
}

impl AgentStatuses {
    pub fn wanted(m: &ModelMirror) -> HashMap<String, String> {
        m.model()
            .panes
            .iter()
            .filter(|p| p.is_term() && p.preset_now() != "shell" && p.state == PaneState::Running)
            .filter_map(|p| Some((p.key.clone(), p.work_cwd().filter(|d| !d.is_empty())?.to_owned())))
            .collect()
    }

    pub fn sync(&mut self, io: &dyn ServiceIo, m: &ModelMirror) {
        let now = Self::wanted(m);
        let gone: Vec<String> = self.asked.keys().filter(|k| !now.contains_key(*k)).cloned().collect();
        for k in gone {
            self.asked.remove(&k);
            self.by_key.remove(&k);
            io.watch_status(&k, None);
        }
        for (k, dir) in now {
            if self.asked.get(&k) == Some(&dir) {
                continue;
            }
            io.watch_status(&k, Some(&dir));
            self.asked.insert(k, dir);
        }
    }

    pub fn on_event(&mut self, payload: &Value) -> bool {
        let Some(e) = parse_status_event(payload) else { return false };
        if !self.asked.contains_key(&e.key) {
            return false;
        }
        match e.status {
            Some(s) => {
                let same = self.by_key.get(&e.key) == Some(&s);
                self.by_key.insert(e.key, s);
                !same
            }
            None => self.by_key.remove(&e.key).is_some(),
        }
    }

    pub fn status_of(&self, key: &str) -> Option<&WorkflowStatus> {
        self.by_key.get(key)
    }

    pub fn watching(&self) -> usize {
        self.asked.len()
    }
}
