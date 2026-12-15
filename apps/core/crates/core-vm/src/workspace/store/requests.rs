use serde::{Deserialize, Serialize};

use super::super::model::PaneState;
use super::WorkspaceModel;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsertRequest {
    pub id: u64,
    #[serde(rename = "paneKey")]
    pub pane_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub image: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestartRequest {
    pub id: u64,
    #[serde(rename = "paneKey")]
    pub pane_key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deferred {
    pub insert: Option<InsertRequest>,
    pub restart: Option<RestartRequest>,
}

#[derive(Debug, Default)]
pub(super) struct Requests {
    pub insert: Option<InsertRequest>,
    pub restart: Option<RestartRequest>,
    pub seq: u64,
    pub deferred: Vec<(String, Deferred)>,
    pub waking: Vec<String>,
}

impl Requests {
    fn defer(&mut self, key: &str, req: Deferred) {
        match self.deferred.iter_mut().find(|(k, _)| k == key) {
            Some((_, d)) => {
                if req.insert.is_some() {
                    d.insert = req.insert;
                }
                if req.restart.is_some() {
                    d.restart = req.restart;
                }
            }
            None => self.deferred.push((key.to_string(), req)),
        }
    }
}

impl WorkspaceModel {
    pub fn insert_request(&self) -> Option<&InsertRequest> {
        self.requests.insert.as_ref()
    }

    pub fn restart_request(&self) -> Option<&RestartRequest> {
        self.requests.restart.as_ref()
    }

    pub fn take_insert(&mut self) -> Option<InsertRequest> {
        self.requests.insert.take()
    }

    pub fn take_restart(&mut self) -> Option<RestartRequest> {
        self.requests.restart.take()
    }

    pub fn is_sleep_pending(&self, key: &str) -> bool {
        self.pane(key).is_some_and(|p| p.state == PaneState::Parked) || self.requests.waking.iter().any(|k| k == key)
    }

    fn next_request_id(&mut self) -> u64 {
        self.requests.seq += 1;
        self.requests.seq
    }

    fn wake_for_request(&mut self, key: &str) {
        if !self.requests.waking.iter().any(|k| k == key) {
            self.requests.waking.push(key.to_string());
        }
        self.wakes.push(key.to_string());
        self.wake(&[key.to_string()]);
    }

    fn send_insert(&mut self, req: InsertRequest) {
        let key = req.pane_key.clone();
        if self.is_sleep_pending(&key) {
            self.requests.defer(&key, Deferred { insert: Some(req), restart: None });
            self.wake_for_request(&key);
        } else {
            self.requests.insert = Some(req);
        }
        self.activate(&key);
    }

    pub fn insert_into(&mut self, pane_key: &str, text: &str) {
        let id = self.next_request_id();
        self.send_insert(InsertRequest { id, pane_key: pane_key.to_string(), text: Some(text.to_string()), image: false });
    }

    pub fn insert_image(&mut self, pane_key: &str) {
        let id = self.next_request_id();
        self.send_insert(InsertRequest { id, pane_key: pane_key.to_string(), text: None, image: true });
    }

    pub fn request_restart(&mut self, pane_key: &str) {
        let id = self.next_request_id();
        let req = RestartRequest { id, pane_key: pane_key.to_string() };
        if self.is_sleep_pending(pane_key) {
            self.requests.defer(pane_key, Deferred { insert: None, restart: Some(req) });
            self.wake_for_request(pane_key);
        } else {
            self.requests.restart = Some(req);
        }
    }

    pub fn deliver_deferred(&mut self, pane_key: &str) {
        let taken = self.requests.deferred.iter().position(|(k, _)| k == pane_key).map(|i| self.requests.deferred.remove(i).1);
        self.requests.waking.retain(|k| k != pane_key);
        let Some(d) = taken else { return };
        if d.insert.is_some() {
            self.requests.insert = d.insert;
        }
        if d.restart.is_some() {
            self.requests.restart = d.restart;
        }
    }

    pub fn drop_deferred(&mut self, pane_key: &str) {
        self.requests.deferred.retain(|(k, _)| k != pane_key);
        self.requests.waking.retain(|k| k != pane_key);
    }

    pub fn launch_shell_with(&mut self, cwd: &str, keys: &str) -> Option<String> {
        let key = self.launch("shell", Some(cwd), None, false)?;
        let mut patch = serde_json::Map::new();
        patch.insert("typeKeys".into(), serde_json::Value::String(keys.to_string()));
        self.update(&key, &patch);
        Some(key)
    }
}
