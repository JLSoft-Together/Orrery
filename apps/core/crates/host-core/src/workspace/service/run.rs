use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use serde_json::Value;

pub const LOG_CAP: usize = 5000;
pub const ERROR_CAP: usize = 500;
pub const ENDED_KEEP: usize = 20;
pub const LIVE_STATES: [&str; 8] = ["before-launch", "building", "installing", "launching", "starting", "running", "reloading", "stopping"];

pub fn is_live(state: &str) -> bool {
    LIVE_STATES.contains(&state)
}

pub fn dir_key(dir: &str) -> String {
    dir.trim_end_matches(['/', '\\']).replace('/', "\\").to_lowercase()
}

pub fn in_root(dir: &str, root: &str) -> bool {
    let (d, r) = (dir_key(dir), dir_key(root));
    d == r || d.starts_with(&format!("{r}\\"))
}

fn str_of<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn num_of(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

pub fn state_of(s: &Value) -> &str {
    str_of(s, "state")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogSeq {
    pub epoch: u64,
    pub total: u64,
}

#[derive(Default)]
pub struct RunCache {
    sessions: BTreeMap<String, Value>,
    restored: BTreeSet<String>,
    logs: HashMap<String, VecDeque<Value>>,
    seq: HashMap<String, LogSeq>,
    errors: HashMap<String, Vec<Value>>,
    devices: Option<Vec<Value>>,
    projects: HashMap<String, Value>,
}

impl RunCache {
    pub fn handle_event(&mut self, ev: &Value) {
        match str_of(ev, "type") {
            "session" => {
                if let Some(s) = ev.get("session").filter(|s| !str_of(s, "id").is_empty()) {
                    self.put_session(s.clone());
                }
            }
            "log" => {
                let id = str_of(ev, "sessionId");
                if self.sessions.contains_key(id) {
                    let lines = ev.get("lines").and_then(Value::as_array).cloned().unwrap_or_default();
                    self.append_lines(id, lines);
                }
            }
            "error" => {
                let id = str_of(ev, "sessionId").to_owned();
                if let (true, Some(e)) = (self.sessions.contains_key(&id), ev.get("error")) {
                    self.add_error(&id, e.clone());
                }
            }
            "devices" => self.devices = ev.get("devices").and_then(Value::as_array).cloned(),
            "projects" => {
                if let Some(r) = ev.get("result") {
                    self.projects.insert(dir_key(str_of(r, "root")), r.clone());
                }
            }
            _ => {}
        }
    }

    pub fn put_session(&mut self, s: Value) {
        self.sessions.insert(str_of(&s, "id").to_owned(), s);
        self.prune_ended();
    }

    pub fn adopt_listed(&mut self, list: &[Value]) {
        for s in list {
            let id = str_of(s, "id");
            if id.is_empty() {
                continue;
            }
            if !self.sessions.contains_key(id) {
                self.restored.insert(id.to_owned());
            }
            self.sessions.insert(id.to_owned(), s.clone());
        }
        self.prune_ended();
    }

    fn prune_ended(&mut self) {
        let mut ended: Vec<(String, f64)> = self
            .sessions
            .values()
            .filter(|s| !is_live(state_of(s)))
            .map(|s| (str_of(s, "id").to_owned(), s.get("endedAt").and_then(Value::as_f64).unwrap_or_else(|| num_of(s, "startedAt"))))
            .collect();
        ended.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (id, _) in ended.into_iter().skip(ENDED_KEEP) {
            self.sessions.remove(&id);
            self.restored.remove(&id);
            self.logs.remove(&id);
            self.errors.remove(&id);
            self.seq.remove(&id);
        }
    }

    pub fn append_lines(&mut self, id: &str, lines: Vec<Value>) {
        if lines.is_empty() {
            return;
        }
        let n = lines.len() as u64;
        let list = self.logs.entry(id.to_owned()).or_default();
        list.extend(lines);
        while list.len() > LOG_CAP {
            list.pop_front();
        }
        self.seq.entry(id.to_owned()).or_default().total += n;
    }

    pub fn add_error(&mut self, id: &str, e: Value) {
        let list = self.errors.entry(id.to_owned()).or_default();
        let same = |a: &Value| ["file", "line", "col", "message"].iter().all(|k| a.get(*k) == e.get(*k));
        if list.iter().any(same) {
            return;
        }
        list.push(e);
        if list.len() > ERROR_CAP {
            let extra = list.len() - ERROR_CAP;
            list.drain(..extra);
        }
    }

    pub fn session(&self, id: &str) -> Option<&Value> {
        self.sessions.get(id)
    }

    pub fn sessions_for(&self, root: &str) -> Vec<Value> {
        let mut out: Vec<Value> = self.sessions.values().filter(|s| in_root(str_of(s, "cwd"), root)).cloned().collect();
        out.sort_by(|a, b| num_of(b, "startedAt").total_cmp(&num_of(a, "startedAt")));
        out
    }

    pub fn live_for(&self, root: &str) -> Vec<Value> {
        self.sessions_for(root).into_iter().filter(|s| is_live(state_of(s))).collect()
    }

    pub fn session_of(&self, root: &str, config_id: &str, device_id: Option<&str>) -> Option<Value> {
        self.sessions_for(root).into_iter().find(|s| str_of(s, "configId") == config_id && s.get("deviceId").and_then(Value::as_str) == device_id)
    }

    pub fn focused(&self, root: &str) -> Option<Value> {
        let list = self.sessions_for(root);
        list.iter().find(|s| is_live(state_of(s))).or_else(|| list.first()).cloned()
    }

    pub fn lines(&self, id: &str) -> Vec<Value> {
        self.logs.get(id).map(|l| l.iter().cloned().collect()).unwrap_or_default()
    }

    pub fn seq(&self, id: &str) -> LogSeq {
        self.seq.get(id).copied().unwrap_or_default()
    }

    pub fn errors(&self, id: &str) -> &[Value] {
        self.errors.get(id).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn is_restored(&self, id: &str) -> bool {
        self.restored.contains(id)
    }

    pub fn devices(&self) -> Option<&[Value]> {
        self.devices.as_deref()
    }

    pub fn set_devices(&mut self, list: Vec<Value>) {
        self.devices = Some(list);
    }

    pub fn project(&self, root: &str) -> Option<&Value> {
        self.projects.get(&dir_key(root))
    }

    pub fn set_project(&mut self, root: &str, result: Value) {
        self.projects.insert(dir_key(root), result);
    }

    pub fn project_at(&self, dir: &str) -> Option<Value> {
        let key = dir_key(dir);
        self.projects.values().flat_map(|r| r.get("projects").and_then(Value::as_array).cloned().unwrap_or_default()).find(|p| dir_key(str_of(p, "dir")) == key)
    }
}
