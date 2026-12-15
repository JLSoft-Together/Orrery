#![allow(dead_code)]

use core_store::{MonitorEvent, ServerMessage};
use core_vm::client::{Client, Received};
use core_vm::entities::parse_ms;
use core_vm::state::MonitorState;
use serde_json::{json, Value};

pub fn terminal(id: &str, over: Value) -> Value {
    let mut t = json!({ "id": id, "title": id, "status": "working", "startedAt": "2026-10-07T10:00:00.000Z" });
    merge(&mut t, over);
    t
}

pub fn agent(id: &str, terminal_id: &str, over: Value) -> Value {
    let mut a = json!({ "id": id, "terminalId": terminal_id, "role": "subagent", "status": "working", "parentId": format!("{terminal_id}:main") });
    merge(&mut a, over);
    a
}

pub fn merge(target: &mut Value, over: Value) {
    if let (Some(t), Value::Object(o)) = (target.as_object_mut(), over) {
        for (k, v) in o {
            if v.is_null() {
                t.remove(&k);
            } else {
                t.insert(k, v);
            }
        }
    }
}

pub fn snapshot(over: Value) -> Value {
    let mut s = json!({
        "protocolVersion": 1,
        "collectorStartedAt": "2026-10-07T10:00:00.000Z",
        "supportedClaudeVersion": "2.1.289",
        "terminals": [terminal("t1", json!({}))],
        "agents": [],
        "activity": []
    });
    merge(&mut s, over);
    json!({ "type": "snapshot", "payload": s })
}

pub fn snap_with(terminals: Vec<Value>, agents: Vec<Value>) -> Value {
    snapshot(json!({ "terminals": terminals, "agents": agents }))
}

pub fn msg(seq: i64, events: Value) -> ServerMessage {
    serde_json::from_value(json!({ "seq": seq, "events": events })).unwrap_or_else(|e| panic!("bad message {events}: {e}"))
}

pub fn direct(events: Value) -> ServerMessage {
    serde_json::from_value(json!({ "seq": -1, "direct": true, "events": events })).unwrap()
}

pub fn event(v: Value) -> MonitorEvent {
    serde_json::from_value(v).unwrap()
}

pub struct Sim {
    pub client: Client,
    pub now: f64,
    pub wall0: i64,
}

impl Default for Sim {
    fn default() -> Self {
        Sim::at("2026-10-07T10:00:00.000Z")
    }
}

impl Sim {
    pub fn at(iso: &str) -> Sim {
        Sim { client: Client::default(), now: 0.0, wall0: parse_ms(iso) as i64 }
    }

    pub fn wall(&self) -> i64 {
        self.wall0 + self.now as i64
    }

    pub fn receive(&mut self, m: ServerMessage) -> Received {
        let (now, wall) = (self.now as u64, self.wall());
        self.client.receive(&m, now, wall)
    }

    pub fn on_message(&mut self, m: ServerMessage) -> Received {
        let wall = self.wall();
        self.client.on_message(&m, wall)
    }

    pub fn flush(&mut self) {
        let wall = self.wall();
        self.client.flush(wall);
    }

    pub fn advance(&mut self, ms: f64) {
        let target = self.now + ms;
        while let Some(due) = self.client.due() {
            if due as f64 > target {
                break;
            }
            self.now = self.now.max(due as f64);
            self.flush();
        }
        self.now = target;
    }

    pub fn state(&self) -> &MonitorState {
        self.client.state()
    }

    pub fn title(&self, id: &str) -> Option<String> {
        self.state().terminals.get(id).map(|t| t.title.clone())
    }

    pub fn terminal_ids(&self) -> Vec<String> {
        self.state().terminals.keys().map(|k| k.to_string()).collect()
    }

    pub fn applies(&self) -> u64 {
        self.client.applies()
    }
}
