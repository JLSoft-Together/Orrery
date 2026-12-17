use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use core_vm::derive::inbox::InboxReason;
use core_vm::derive::inbox_answer::{clean_answer_text, InboxAnswerPlan};
use core_vm::toasts::{ToastInput, ToastKind};

use super::text::{text, Text};
use crate::core::HostCore;
use crate::monitor::{answer_plan, is_idle_item, InboxItem};
use crate::sync::lock;
use crate::term_hub::{is_clear, wall_ms, BoardPane, KeysError, KeysGuard, KeysRoute, ScreenAsk, Typed, Typist, KEYS_READY_MAX};
use crate::ui::NoticeReplyEvent;

pub const REFUSED_TOAST: &str = "reply-refused";
pub const REPLY_TEXT_MAX: usize = 2_000;
pub const SETTLE_STEP: Duration = Duration::from_millis(50);
const REFUSED_MS: u64 = 6_000;
const WAITING: &str = "waiting";
const IDLE: &str = "idle";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextResult {
    Sent,
    Changed,
    Gone,
    Busy,
    Empty,
    TooLong,
    Draft,
    TextOnly,
    Failed,
}

impl TextResult {
    pub fn as_str(self) -> &'static str {
        match self {
            TextResult::Sent => "sent",
            TextResult::Changed => "changed",
            TextResult::Gone => "gone",
            TextResult::Busy => "busy",
            TextResult::Empty => "empty",
            TextResult::TooLong => "too-long",
            TextResult::Draft => "draft",
            TextResult::TextOnly => "text-only",
            TextResult::Failed => "failed",
        }
    }

    pub fn refusal(self, t: &Text) -> Option<&'static str> {
        match self {
            TextResult::Sent => None,
            TextResult::Changed => Some(t.reply_changed),
            TextResult::Gone => Some(t.reply_gone),
            TextResult::Busy => Some(t.reply_busy),
            TextResult::Empty => Some(t.reply_empty),
            TextResult::TooLong => Some(t.reply_too_long),
            TextResult::Draft => Some(t.reply_draft),
            TextResult::TextOnly => Some(t.reply_text_only),
            TextResult::Failed => Some(t.reply_failed),
        }
    }
}

pub type KeyRoute = Arc<dyn Fn(&Arc<HostCore>, &str, &[u8], KeysGuard<'_>) -> Result<(), KeysError> + Send + Sync>;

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
    pub items: &'a dyn Fn() -> Arc<Vec<InboxItem>>,
    pub pane: &'a dyn Fn(&str) -> Option<BoardPane>,
    pub typed: &'a dyn Fn(&str, &str) -> bool,
    pub status: &'a dyn Fn(&str) -> Option<String>,
}

pub struct Plan {
    pub item_id: String,
    pub stamp: String,
    pub pane_key: String,
    pub text: String,
}

pub struct Ask<'a> {
    pub item_id: &'a str,
    pub stamp: &'a str,
    pub text: &'a str,
    pub pane_key: Option<&'a str>,
}

pub fn clean_reply_text(raw: &str) -> Result<String, TextResult> {
    let mut line = String::with_capacity(raw.len());
    let mut run = false;
    for c in raw.chars() {
        let breaks = c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
        if !breaks {
            line.push(c);
        } else if !run {
            line.push(' ');
        }
        run = breaks;
    }
    let line = line.trim();
    if line.is_empty() {
        return Err(TextResult::Empty);
    }
    if line.chars().count() > REPLY_TEXT_MAX {
        return Err(TextResult::TooLong);
    }
    Ok(line.to_owned())
}

fn text_for(ask: &Ask<'_>) -> Result<String, TextResult> {
    if ask.pane_key.is_some() {
        return clean_reply_text(ask.text);
    }
    let clean = clean_answer_text(ask.text);
    if clean.is_empty() { Err(TextResult::Empty) } else { Ok(clean) }
}

fn locate(world: &World<'_>, ask: &Ask<'_>) -> Result<(InboxItem, BoardPane), TextResult> {
    let item = (world.items)()
        .iter()
        .find(|i| i.id == ask.item_id && i.stamp == ask.stamp)
        .filter(|i| ask.pane_key.is_none_or(|k| i.pane_key.as_deref() == Some(k)))
        .cloned()
        .ok_or(TextResult::Changed)?;
    let key = item.pane_key.clone().filter(|k| !k.is_empty()).ok_or(TextResult::Changed)?;
    let pane = (world.pane)(&key).filter(|p| p.running).ok_or(TextResult::Gone)?;
    let status = item.terminal_id.as_deref().and_then(world.status);
    let idle = is_idle_item(&item);
    let want = if idle { IDLE } else { WAITING };
    let allowed = if idle { ask.pane_key.is_some() } else { item.reason == InboxReason::Question };
    if !allowed || status.as_deref() != Some(want) {
        return Err(TextResult::Changed);
    }
    Ok((item, pane))
}

