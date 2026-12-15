use std::collections::HashMap;
use std::sync::Arc;

use core_vm::frame::VmSnapshot;
use serde_json::json;

use crate::core::HostCore;

pub const CHANNEL: &str = "ccm:cp-take";
pub const TAKE_GAP_MS: i64 = 4_000;
const WORKING: &str = "working";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub id: String,
    pub cwd: Option<String>,
    pub title: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Take {
    pub cwd: String,
    pub label: String,
}

pub fn encode_component(raw: &str) -> String {
    let mut out = String::new();
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn label(kind: &str, terminal_id: &str, title: &str) -> String {
    format!("{kind}@{}:{title}", encode_component(terminal_id))
}

#[derive(Default)]
pub struct CpState {
    last: HashMap<String, String>,
    taken: HashMap<String, i64>,
}

impl CpState {
    pub fn step(&mut self, seen: &[Seen], now_ms: i64) -> Vec<Take> {
        let mut out = Vec::new();
        for t in seen {
            let prev = self.last.insert(t.id.clone(), t.status.clone());
            let Some(cwd) = t.cwd.as_deref().filter(|c| !c.is_empty()) else { continue };
            let Some(prev) = prev.filter(|p| *p != t.status) else { continue };
            let kind = if t.status == WORKING {
                "before"
            } else if prev == WORKING && (t.status == "idle" || t.status == "waiting") {
                "after"
            } else {
                continue;
            };
            if now_ms - self.taken.get(cwd).copied().unwrap_or(i64::MIN / 2) < TAKE_GAP_MS {
                continue;
            }
            self.taken.insert(cwd.to_owned(), now_ms);
            out.push(Take { cwd: cwd.to_owned(), label: label(kind, &t.id, &t.title) });
        }
        self.last.retain(|id, _| seen.iter().any(|t| &t.id == id));
        out
    }
}

pub fn seen_of(snap: &VmSnapshot) -> Vec<Seen> {
    snap.state
        .terminals
        .values()
        .map(|t| Seen {
            id: t.id.clone(),
            cwd: t.cwd.clone(),
            title: t.alias.clone().filter(|a| !a.is_empty()).unwrap_or_else(|| t.title.clone()),
            status: t.status.as_str().to_owned(),
        })
        .collect()
}

pub fn run(core: &Arc<HostCore>, takes: Vec<Take>) {
    for take in takes {
        let weak = Arc::downgrade(core);
        let spawned = std::thread::Builder::new().name("turn-checkpoint".into()).spawn(move || {
            let Some(core) = weak.upgrade() else { return };
            if let Err(e) = core.call_inside(CHANNEL, json!([{ "root": take.cwd, "label": take.label }])) {
                eprintln!("[host] checkpoint: {e}");
            }
        });
        if let Err(e) = spawned {
            eprintln!("[host] checkpoint thread: {e}");
        }
    }
}

pub fn on_snapshot(core: &Arc<HostCore>, snap: &VmSnapshot, now_ms: i64) {
    let takes = core.services().checkpoint_step(&seen_of(snap), now_ms);
    run(core, takes);
}

#[cfg(test)]
mod tests;
