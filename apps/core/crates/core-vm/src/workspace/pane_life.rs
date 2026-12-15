use serde_json::{json, Map, Value};

use super::closed::{reopen_as, resume_id_of};
use super::model::{Pane, PaneState};
use super::store::WorkspaceModel;

pub const PENDING_GRACE_MS: u64 = 4000;
pub const PREFILL_FALLBACK_MS: u64 = 20_000;
pub const SUBMIT_DELAY_MS: u64 = 200;
pub const TOUCH_MS: u64 = 5000;

pub const ERR_GONE: &str = "workspace.state.gone";
pub const ERR_DISCONNECTED: &str = "workspace.state.disconnected";
pub const ERR_UNAVAILABLE: &str = "workspace.state.unavailable";
pub const ERR_PRESET: &str = "workspace.error.preset";

pub fn error_key(message: &str) -> String {
    format!("workspace.error.{message}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PtyEvent {
    Ready { id: String, pid: u32, cwd: String, replay: bool },
    Pid(u32),
    Resized,
    Branch(Option<String>),
    Cwd(Option<String>),
    Exit { code: i64 },
    Gone,
    Error { message: String },
    Closed,
    OpenFailed,
    PresetOff,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LifeCtx {
    pub restored_on_mount: bool,
    pub prefill_armed: bool,
    pub visible: bool,
    pub focused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LifeEffect {
    StopBoot,
    ResetDev,
    ReleaseTicket { ok: bool },
    ResizeToView,
    SetSized(bool),
    SchedulePending { grace_ms: u64 },
    ArmPrefill,
    FocusTerm,
    Connected(bool),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartPlan {
    Parked,
    Attach { id: String },
    Spawn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reconnect {
    Restart,
    Attach { id: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kill {
    Connection,
    ById(String),
    Nothing,
}

pub fn kill_plan(session_id: Option<&str>, connection_open: bool) -> Kill {
    if connection_open {
        return Kill::Connection;
    }
    match session_id.filter(|s| !s.is_empty()) {
        Some(id) => Kill::ById(id.to_string()),
        None => Kill::Nothing,
    }
}

fn patch(pairs: &[(&str, Value)]) -> Map<String, Value> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

fn opt(v: &Option<String>) -> Value {
    v.as_ref().map_or(Value::Null, |s| Value::String(s.clone()))
}

impl WorkspaceModel {
    pub fn start_plan(&self, key: &str) -> Option<(StartPlan, bool)> {
        let p = self.pane(key)?;
        let restored = p.session_id.as_deref().is_some_and(|s| !s.is_empty());
        if p.state == PaneState::Parked {
            return Some((StartPlan::Parked, restored));
        }
        match p.session_id.clone().filter(|s| !s.is_empty()) {
            Some(id) => Some((StartPlan::Attach { id }, restored)),
            None => Some((StartPlan::Spawn, restored)),
        }
    }

    pub fn on_pty_event(&mut self, key: &str, ev: PtyEvent, ctx: LifeCtx) -> Vec<LifeEffect> {
        let Some(pane) = self.pane(key).cloned() else { return Vec::new() };
        let mut out = Vec::new();
        match ev {
            PtyEvent::Ready { id, pid, cwd, replay } => {
                if pane.cwd.as_deref().is_some_and(|c| !c.is_empty()) && !replay {
                    self.remember(&cwd);
                }
                let pid_value = if pid == 0 { Value::Null } else { json!(pid) };
                self.update(key, &patch(&[("sessionId", json!(id)), ("pid", pid_value), ("cwd", json!(cwd)), ("state", json!("running")), ("error", Value::Null)]));
                out.push(LifeEffect::ReleaseTicket { ok: true });
                out.push(LifeEffect::ResizeToView);
                if pane.pending_command.as_deref().is_some_and(|c| !c.is_empty()) && !replay {
                    out.push(LifeEffect::SchedulePending { grace_ms: PENDING_GRACE_MS });
                }
                if !replay && pane.open_ticket.is_some() {
                    self.update(key, &patch(&[("openTicket", Value::Null)]));
                }
                if pane.prefill.as_deref().is_some_and(|c| !c.is_empty()) && (!replay || !ctx.prefill_armed) {
                    out.push(LifeEffect::ArmPrefill);
                }
                out.push(LifeEffect::Connected(true));
                self.deliver_deferred(key);
                if ctx.visible && ctx.focused {
                    out.push(LifeEffect::FocusTerm);
                }
            }
            PtyEvent::Pid(pid) => self.update(key, &patch(&[("pid", json!(pid))])),
            PtyEvent::Resized => out.push(LifeEffect::SetSized(true)),
            PtyEvent::Branch(b) => self.update(key, &patch(&[("branch", opt(&b))])),
            PtyEvent::Cwd(Some(c)) if !c.is_empty() => self.update(key, &patch(&[("liveCwd", json!(c))])),
            PtyEvent::Cwd(_) => {}
            PtyEvent::Exit { code } => {
                out.extend([LifeEffect::StopBoot, LifeEffect::ResetDev, LifeEffect::ReleaseTicket { ok: false }]);
                self.update(key, &patch(&[("state", json!("exited")), ("exitCode", json!(code))]));
            }
            PtyEvent::Gone => {
                out.push(LifeEffect::StopBoot);
                if ctx.restored_on_mount {
                    self.remove(key);
                } else {
                    self.update(key, &patch(&[("state", json!("gone")), ("error", json!(ERR_GONE))]));
                }
            }
            PtyEvent::Error { message } => {
                out.extend([LifeEffect::StopBoot, LifeEffect::ReleaseTicket { ok: false }]);
                if message == "cwd" {
                    if let Some(c) = pane.cwd.as_deref().filter(|c| !c.is_empty()) {
                        self.forget(c);
                    }
                }
                self.update(key, &patch(&[("state", json!("error")), ("error", json!(error_key(&message)))]));
            }
            PtyEvent::Closed => {
                out.extend([LifeEffect::Connected(false), LifeEffect::StopBoot, LifeEffect::ReleaseTicket { ok: false }]);
                if matches!(pane.state, PaneState::Running | PaneState::Starting) {
                    self.update(key, &patch(&[("state", json!("error")), ("error", json!(ERR_DISCONNECTED))]));
                }
            }
            PtyEvent::OpenFailed => {
                out.push(LifeEffect::ReleaseTicket { ok: false });
                self.update(key, &patch(&[("state", json!("error")), ("error", json!(ERR_UNAVAILABLE))]));
            }
            PtyEvent::PresetOff => self.update(key, &patch(&[("state", json!("error")), ("error", json!(ERR_PRESET))])),
        }
        out
    }

    pub fn begin_reconnect(&mut self, key: &str) -> Option<Reconnect> {
        let id = self.pane(key)?.session_id.clone().filter(|s| !s.is_empty());
        match id {
            None => Some(Reconnect::Restart),
            Some(id) => {
                self.update(key, &patch(&[("state", json!("starting")), ("error", Value::Null)]));
                Some(Reconnect::Attach { id })
            }
        }
    }

    pub fn begin_restart(&mut self, key: &str, keep_session: bool) -> Option<Kill> {
        let pane: Pane = self.pane(key)?.clone();
        let kill = kill_plan(pane.session_id.as_deref(), false);
        let kept = if keep_session && pane.preset == "claude" { resume_id_of(&pane) } else { None };
        let again = (pane.preset == "shell").then(|| reopen_as(&pane)).filter(|a| a.preset != "shell");
        let next_preset = again.as_ref().map_or(pane.preset.as_str(), |a| a.preset.as_str()).to_string();
        let next_resume = if kept.is_some() { kept.clone() } else { again.as_ref().map_or(pane.resume.clone(), |a| a.resume.clone()) };
        let minted = (kept.is_none() && next_preset == "claude" && next_resume.is_none() && pane.open_ticket.is_none()).then(|| self.env.ids.uuid());
        let mut p = Map::new();
        if let Some(a) = &again {
            p.insert("preset".into(), json!(a.preset));
            p.insert("cwd".into(), opt(&a.cwd));
            p.insert("resume".into(), opt(&a.resume));
            p.insert("agentSessionId".into(), opt(&a.resume));
        }
        if let Some(k) = &kept {
            p.insert("resume".into(), json!(k));
            p.insert("agentSessionId".into(), json!(k));
            p.insert("mintedSession".into(), Value::Null);
        }
        p.insert("state".into(), json!("starting"));
        for f in ["sessionId", "pid", "terminalId", "agent", "branch", "liveCwd", "exitCode", "error", "ranCommand", "untouchedSession"] {
            p.insert(f.into(), Value::Null);
        }
        if let Some(m) = &minted {
            p.insert("agentSessionId".into(), json!(m));
            p.insert("mintedSession".into(), json!(m));
        }
        self.update(key, &p);
        Some(kill)
    }

    pub fn settle_fork(&mut self, key: &str) {
        let Some(p) = self.pane(key) else { return };
        if p.fork != Some(true) {
            return;
        }
        let minted = opt(&p.minted_session);
        self.update(key, &patch(&[("fork", Value::Null), ("sessionName", Value::Null), ("resume", Value::Null), ("agentSessionId", minted)]));
    }
}

impl WorkspaceModel {
    pub fn reload_mcp(&mut self, key: &str, owner_click: bool) -> bool {
        if !owner_click {
            return false;
        }
        let ok = self.pane(key).is_some_and(|p| p.is_term() && p.state == PaneState::Running && matches!(p.preset_now(), "claude" | "codex"));
        if ok {
            self.request_restart(key);
        }
        ok
    }
}
