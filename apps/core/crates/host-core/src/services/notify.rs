use std::collections::HashMap;

use core_vm::derive::inbox::InboxItem;
use core_vm::derive::inbox_answer::InboxAnswerPlan;
use core_vm::notify::level::{level_allows, level_for};
use serde_json::Value;

use super::agent_alert::{self, Alert};
use super::facts::{flag, Facts, KEY_NOTIFY};
use super::text::{text, Text};
use crate::core::HostCore;
use crate::monitor::idle_item;
use crate::sync::lock;
use crate::term_hub::{wall_ms, BoardPane, ScreenAsk};
use crate::toast::{notice_of, parse_full, tag_of, IdleTurn, Toast};
use crate::ui::{Notice, NoticeReply};

pub const THROTTLE_MS: i64 = 30_000;
const GATE_MAX: usize = 200;

#[derive(Default)]
pub struct Gate {
    last: HashMap<String, i64>,
}

impl Gate {
    pub fn admit(&mut self, tag: &str, at_ms: i64) -> bool {
        if at_ms - self.last.get(tag).copied().unwrap_or(i64::MIN / 2) < THROTTLE_MS {
            return false;
        }
        self.last.insert(tag.to_owned(), at_ms);
        if self.last.len() > GATE_MAX {
            self.last.retain(|_, v| at_ms - *v < THROTTLE_MS);
        }
        true
    }
}

pub struct Raise<'a> {
    pub kind: &'a str,
    pub key: &'a str,
    pub cwd: Option<&'a str>,
    pub title: &'a str,
    pub body: &'a str,
}

pub fn mask_for_share(t: &Text, n: &mut Notice) {
    n.title = t.hidden_toast.to_owned();
    n.body.clear();
    n.actions.clear();
    n.reply = None;
}

pub fn reply_in(items: &[InboxItem], plan_of: &dyn Fn(&str) -> Option<InboxAnswerPlan>, tag: &str, t: &Text) -> Option<NoticeReply> {
    let item = items.iter().find(|i| i.terminal_id.as_deref().is_some_and(|id| tag_of(&format!("waiting:{id}")) == tag))?;
    let InboxAnswerPlan::Text { stamp } = plan_of(&item.id)? else { return None };
    Some(NoticeReply { pane_key: item.pane_key.clone()?, item_id: item.id.clone(), stamp, placeholder: t.reply_placeholder.to_owned(), send_label: t.reply_send.to_owned() })
}

pub fn idle_reply(turn: &IdleTurn, pane: Option<BoardPane>, t: &Text) -> Option<NoticeReply> {
    let pane = pane.filter(|p| p.running && p.menu.is_none() && matches!(p.screen, ScreenAsk::Unread | ScreenAsk::Clear))?;
    let item = idle_item(&turn.terminal_id, &turn.since, &pane.id);
    Some(NoticeReply { pane_key: pane.id, item_id: item.id, stamp: item.stamp, placeholder: t.reply_next.to_owned(), send_label: t.reply_send.to_owned() })
}

pub fn notice_for(core: &HostCore, toast: &Toast) -> Notice {
    let t = text(&core.locale());
    let mut n = notice_of(toast);
    if core.services().share_on() {
        mask_for_share(t, &mut n);
    } else if core.is_native() {
        let vm = core.vm();
        n.reply = match &toast.idle {
            Some(turn) => idle_reply(turn, vm.pane_of(&turn.terminal_id).and_then(|k| vm.inputs().board.pane_now(&k, wall_ms())), t),
            None => reply_in(&vm.inbox(), &|id| vm.answer_plan(id), &toast.tag, t),
        };
    }
    n
}

pub fn deliver(core: &HostCore, msg: &Value) {
    if !cfg!(windows) && !core.is_native() {
        crate::attention::handle(core, msg);
        return;
    }
    match msg.get("type").and_then(Value::as_str) {
        Some("toast.hide") => {
            if let Some(tag) = msg.get("tag").and_then(Value::as_str).filter(|t| !t.is_empty() && t.len() <= 200) {
                core.ui().withdraw(tag);
            }
        }
        Some("toast.show") => {
            let Some(t) = parse_full(msg) else { return };
            if let Some(alert) = Alert::read(msg) {
                let now = wall_ms() as i64;
                if agent_alert::allowed(core, &alert, now) {
                    lock(&core.services().recent).add(&alert, &t.tag, now);
                    core.ui().notify(&Notice { dismiss: None, silent: true, ..notice_for(core, &t) });
                }
                return;
            }
            let test = t.tag == tag_of("test");
            if super::level_gate::toast_allowed(core, &t) {
                core.ui().notify(&notice_for(core, &t));
            }
            if !cfg!(windows) {
                crate::attention::handle(core, msg);
            }
            if test {
                crate::toast::refresh_health(core);
            }
        }
        _ => {}
    }
}

pub fn raise(core: &HostCore, facts: &Facts, now_ms: i64, offset_min: i32, r: &Raise) -> bool {
    let svc = core.services();
    if !flag(core, KEY_NOTIFY, true) || facts.is_quiet(now_ms, offset_min) {
        return false;
    }
    if !level_allows(level_for(&facts.levels, r.cwd.map(super::level_gate::canon).as_deref()), r.kind) {
        return false;
    }
    if !svc.admit(&format!("{}|{}", r.key, r.kind), now_ms) {
        return false;
    }
    if core.ui().window_focused() {
        return false;
    }
    let mut n = Notice::plain(r.title, r.body);
    n.tag = Some(tag_of(&format!("{}|{}", r.key, r.kind)));
    if svc.share_on() {
        mask_for_share(text(&core.locale()), &mut n);
    }
    core.ui().notify(&n);
    true
}

#[cfg(test)]
mod tests;
