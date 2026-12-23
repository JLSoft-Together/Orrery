use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use serde_json::Value;

use super::{Asked, Caller, WorkspaceAction, WorkspaceHost};
use crate::core::HostCore;
use crate::sync::lock;

pub mod acts;
pub mod agent_calls;
pub mod agent_status;
pub mod checklist;
pub mod compact;
pub mod compact_text;
pub mod editors;
pub mod extras;
pub mod fake;
pub mod handoff_merge;
pub mod index;
pub mod io;
pub mod mirror_carry;
pub mod model;
pub mod notes;
pub mod pane_life;
pub mod phone;
pub mod phone_ops;
pub mod requests;
pub mod route;
pub mod run;
pub mod run_calls;
pub mod run_pick;
pub mod summary;
pub mod telegram;
pub mod text;
pub mod ui_sync;
pub mod waking;

pub use index::CallerPane;
pub use io::{HostIo, PaneLink, PanePlace, ServiceIo, ShellExit, TermInfo};
pub use model::ModelMirror;
pub use notes::{Notes, OwnerNote};
pub use run::RunCache;

pub struct WorkspaceService {
    io: Arc<dyn ServiceIo>,
    model: Mutex<ModelMirror>,
    notes: Mutex<Notes>,
    run: Mutex<RunCache>,
    run_wait: Duration,
    extras: Mutex<extras::Extras>,
    summary: Mutex<extras::SummaryState>,
    statuses: Mutex<agent_status::AgentStatuses>,
    checks: checklist::Live,
    compact: Mutex<compact::Sweeper>,
    requests: Mutex<requests::RequestQueue>,
    takes: AtomicBool,
    driving: AtomicBool,
}

impl WorkspaceService {
    pub fn new(io: Arc<dyn ServiceIo>) -> WorkspaceService {
        WorkspaceService { io, model: Mutex::new(ModelMirror::default()), notes: Mutex::new(Notes::default()), run: Mutex::new(RunCache::default()), run_wait: run_calls::RUN_REPLY, extras: Mutex::default(), summary: Mutex::default(), statuses: Mutex::default(), checks: Default::default(), compact: Mutex::default(), requests: Mutex::default(), takes: AtomicBool::new(false), driving: AtomicBool::new(false) }
    }

    pub fn with_run_wait(mut self, wait: Duration) -> WorkspaceService {
        self.run_wait = wait;
        self
    }

    pub fn for_core(core: Weak<HostCore>) -> WorkspaceService {
        WorkspaceService::new(Arc::new(HostIo::new(core)))
    }

    pub fn on_run_event(&self, event: &Value) {
        lock(&self.run).handle_event(event);
    }

    pub fn notes_json(&self) -> Value {
        lock(&self.notes).to_json()
    }

    pub fn note_of(&self, terminal_id: &str) -> Option<OwnerNote> {
        lock(&self.notes).get(terminal_id).cloned()
    }

    pub fn pane_count(&self) -> usize {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        m.model().panes.len()
    }

    pub fn caller(&self, from: &str) -> Option<CallerPane> {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        index::resolve(self.io.as_ref(), &m, from)
    }

    pub fn answer(&self, action: WorkspaceAction, args: &Value) -> Option<Value> {
        let from = args.get("from").and_then(Value::as_str).unwrap_or("").to_owned();
        self.answer_as(action, args, &Caller::Mcp { pane: from })
    }

    pub fn answer_as(&self, action: WorkspaceAction, args: &Value, caller: &Caller) -> Option<Value> {
        let from = args.get("from").and_then(Value::as_str).unwrap_or("");
        let calls = run_calls::RunCalls { io: &self.io, cache: &self.run, wait: self.run_wait };
        use WorkspaceAction as W;
        match action {
            W::OwnerNotify => {
                let caller = self.caller(from);
                let reply = notes::notify(self.io.as_ref(), &mut lock(&self.notes), caller.as_ref(), args);
                if reply.get("ok") == Some(&Value::Bool(true)) {
                    self.io.notes_changed(&self.notes_json());
                }
                Some(reply)
            }
            W::FileEditors => {
                let mut m = lock(&self.model);
                m.refresh(self.io.as_ref());
                let caller = index::resolve(self.io.as_ref(), &m, from);
                Some(editors::editors(self.io.as_ref(), &m, caller.as_ref(), args))
            }
            W::RunApp | W::RunStatus | W::RunLog => {
                if self.caller(from).is_none() {
                    return Some(serde_json::json!({ "ok": false, "error": "caller" }));
                }
                Some(match action {
                    W::RunApp => calls.app(args),
                    W::RunStatus => calls.status(args),
                    _ => calls.log(args),
                })
            }
            _ => Some(self.pane_action(action, args, caller)),
        }
    }

    fn pane_action(&self, action: WorkspaceAction, args: &Value, caller: &Caller) -> Value {
        use WorkspaceAction as W;
        let mut m = lock(&self.model);
        let mut a = acts::Acts::new(self.io.as_ref(), &mut m);
        a.can_wake = self.takes.load(Ordering::SeqCst);
        let before = requests::Shape::of(a.m.model());
        let fixed = actual_pane(a.m, args);
        let args = fixed.as_ref().unwrap_or(args);
        let out = match action {
            W::SessionOpen | W::WorkspaceShow | W::SessionList | W::SessionSendTo | W::SessionClose => agent_calls::answer(&mut a, action, args, caller),
            W::SessionStatus | W::SessionSend | W::SessionSendAll | W::SessionKeys | W::SessionTail | W::SessionCompact | W::SessionCloseOwner | W::SessionFocus | W::SessionCreate | W::SessionResumeList | W::SessionResume | W::SessionAnswer => telegram::answer(&mut a, action, args),
            W::RemoteSummaryGet => return summary::build(&a, &mut lock(&self.summary)),
            W::ChecklistRun => checklist::run(&mut a, &self.checks, self.io.clone(), args),
            _ => phone::answer(&mut a, &mut lock(&self.extras), action, args),
        };
        self.emit(&mut a, &before);
        let pending = std::mem::take(&mut a.notes);
        let drive = a.drive;
        summary::publish(&a, &mut lock(&self.summary));
        drop(m);
        if drive {
            self.start_driving();
        }
        self.add_notes(pending);
        out
    }

