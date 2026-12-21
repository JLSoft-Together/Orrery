use std::collections::BTreeSet;

use core_vm::derive::counts::{tray_counts, tray_payload, TrayCountTerminal, TrayItem, TrayTerminal};
use core_vm::derive::inbox::InboxItem;
use core_vm::notify::badge::{has_fresh, need_ids, should_flash, FlashInput};
use core_vm::notify::level::{level_for, NotifyLevel};
use serde_json::{json, Value};
use std::collections::BTreeMap;

use super::facts::Facts;

#[derive(Default)]
pub struct BadgeState {
    prev: BTreeSet<String>,
    primed: bool,
    sent: Option<u32>,
}

pub struct BadgeIn<'a> {
    pub items: &'a [InboxItem],
    pub enabled: bool,
    pub focused: bool,
    pub quiet: bool,
}

impl BadgeState {
    pub fn step(&mut self, i: &BadgeIn) -> Option<(u32, bool)> {
        if !i.enabled {
            self.prev.clear();
            self.primed = false;
            return self.send(0, false);
        }
        let ids = need_ids(i.items.iter().map(|x| (x.id.as_str(), x.reason)));
        let fresh = self.primed && has_fresh(&self.prev, &ids);
        self.prev = ids.iter().map(|s| (*s).to_owned()).collect();
        self.primed = true;
        let flash = should_flash(FlashInput { enabled: true, fresh, focused: i.focused, quiet: i.quiet });
        self.send(ids.len() as u32, flash)
    }

    fn send(&mut self, count: u32, flash: bool) -> Option<(u32, bool)> {
        if self.sent == Some(count) && !flash {
            return None;
        }
        self.sent = Some(count);
        Some((count, flash))
    }
}

pub fn tray_raw(facts: &Facts) -> Value {
    let allows = |cwd: Option<&str>| level_for(&facts.levels, cwd.map(super::level_gate::canon).as_deref()) != NotifyLevel::Off;
    let items: Vec<TrayItem> = facts.items.iter().map(|i| TrayItem { reason: i.reason, terminal_id: i.terminal_id.clone(), question: i.question.clone() }).collect();
    let by_id: BTreeMap<String, TrayTerminal> =
        facts.terminals.iter().map(|t| (t.id.clone(), TrayTerminal { provider: t.provider.clone(), cwd: t.cwd.clone(), title: None })).collect();
    let live: Vec<TrayCountTerminal> = facts.terminals.iter().map(|t| TrayCountTerminal { status: Some(t.status.clone()), cwd: t.cwd.clone() }).collect();
    let payload = tray_payload(&items, &by_id, &allows);
    let counts = tray_counts(&live, &allows);
    let mut out = serde_json::to_value(&payload).unwrap_or_else(|_| json!({}));
    if let (Some(o), Ok(Value::Object(c))) = (out.as_object_mut(), serde_json::to_value(counts)) {
        o.extend(c);
    }
    out
}

#[cfg(test)]
pub(crate) mod tests;
