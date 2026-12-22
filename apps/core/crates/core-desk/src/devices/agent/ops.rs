use super::input::{Code, Input};
use super::parse::{action, actions, text_of, Action, CLIP_MAX};
use super::selector::Miss;
use super::tree::view;
use crate::devices::ipc::{is_id, invalid};
use crate::devices::manager::DeviceManager;
use crate::devices::parse::{err, is_ok};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

pub const CHANNEL: &str = "desk:dev-agent";
const VIEW_NODES: usize = 200;
const VIEW_NODES_MAX: u64 = 500;
const VIEW_BYTES: usize = 40_000;
const BATCH_BUDGET: Duration = Duration::from_secs(20);

#[derive(Clone, Copy)]
pub enum Origin<'a> {
    Owner,
    Pane(&'a str),
}

impl Origin<'_> {
    fn label(&self) -> String {
        match self {
            Origin::Owner => "owner".into(),
            Origin::Pane(p) => p.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.')).take(80).collect(),
        }
    }
}

struct Done {
    via: &'static str,
    at: Option<(i32, i32)>,
}

impl DeviceManager {
    fn allowed(&self, by: Origin) -> bool {
        matches!(by, Origin::Owner) || self.agent_input()
    }

    fn write<T>(&self, by: Origin, id: &str, kind: &str, f: impl FnOnce() -> Result<(T, &'static str), Code>) -> Result<(T, &'static str), Code> {
        self.gated(by, id, kind, self.allowed(by), f)
    }

    fn gated<T>(&self, by: Origin, id: &str, kind: &str, open: bool, f: impl FnOnce() -> Result<(T, &'static str), Code>) -> Result<(T, &'static str), Code> {
        let r = if open { f() } else { Err("input-off") };
        let end = match &r {
            Ok((_, via)) => format!("via={via}"),
            Err(code) => format!("error={code}"),
        };
        self.agent.log(&format!("device input pane={} serial={id} kind={kind} {end}", by.label()));
        r
    }

    fn perform(&self, by: Origin, id: &str, a: &Action) -> Result<Done, Code> {
        let (at, via) = match a {
            Action::Wait(ms) => {
                std::thread::sleep(Duration::from_millis(*ms));
                (None, "none")
            }
            Action::Do(i) => self.write(by, id, a.kind(), || self.send_input(id, i).map(|via| (None, via)))?,
            Action::Node { to, long } => self.write(by, id, a.kind(), || {
                let (nodes, _) = self.nodes(id).map_err(|e| dump_code(&e))?;
                let (x, y) = to.point(&nodes).map_err(|m| match m {
                    Miss::NotFound => "node-missing",
                    Miss::OffScreen => "node-hidden",
                })?;
                let input = long.map_or(Input::Tap { x, y }, |ms| Input::LongPress { x, y, ms });
                self.send_input(id, &input).map(|via| (Some((x, y)), via))
            })?,
        };
        Ok(Done { via, at })
    }

    pub fn act(&self, by: Origin, id: &str, v: &Value) -> Value {
        let Some(a) = action(v).filter(Action::writes) else { return invalid() };
        let ready = self.ready_check(id);
        if !is_ok(&ready) {
            return ready;
        }
        match self.perform(by, id, &a) {
            Ok(d) => {
                let mut out = json!({"ok": true, "via": d.via});
                if let Some((x, y)) = d.at {
                    out["x"] = json!(x);
                    out["y"] = json!(y);
                }
                out
            }
            Err(code) => err(code),
        }
    }

    pub fn screen(&self, by: Origin, id: &str, on: bool) -> Value {
        let ready = self.ready_check(id);
        if !is_ok(&ready) {
            return ready;
        }
        let was = self.agent.panel_is_off(id);
        let r = self.gated(by, id, if on { "screen_on" } else { "screen_off" }, on || self.allowed(by), || self.screen_power(id, on).map(|via| ((), via)));
        if was != self.agent.panel_is_off(id) {
            self.emit();
        }
        match r {
            Ok((_, via)) => json!({"ok": true, "via": via}),
            Err(code) => err(code),
        }
    }

    pub fn clip_read(&self, by: Origin, id: &str) -> Value {
        let ready = self.ready_check(id);
        if !is_ok(&ready) {
            return ready;
        }
        match self.write(by, id, "clipboard_get", || self.clipboard_get(id).map(|text| (text, "agent"))) {
            Ok((text, _)) => {
                let full = text.as_deref().map_or(0, |t| t.chars().count());
                json!({"ok": true, "text": text.map(|t| t.chars().take(CLIP_MAX).collect::<String>()), "truncated": full > CLIP_MAX})
            }
            Err(code) => err(code),
        }
    }

    pub fn clip_write(&self, by: Origin, id: &str, text: &Value, paste: bool) -> Value {
        let Some(text) = text_of(text, CLIP_MAX) else { return invalid() };
        let ready = self.ready_check(id);
        if !is_ok(&ready) {
            return ready;
        }
        match self.write(by, id, if paste { "clipboard_paste" } else { "clipboard_set" }, || self.clipboard_set(id, &text, paste).map(|via| ((), via))) {
            Ok((_, via)) => json!({"ok": true, "via": via}),
            Err(code) => err(code),
        }
    }

    fn tree(&self, id: &str, v: &Value) -> Value {
        let max = match &v["maxNodes"] {
            Value::Null => VIEW_NODES,
            n => match n.as_u64().filter(|n| (1..=VIEW_NODES_MAX).contains(n)) {
                Some(n) => n as usize,
                None => return invalid(),
            },
        };
        let (nodes, via) = match self.nodes(id) {
            Ok(n) => n,
            Err(e) => return err(dump_code(&e)),
        };
        let seen = view(&nodes, v["interactive"] == json!(true), max, VIEW_BYTES);
        let package = nodes.first().map(|n| n.package.clone()).unwrap_or_default();
        json!({"ok": true, "via": via, "package": package, "nodes": seen.nodes, "total": seen.total, "truncated": seen.truncated})
    }

    fn batch(&self, by: Origin, id: &str, v: &Value) -> Value {
        let Some(list) = actions(&v["steps"]) else { return invalid() };
        if !self.allowed(by) && list.iter().any(Action::writes) {
            return err("input-off");
        }
        let started = Instant::now();
        let mut vias: Vec<&str> = Vec::new();
        for (i, a) in list.iter().enumerate() {
            let r = if started.elapsed() >= BATCH_BUDGET {
                Err("timeout")
            } else {
                if i > 0 && matches!(a, Action::Node { .. }) {
                    self.settle(id);
                }
                self.perform(by, id, a)
            };
            match r {
                Ok(d) => vias.push(d.via),
                Err(code) => return json!({"ok": false, "error": code, "done": i, "steps": list.len(), "failed": a.kind()}),
            }
        }
        let mut out = json!({"ok": true, "done": list.len(), "steps": list.len(), "vias": vias});
        if v["tree"] == json!(true) {
            self.settle(id);
            out["tree"] = self.tree(id, v);
        }
        out
    }

    pub fn agent_op(&self, call: &Value) -> Value {
        let Some(id) = call["serial"].as_str().filter(|_| is_id(&call["serial"])) else { return invalid() };
        let by = Origin::Pane(call["from"].as_str().unwrap_or("unknown"));
        match call["op"].as_str() {
            Some("act") => self.act(by, id, &call["action"]),
            Some("clipboard_get") => self.clip_read(by, id),
            Some("clipboard_set") => self.clip_write(by, id, &call["text"], call["paste"] == json!(true)),
            Some("screen") => match call["on"].as_bool() {
                Some(on) => self.screen(by, id, on),
                None => invalid(),
            },
            Some(op @ ("tree" | "batch")) => {
                let ready = self.ready_check(id);
                match (is_ok(&ready), op) {
                    (false, _) => ready,
                    (true, "tree") => self.tree(id, call),
                    _ => self.batch(by, id, call),
                }
            }
            _ => invalid(),
        }
    }
}

fn dump_code(v: &Value) -> Code {
    match v["error"].as_str() {
        Some("adb-missing") => "adb-missing",
        Some("timeout") => "timeout",
        Some("secure") => "secure",
        _ => "tree-failed",
    }
}