fn check(world: &World<'_>, ask: &Ask<'_>) -> Result<(), TextResult> {
    let (item, pane) = locate(world, ask)?;
    match answer_plan(&item, Some(&pane)) {
        Some(InboxAnswerPlan::Text { .. }) => Ok(()),
        _ if is_idle_item(&item) && is_clear(Some(&pane)) && pane.menu.is_none() => Ok(()),
        _ if pane.screen == ScreenAsk::Draft => Err(TextResult::Draft),
        _ => Err(TextResult::Changed),
    }
}

fn settle(world: &World<'_>, pause: &dyn Fn(Duration), key: &str, done: &dyn Fn(&BoardPane) -> bool) {
    let mut waited = Duration::ZERO;
    while waited < KEYS_READY_MAX && (world.pane)(key).is_some_and(|p| p.running && !done(&p)) {
        pause(SETTLE_STEP);
        waited += SETTLE_STEP;
    }
}

pub fn decide(gate: &TextGate, world: &World<'_>, ask: &Ask<'_>) -> Result<Plan, TextResult> {
    if gate.is_sent(ask.item_id, ask.stamp) {
        return Err(TextResult::Changed);
    }
    let (item, pane) = locate(world, ask)?;
    let text = text_for(ask)?;
    if gate.busy(&pane.id) {
        return Err(TextResult::Busy);
    }
    Ok(Plan { item_id: item.id, stamp: item.stamp, pane_key: pane.id, text })
}

struct Hold<'a> {
    gate: &'a Mutex<TextGate>,
    plan: &'a Plan,
    answered: bool,
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        let mut g = lock(self.gate);
        g.end(&self.plan.pane_key);
        if !self.answered {
            g.unmark(&self.plan.item_id);
        }
    }
}

pub fn send_with(gate: &Mutex<TextGate>, world: &World<'_>, route: &KeysRoute<'_>, pause: &dyn Fn(Duration), ask: &Ask<'_>) -> TextResult {
    let live = (world.items)();
    let plan = {
        let mut g = lock(gate);
        let plan = match decide(&g, world, ask) {
            Ok(p) => p,
            Err(r) => return r,
        };
        g.begin(&plan.pane_key);
        g.mark(&plan.item_id, &plan.stamp, &live);
        plan
    };
    let mut hold = Hold { gate, plan: &plan, answered: true };
    let key = plan.pane_key.as_str();
    let why = Cell::new(TextResult::Changed);
    let ready = || {
        settle(world, pause, key, &|p| p.screen != ScreenAsk::Unread);
        check(world, ask).map_err(|e| why.set(e)).is_ok()
    };
    let typed = || {
        settle(world, pause, key, &|p| p.screen == ScreenAsk::Menu || (world.typed)(key, &plan.text));
        locate(world, ask).is_ok() && (world.typed)(key, &plan.text)
    };
    let result = match (Typist { route, pause }).submit(key, &plan.text, &ready, &typed) {
        Typed::Sent => TextResult::Sent,
        Typed::TextOnly => TextResult::TextOnly,
        Typed::Held => why.get(),
        Typed::Gone => TextResult::Gone,
        Typed::Failed => TextResult::Failed,
    };
    hold.answered = matches!(result, TextResult::Sent | TextResult::TextOnly);
    result
}

fn default_route(core: &Arc<HostCore>, pane_key: &str, bytes: &[u8], guard: KeysGuard<'_>) -> Result<(), KeysError> {
    crate::facade::term_hub(core).send_keys_when(pane_key, bytes, guard)
}

pub fn send_text(core: &Arc<HostCore>, item_id: &str, stamp: &str, raw: &str) -> TextResult {
    send_checked(core, &Ask { item_id, stamp, text: raw, pane_key: None })
}

pub fn send_checked(core: &Arc<HostCore>, ask: &Ask<'_>) -> TextResult {
    let svc = core.services();
    let vm = core.vm();
    let items = || {
        let mut all = vm.inbox().as_ref().clone();
        all.extend(vm.idle_items());
        Arc::new(all)
    };
    let pane = |k: &str| vm.inputs().board.pane_now(k, wall_ms());
    let typed = |k: &str, text: &str| vm.inputs().board.typed_now(k, text, wall_ms());
    let status = |id: &str| vm.turn_of(id).map(|(s, _)| s.as_str().to_owned());
    let world = World { items: &items, pane: &pane, typed: &typed, status: &status };
    let route_override = svc.key_route();
    let route: &KeysRoute<'_> = &|key, bytes, guard| match &route_override {
        Some(r) => r(core, key, bytes, guard),
        None => default_route(core, key, bytes, guard),
    };
    let result = send_with(&svc.text_gate, &world, route, &std::thread::sleep, ask);
    if let Some(msg) = result.refusal(text(&core.locale())).filter(|_| ask.pane_key.is_none()) {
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
