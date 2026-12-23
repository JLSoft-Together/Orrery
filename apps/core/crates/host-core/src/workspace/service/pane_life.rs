use std::sync::atomic::Ordering;
use std::sync::Arc;

use term_core::client::ClientEvent;

pub use core_vm::workspace::pane_life::{Kill, LifeCtx, LifeEffect, PtyEvent, SUBMIT_DELAY_MS, Reconnect, StartPlan};
pub use core_vm::workspace::pane_state::McpFacts;
use core_vm::workspace::{PaneState, WsAction};

use super::acts::Acts;
use super::requests::Shape;
use super::WorkspaceService;
use crate::sync::lock;
use crate::term_hub::{LifeTap, TermOpen};

pub fn pty_event_of(ev: &ClientEvent) -> Option<PtyEvent> {
    Some(match ev {
        ClientEvent::Ready { id, pid, cwd, replay, .. } => PtyEvent::Ready { id: id.clone(), pid: *pid, cwd: cwd.clone(), replay: *replay },
        ClientEvent::Pid(pid) => PtyEvent::Pid(*pid),
        ClientEvent::Resized { .. } => PtyEvent::Resized,
        ClientEvent::Branch(b) => PtyEvent::Branch(b.clone()),
        ClientEvent::Cwd(c) => PtyEvent::Cwd(c.clone()),
        ClientEvent::Exit { code } => PtyEvent::Exit { code: *code },
        ClientEvent::Gone => PtyEvent::Gone,
        ClientEvent::Error { message } => PtyEvent::Error { message: message.clone() },
        ClientEvent::Disconnected { .. } => PtyEvent::Closed,
        ClientEvent::Data(_) | ClientEvent::Cmd(_) | ClientEvent::Owners(_) | ClientEvent::Worktree(_) | ClientEvent::Reattaching { .. } => return None,
    })
}

pub fn open_failure_event(what: &TermOpen) -> PtyEvent {
    match what {
        TermOpen::Agent { preset, .. } if preset != "claude" && preset != "codex" => PtyEvent::PresetOff,
        _ => PtyEvent::OpenFailed,
    }
}

impl WorkspaceService {
    pub fn on_pty_event(&self, key: &str, ev: PtyEvent, ctx: LifeCtx) -> Vec<LifeEffect> {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        let effects = m.mutate(self.io.as_ref(), |model| model.on_pty_event(key, ev, ctx));
        if effects.contains(&LifeEffect::ArmPrefill) {
            Acts::new(self.io.as_ref(), &mut m).deliver(key);
        }
        effects
    }

    pub fn on_client_event(&self, key: &str, ev: &ClientEvent, ctx: LifeCtx) -> Vec<LifeEffect> {
        pty_event_of(ev).map_or_else(Vec::new, |p| self.on_pty_event(key, p, ctx))
    }

    pub fn wake(&self, keys: &[String]) -> Vec<String> {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        let parked: Vec<String> = keys.iter().filter(|k| m.model().pane(k).is_some_and(|p| p.state == PaneState::Parked)).cloned().collect();
        if parked.is_empty() {
            return parked;
        }
        m.dispatch(self.io.as_ref(), WsAction::Wake(parked.clone()));
        parked
    }

    pub fn wake_asked(&self, key: &str) -> bool {
        if !self.takes.load(Ordering::SeqCst) {
            return !self.wake(&[key.to_owned()]).is_empty();
        }
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        let key = m.actual(key).to_owned();
        if m.model().pane(&key).is_none_or(|p| p.state != PaneState::Parked) {
            return false;
        }
        let mut a = Acts::new(self.io.as_ref(), &mut m);
        let before = Shape::of(a.m.model());
        a.m.dispatch(a.io, WsAction::Wake(vec![key]));
        self.emit(&mut a, &before);
        true
    }

    pub fn save_panes(&self, json: &str) -> bool {
        let Some(doc) = serde_json::from_str::<serde_json::Value>(json).ok().filter(|v| v.get("panes").is_some_and(|p| p.is_array())) else { return false };
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        m.adopt(&doc);
        self.io.set_pref(super::model::PANES_KEY, json);
        Acts::new(self.io.as_ref(), &mut m).flush_pending();
        true
    }

    pub fn start_plan(&self, key: &str) -> Option<(StartPlan, bool)> {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        m.model().start_plan(key)
    }

    pub fn begin_reconnect(&self, key: &str) -> Option<Reconnect> {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        m.mutate(self.io.as_ref(), |model| model.begin_reconnect(key))
    }

    pub fn begin_restart(&self, key: &str, keep_session: bool) -> Option<Kill> {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        m.mutate(self.io.as_ref(), |model| model.begin_restart(key, keep_session))
    }

    pub fn pane_mcp_missing(&self, key: &str) -> bool {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        let Some(pane) = m.model().pane(key) else { return false };
        let Some(session) = pane.session_id.as_deref().filter(|s| !s.is_empty()) else { return false };
        core_vm::workspace::pane_state::mcp_missing(pane, &self.io.mcp_facts(session))
    }

    pub fn reload_mcp(&self, key: &str, owner_click: bool) -> bool {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        m.mutate(self.io.as_ref(), |model| model.reload_mcp(key, owner_click))
    }
}

pub type LifeFx = Arc<dyn Fn(Vec<LifeEffect>) + Send + Sync>;
pub type LifeCtxFn = Arc<dyn Fn() -> LifeCtx + Send + Sync>;

pub struct PaneTap {
    service: Arc<WorkspaceService>,
    key: String,
    ctx: LifeCtxFn,
    fx: LifeFx,
}

impl PaneTap {
    pub fn new(service: Arc<WorkspaceService>, key: &str, ctx: LifeCtxFn, fx: LifeFx) -> PaneTap {
        PaneTap { service, key: key.to_owned(), ctx, fx }
    }

    pub fn open_failed(&self, what: &TermOpen) {
        self.apply(open_failure_event(what));
    }

    fn apply(&self, ev: PtyEvent) {
        let effects = self.service.on_pty_event(&self.key, ev, (self.ctx)());
        if !effects.is_empty() {
            (self.fx)(effects);
        }
    }
}

impl LifeTap for PaneTap {
    fn on_client(&self, ev: &ClientEvent) {
        if let Some(p) = pty_event_of(ev) {
            self.apply(p);
        }
    }
}
