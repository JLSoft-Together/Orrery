use std::sync::Mutex;

use core_prefs::PrefOp;
use core_store::model::TerminalStatus;
use core_store::persist::localtime::{parse_iso, Zone};
use core_vm::derive::inbox::{waiting_reason, InboxReason};
use core_vm::state::MonitorState;
use serde_json::Value;

use super::facts::{flag, KEY_NOTIFY};
use crate::core::HostCore;
use crate::sync::lock;

pub const KINDS: [(&str, &str); 4] = [("stuck", KEY_STUCK), ("loop", KEY_LOOP), ("context", KEY_CONTEXT), ("limit", KEY_LIMIT)];
pub const KEY_STUCK: &str = "ccm.notify.stuck";
pub const KEY_LOOP: &str = "ccm.notify.loop";
pub const KEY_CONTEXT: &str = "ccm.notify.context";
pub const KEY_LIMIT: &str = "ccm.notify.limit";
pub const KEY_LIMIT_SEEN: &str = "ccm.notify.limitSeen";
pub const KEY_WAITING: &str = "ccm.notify.waiting";
pub const KEY_DONE: &str = "ccm.notify.done";
const SAME_WINDOW_MS: i64 = 30 * 60_000;
const SAME_EVENT_MS: i64 = 10_000;

pub fn snoozed(state: &MonitorState, terminal_id: &str, now_ms: i64) -> bool {
    state.snoozes.get(terminal_id).is_some_and(|s| s.until.0 > now_ms as f64)
}

pub fn same_window(seen: Option<&str>, resets_at: &str) -> bool {
    let at = |s: &str| parse_iso(s, Zone::Local);
    match (seen.and_then(at), at(resets_at)) {
        (Some(a), Some(b)) => (a - b).abs() < SAME_WINDOW_MS,
        _ => seen == Some(resets_at),
    }
}

fn limit_is_new(core: &HostCore) -> bool {
    let snap = core.vm().snapshot();
    let Some(resets_at) = snap.state.extras.limits.as_ref().and_then(|l| l.five_hour.as_ref()).and_then(|w| w.resets_at.clone()) else { return true };
    let Some(prefs) = core.prefs() else { return true };
    if same_window(prefs.get(KEY_LIMIT_SEEN).as_deref(), &resets_at) {
        return false;
    }
    let _ = prefs.apply(&[PrefOp::Set { key: KEY_LIMIT_SEEN.to_owned(), value: resets_at }]);
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alert<'a> {
    pub kind: &'a str,
    pub event: Option<&'a str>,
    pub terminal: Option<&'a str>,
}

impl<'a> Alert<'a> {
    pub fn read(msg: &'a Value) -> Option<Alert<'a>> {
        let text = |k: &str| msg.get(k).and_then(Value::as_str);
        Some(Alert { kind: text("kind")?, event: text("event"), terminal: text("terminalId") })
    }

    fn rule(&self) -> Option<(Option<&'static str>, &'static str)> {
        match (self.kind, self.event) {
            ("job", _) => Some((None, "job")),
            ("idle" | "disk" | "sensitive", _) => Some((None, "error")),
            ("note", Some("waiting")) => Some((Some(KEY_WAITING), "reminder")),
            ("note", Some("done")) => Some((Some(KEY_DONE), "done")),
            (kind, _) => KINDS.iter().find(|(k, _)| *k == kind).map(|(_, key)| (Some(*key), "error")),
        }
    }
}

pub fn told_by_shell(state: &MonitorState, kind: &str, terminal_id: &str) -> bool {
    let Some(t) = state.terminals.get(terminal_id).filter(|t| t.status == TerminalStatus::Waiting) else { return false };
    match kind {
        "job" => true,
        "sensitive" => waiting_reason(t.waiting_for.as_deref()) == InboxReason::Permission,
        _ => false,
    }
}

pub fn allowed(core: &HostCore, alert: &Alert, now_ms: i64) -> bool {
    allowed_in(core, &core.vm().snapshot().state, alert, now_ms)
}

fn allowed_in(core: &HostCore, state: &MonitorState, alert: &Alert, now_ms: i64) -> bool {
    if alert.kind == "test" {
        return true;
    }
    let Some((key, level)) = alert.rule() else { return false };
    if !flag(core, KEY_NOTIFY, true) || key.is_some_and(|k| !flag(core, k, true)) || core.ui().window_focused() {
        return false;
    }
    match alert.terminal {
        Some(id) => !snoozed(state, id, now_ms) && !(flag(core, KEY_WAITING, true) && told_by_shell(state, alert.kind, id)) && super::level_gate::terminal_allowed(core, id, level),
        None => alert.kind != "limit" || limit_is_new(core),
    }
}

struct Shown {
    kind: String,
    terminal: String,
    tag: String,
    at_ms: i64,
}

#[derive(Default)]
pub struct Recent(Vec<Shown>);

impl Recent {
    pub fn add(&mut self, alert: &Alert, tag: &str, now_ms: i64) {
        let Some(terminal) = alert.terminal.filter(|_| matches!(alert.kind, "job" | "sensitive")) else { return };
        self.0.retain(|s| s.tag != tag && now_ms - s.at_ms <= SAME_EVENT_MS);
        self.0.push(Shown { kind: alert.kind.to_owned(), terminal: terminal.to_owned(), tag: tag.to_owned(), at_ms: now_ms });
    }

    pub fn take_told(&mut self, state: &MonitorState, now_ms: i64) -> Vec<String> {
        self.0.retain(|s| now_ms - s.at_ms <= SAME_EVENT_MS);
        let (told, rest) = std::mem::take(&mut self.0).into_iter().partition(|s: &Shown| told_by_shell(state, &s.kind, &s.terminal));
        self.0 = rest;
        let told: Vec<Shown> = told;
        told.into_iter().map(|s| s.tag).collect()
    }
}

pub fn withdraw_told(core: &HostCore, recent: &Mutex<Recent>, state: &MonitorState, now_ms: i64) {
    if !flag(core, KEY_NOTIFY, true) || !flag(core, KEY_WAITING, true) {
        return;
    }
    let tags = lock(recent).take_told(state, now_ms);
    for tag in tags {
        core.ui().withdraw(&tag);
    }
}

#[cfg(test)]
mod tests;
