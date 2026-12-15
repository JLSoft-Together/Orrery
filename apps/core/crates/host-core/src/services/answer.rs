use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use core_vm::derive::inbox_answer::{clean_answer_text, InboxAnswerPlan};
use core_vm::toasts::{ToastInput, ToastKind};

use super::text::{text, Text};
use crate::core::HostCore;
use crate::monitor::{answer_plan, InboxItem};
use crate::sync::lock;
use crate::term_hub::BoardPane;
use crate::ui::NoticeReplyEvent;

pub const REFUSED_TOAST: &str = "reply-refused";
const REFUSED_MS: u64 = 6_000;
const WAITING: &str = "waiting";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextResult {
    Sent,
    Changed,
    Gone,
    Busy,
    Empty,
}

impl TextResult {
    pub fn as_str(self) -> &'static str {
        match self {
            TextResult::Sent => "sent",
            TextResult::Changed => "changed",
            TextResult::Gone => "gone",
            TextResult::Busy => "busy",
            TextResult::Empty => "empty",
        }
    }

    pub fn refusal(self, t: &Text) -> Option<&'static str> {
        match self {
            TextResult::Sent => None,
            TextResult::Changed => Some(t.reply_changed),
            TextResult::Gone => Some(t.reply_gone),
            TextResult::Busy => Some(t.reply_busy),
            TextResult::Empty => Some(t.reply_empty),
        }
    }
}

pub type RouteFn<'a> = dyn Fn(&str, &[u8]) -> Result<(), String> + 'a;

pub type KeyRoute = Arc<dyn Fn(&Arc<HostCore>, &str, &[u8]) -> Result<(), String> + Send + Sync>;

#[derive(Default)]
pub struct TextGate {
    sent: HashMap<String, String>,
    inflight: HashSet<String>,
}

impl TextGate {
    pub fn is_sent(&self, item_id: &str, stamp: &str) -> bool {
        self.sent.get(item_id).is_some_and(|s| s == stamp)
    }

    pub fn mark(&mut self, item_id: &str, stamp: &str, live: &[InboxItem]) {
        self.sent.retain(|id, _| live.iter().any(|i| &i.id == id));
        self.sent.insert(item_id.to_owned(), stamp.to_owned());
    }

    pub fn unmark(&mut self, item_id: &str) {
        self.sent.remove(item_id);
    }

    pub fn begin(&mut self, pane_key: &str) -> bool {
        self.inflight.insert(pane_key.to_owned())
    }

    pub fn end(&mut self, pane_key: &str) {
        self.inflight.remove(pane_key);
    }

    pub fn busy(&self, pane_key: &str) -> bool {
        self.inflight.contains(pane_key)
    }
}

pub struct World<'a> {
    pub items: &'a [InboxItem],
    pub pane: &'a dyn Fn(&str) -> Option<BoardPane>,
    pub status: &'a dyn Fn(&str) -> Option<String>,
}

pub struct Plan {
    pub item_id: String,
    pub stamp: String,
    pub pane_key: String,
    pub bytes: Vec<u8>,
}

pub struct Ask<'a> {
    pub item_id: &'a str,
    pub stamp: &'a str,
    pub text: &'a str,
    pub pane_key: Option<&'a str>,
}

pub fn decide(gate: &TextGate, world: &World<'_>, ask: &Ask<'_>) -> Result<Plan, TextResult> {
    let (item_id, stamp, raw) = (ask.item_id, ask.stamp, ask.text);
    let item = world
        .items
        .iter()
        .find(|i| i.id == item_id)
        .filter(|i| i.stamp == stamp && !gate.is_sent(&i.id, stamp) && ask.pane_key.is_none_or(|k| i.pane_key.as_deref() == Some(k)))
        .ok_or(TextResult::Changed)?;
    let key = item.pane_key.as_deref().filter(|k| !k.is_empty()).ok_or(TextResult::Changed)?;
    let pane = (world.pane)(key).filter(|p| p.running).ok_or(TextResult::Gone)?;
    if !matches!(answer_plan(item, Some(&pane)), Some(InboxAnswerPlan::Text { .. })) {
        return Err(TextResult::Changed);
    }
    if let Some(terminal) = item.terminal_id.as_deref() {
        if (world.status)(terminal).as_deref() != Some(WAITING) {
            return Err(TextResult::Changed);
        }
    }
    let clean = clean_answer_text(raw);
    if clean.is_empty() {
        return Err(TextResult::Empty);
    }
    if gate.busy(key) {
        return Err(TextResult::Busy);
    }
    let mut bytes = clean.into_bytes();
    bytes.push(b'\r');
    Ok(Plan { item_id: item.id.clone(), stamp: item.stamp.clone(), pane_key: key.to_owned(), bytes })
}

pub fn send_with(gate: &std::sync::Mutex<TextGate>, world: &World<'_>, route: &RouteFn<'_>, ask: &Ask<'_>) -> TextResult {
    let plan = {
        let mut g = lock(gate);
        let plan = match decide(&g, world, ask) {
            Ok(p) => p,
            Err(r) => return r,
        };
        g.begin(&plan.pane_key);
        g.mark(&plan.item_id, &plan.stamp, world.items);
        plan
    };
    let sent = route(&plan.pane_key, &plan.bytes);
    let mut g = lock(gate);
    g.end(&plan.pane_key);
    if sent.is_err() {
        g.unmark(&plan.item_id);
        return TextResult::Gone;
    }
    TextResult::Sent
}

fn default_route(core: &Arc<HostCore>, pane_key: &str, bytes: &[u8]) -> Result<(), String> {
    crate::facade::term_hub(core).send_keys(pane_key, bytes)
}

pub fn send_text(core: &Arc<HostCore>, item_id: &str, stamp: &str, raw: &str) -> TextResult {
    send_checked(core, &Ask { item_id, stamp, text: raw, pane_key: None })
}

pub fn send_checked(core: &Arc<HostCore>, ask: &Ask<'_>) -> TextResult {
    let svc = core.services();
    let vm = core.vm();
    let items = vm.inbox();
    let snap = vm.snapshot();
    let pane = |k: &str| vm.inputs().board.pane(k);
    let status = |id: &str| snap.state.terminals.values().find(|t| t.id == id).map(|t| t.status.as_str().to_owned());
    let world = World { items: &items, pane: &pane, status: &status };
    let route_override = svc.key_route();
    let route = |key: &str, bytes: &[u8]| -> Result<(), String> {
        match &route_override {
            Some(r) => r(core, key, bytes),
            None => default_route(core, key, bytes),
        }
    };
    let result = send_with(&svc.text_gate, &world, &route, ask);
    if let Some(msg) = result.refusal(text(&core.locale())) {
        svc.toasts.push(
            core,
            ToastInput { id: Some(REFUSED_TOAST.to_owned()), kind: ToastKind::Info, text: msg.to_owned(), title: None, detail: None, meta: None, art: None, timeout_ms: Some(REFUSED_MS), actions: Vec::new() },
        );
    }
    result
}

pub fn notice_reply(core: &Arc<HostCore>, ev: &NoticeReplyEvent) -> Result<(), String> {
    match send_checked(core, &Ask { item_id: &ev.item_id, stamp: &ev.stamp, text: &ev.text, pane_key: Some(&ev.pane_key) }) {
        TextResult::Sent => Ok(()),
        other => Err(other.as_str().to_owned()),
    }
}

#[cfg(test)]
mod tests;
