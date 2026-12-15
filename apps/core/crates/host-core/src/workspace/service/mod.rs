use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use serde_json::Value;

use super::{Asked, Caller, WorkspaceAction, WorkspaceHost};
use crate::core::HostCore;
use crate::sync::lock;

pub mod editors;
pub mod fake;
pub mod index;
pub mod io;
pub mod model;
pub mod notes;
pub mod route;
pub mod run;
pub mod run_calls;
pub mod run_pick;

pub use index::CallerPane;
pub use io::{HostIo, PanePlace, ServiceIo, TermInfo};
pub use model::ModelMirror;
pub use notes::{Notes, OwnerNote};
pub use run::RunCache;

pub struct WorkspaceService {
    io: Arc<dyn ServiceIo>,
    model: Mutex<ModelMirror>,
    notes: Mutex<Notes>,
    run: Mutex<RunCache>,
    run_wait: Duration,
}

impl WorkspaceService {
    pub fn new(io: Arc<dyn ServiceIo>) -> WorkspaceService {
        WorkspaceService { io, model: Mutex::new(ModelMirror::default()), notes: Mutex::new(Notes::default()), run: Mutex::new(RunCache::default()), run_wait: run_calls::RUN_REPLY }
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
        let from = args.get("from").and_then(Value::as_str).unwrap_or("");
        let calls = run_calls::RunCalls { io: &self.io, cache: &self.run, wait: self.run_wait };
        match action {
            WorkspaceAction::OwnerNotify => {
                let caller = self.caller(from);
                let reply = notes::notify(self.io.as_ref(), &mut lock(&self.notes), caller.as_ref(), args);
                if reply.get("ok") == Some(&Value::Bool(true)) {
                    self.io.notes_changed(&self.notes_json());
                }
                Some(reply)
            }
            WorkspaceAction::FileEditors => {
                let mut m = lock(&self.model);
                m.refresh(self.io.as_ref());
                let caller = index::resolve(self.io.as_ref(), &m, from);
                Some(editors::editors(self.io.as_ref(), &m, caller.as_ref(), args))
            }
            WorkspaceAction::RunApp | WorkspaceAction::RunStatus | WorkspaceAction::RunLog => {
                if self.caller(from).is_none() {
                    return Some(serde_json::json!({ "ok": false, "error": "caller" }));
                }
                Some(match action {
                    WorkspaceAction::RunApp => calls.app(args),
                    WorkspaceAction::RunStatus => calls.status(args),
                    _ => calls.log(args),
                })
            }
            _ => None,
        }
    }
}

impl WorkspaceHost for WorkspaceService {
    fn ready(&self) -> bool {
        true
    }

    fn ask(&self, action: WorkspaceAction, args: Value, _caller: &Caller, _deadline: Duration) -> Asked {
        self.answer(action, &args).map_or(Asked::Offline, Asked::Reply)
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
}

#[cfg(test)]
mod tests;
