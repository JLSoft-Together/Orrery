use std::any::Any;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::gate::{Answer, Miss, WebGate};
use super::{Asked, Caller, WorkspaceAction, WorkspaceHost};
use crate::config::uuid;
use crate::core::HostCore;
use crate::ui::Target;

pub const ORRERY_EVENT: &str = "ccm:orrery";
pub const FOCUS_EVENT: &str = "ccm:focus";
pub const FOCUS_ID: &str = "focus";
pub const SAVE_ALL_EVENT: &str = "ccm:editor-save-all";
pub const DRAFT_FLUSH_EVENT: &str = "ccm:editor-draft-flush";
pub const MAIN_LABEL: &str = "main";

pub trait PageKeep: Send + Sync + 'static {
    fn awake(&self) -> Box<dyn Any>;
    fn keep_running(&self);
    fn alive(&self, _label: &str) -> bool {
        true
    }
}

pub struct NoKeep;

impl PageKeep for NoKeep {
    fn awake(&self) -> Box<dyn Any> {
        Box::new(())
    }
    fn keep_running(&self) {}
}

pub fn save_reply_key(label: &str, id: u64) -> String {
    format!("editor-save:{label}:{id}")
}

pub struct PageWorkspace {
    core: Weak<HostCore>,
    gate: WebGate,
    keep: Box<dyn PageKeep>,
    save_seq: AtomicU64,
}

impl PageWorkspace {
    pub fn new(core: &Arc<HostCore>, keep: impl PageKeep) -> Arc<PageWorkspace> {
        Arc::new(PageWorkspace { core: Arc::downgrade(core), gate: WebGate::default(), keep: Box::new(keep), save_seq: AtomicU64::new(0) })
    }

    pub fn set_ready(&self, on: bool) {
        self.gate.set_ready(on);
    }

    pub fn page_alive(&self, label: &str) -> bool {
        self.keep.alive(label)
    }

    pub fn page_started(&self) {
        self.gate.page_started();
    }

    pub fn ask_page(&self, id: &str, event: &str, payload: Value, wait: Duration, park: bool) -> Answer {
        let Some(core) = self.core.upgrade() else { return Answer::Failed(Miss::NoWindow) };
        let ui = core.ui();
        if !ui.has_main() {
            return Answer::Failed(Miss::NoWindow);
        }
        let _awake = self.keep.awake();
        let emit = |p: Value| {
            ui.emit(Target::Main, event, p);
            true
        };
        self.gate.ask(core.asks().replies(), id, payload, wait, park, &emit)
    }

    pub fn resume_page(&self, id: &str, event: &str, wait: Duration) -> Result<Value, Miss> {
        let Some(core) = self.core.upgrade() else { return Err(Miss::NoWindow) };
        let ui = core.ui();
        let _awake = self.keep.awake();
        self.keep.keep_running();
        let emit = |p: Value| {
            if !ui.has_main() {
                return false;
            }
            ui.emit(Target::Main, event, p);
            true
        };
        self.gate.resume(core.asks().replies(), id, wait, &emit)
    }

    pub fn ask_raw(&self, id: &str, event: &str, payload: Value, wait: Duration) -> Option<Value> {
        match self.ask_page(id, event, payload, wait, false) {
            Answer::Reply(v) => Some(v),
            _ => None,
        }
    }

    pub fn save_editors(&self, labels: &[String], wait: Duration) -> bool {
        let Some(core) = self.core.upgrade() else { return labels.is_empty() };
        ask_to_save(&core, &self.save_seq, labels, wait)
    }
}

pub(crate) fn ask_to_save(core: &HostCore, seq: &AtomicU64, labels: &[String], wait: Duration) -> bool {
    ask_editors(core, SAVE_ALL_EVENT, seq, labels, wait)
}

pub(crate) fn ask_editors(core: &HostCore, event: &str, seq: &AtomicU64, labels: &[String], wait: Duration) -> bool {
    let ui = core.ui();
    let mut waits = Vec::new();
    for label in labels {
        let id = seq.fetch_add(1, Ordering::SeqCst) + 1;
        let key = save_reply_key(label, id);
        let rx = core.asks().open(&key);
        ui.emit(Target::Owner(label.clone()), event, json!(id));
        waits.push((key, rx));
    }
    let deadline = Instant::now() + wait;
    let mut ok = true;
    for (key, rx) in waits {
        let got = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).ok();
        core.asks().close(&key);
        ok &= got == Some(Value::Bool(true));
    }
    ok
}

impl WorkspaceHost for PageWorkspace {
    fn ready(&self) -> bool {
        self.core.upgrade().is_some_and(|c| c.ui().has_main())
    }

    fn ask(&self, action: WorkspaceAction, args: Value, caller: &Caller, deadline: Duration) -> Asked {
        let id = uuid();
        let req = json!({ "id": id, "action": action.as_str(), "args": args, "caller": caller.to_json() });
        match self.ask_raw(&id, ORRERY_EVENT, req, deadline) {
            Some(v) => Asked::Reply(v),
            None => Asked::Offline,
        }
    }

    fn focus_terminal(&self, terminal: &str, deadline: Duration) -> bool {
        self.ask_raw(FOCUS_ID, FOCUS_EVENT, json!(terminal), deadline) == Some(Value::Bool(true))
    }

    fn save_all_editors(&self, deadline: Duration) -> bool {
        self.save_editors(&[MAIN_LABEL.to_owned()], deadline)
    }
}

#[cfg(test)]
mod tests;