    fn add_notes(&self, pending: Vec<(String, String)>) {
        if pending.is_empty() {
            return;
        }
        {
            let mut notes = lock(&self.notes);
            for (tid, body) in pending {
                let at = core_prefs::iso(self.io.now_ms());
                notes.add(self.io.as_ref(), &tid, OwnerNote { text: body, level: "info".into(), at, merged: 0 });
            }
        }
        self.io.notes_changed(&self.notes_json());
    }

    pub fn tick(&self) {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        lock(&self.statuses).sync(self.io.as_ref(), &m);
        if m.model().panes.is_empty() {
            return;
        }
        let mut a = acts::Acts::new(self.io.as_ref(), &mut m);
        let before = requests::Shape::of(a.m.model());
        a.flush_pending();
        waking::step(&mut a);
        compact::tick(&mut a, &mut lock(&self.compact));
        self.emit(&mut a, &before);
        summary::publish(&a, &mut lock(&self.summary));
        let pending = std::mem::take(&mut a.notes);
        drop(m);
        self.add_notes(pending);
    }

    pub fn on_status_event(&self, payload: &Value) -> bool {
        lock(&self.statuses).on_event(payload)
    }

    pub fn status_of(&self, pane_key: &str) -> Option<core_vm::derive::status::WorkflowStatus> {
        lock(&self.statuses).status_of(pane_key).cloned()
    }

    pub fn compact_cancel(&self, pane_key: &str) -> bool {
        let mut m = lock(&self.model);
        compact::cancel(&mut acts::Acts::new(self.io.as_ref(), &mut m), pane_key)
    }

    pub fn compact_stop_auto(&self, pane_key: &str) -> bool {
        let mut m = lock(&self.model);
        compact::stop_auto(&mut acts::Acts::new(self.io.as_ref(), &mut m), pane_key)
    }

    pub fn summary_json(&self) -> Value {
        let mut m = lock(&self.model);
        let a = acts::Acts::new(self.io.as_ref(), &mut m);
        summary::build(&a, &mut lock(&self.summary))
    }
}

fn actual_pane(m: &ModelMirror, args: &Value) -> Option<Value> {
    let key = args.get("cmd")?.get("paneKey")?.as_str()?;
    let real = m.actual(key);
    if real == key {
        return None;
    }
    let mut out = args.clone();
    out["cmd"]["paneKey"] = Value::from(real);
    Some(out)
}

impl WorkspaceHost for WorkspaceService {
    fn ready(&self) -> bool {
        true
    }

    fn ask(&self, action: WorkspaceAction, args: Value, caller: &Caller, _deadline: Duration) -> Asked {
        self.answer_as(action, &args, caller).map_or(Asked::Offline, Asked::Reply)
    }

    fn focus_terminal(&self, _terminal: &str, _deadline: Duration) -> bool {
        false
    }

    fn save_all_editors(&self, _deadline: Duration) -> bool {
        false
    }
}

pub struct ServiceLink {
    core: Weak<HostCore>,
}

impl ServiceLink {
    pub fn new(core: Weak<HostCore>) -> ServiceLink {
        ServiceLink { core }
    }

    fn service(&self) -> Option<Arc<WorkspaceService>> {
        self.core.upgrade().map(|c| c.workspace_service())
    }
}

impl WorkspaceHost for ServiceLink {
    fn ready(&self) -> bool {
        self.service().is_some()
    }

    fn ask(&self, action: WorkspaceAction, args: Value, caller: &Caller, deadline: Duration) -> Asked {
        self.service().map_or(Asked::Offline, |s| s.ask(action, args, caller, deadline))
    }

    fn focus_terminal(&self, terminal: &str, deadline: Duration) -> bool {
        self.service().is_some_and(|s| s.focus_terminal(terminal, deadline))
    }

    fn save_all_editors(&self, deadline: Duration) -> bool {
        self.service().is_some_and(|s| s.save_all_editors(deadline))
    }
}

impl HostCore {
    pub fn workspace_service(&self) -> Arc<WorkspaceService> {
        self.service.get_or_init(|| Arc::new(WorkspaceService::for_core(self.weak()))).clone()
    }

    pub fn run_event_to_service(&self, event: &Value) {
        if let Some(s) = self.service.get() {
            s.on_run_event(event);
        }
    }

    pub fn status_event_to_service(&self, event: &Value) {
        if let Some(s) = self.service.get() {
            s.on_status_event(event);
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_compact;
#[cfg(test)]
mod tests_handoff;
#[cfg(test)]
mod tests_life;
#[cfg(test)]
mod tests_panes;
#[cfg(test)]
mod tests_p55;
#[cfg(test)]
mod tests_phone;
#[cfg(test)]
mod tests_requests;
#[cfg(test)]
mod tests_ui;
#[cfg(test)]
mod tests_waking;
