use std::sync::Arc;

use core_vm::notify::breaks::{break_anchor, break_slot, BREAK_MINUTES};
use core_vm::toasts::{ToastAction, ToastInput, ToastKind};

use super::facts::{flag, KEY_BREAK, KEY_NOTIFY};
use super::notify::mask_for_share;
use super::text::text;
use crate::core::HostCore;
use crate::monitor::HostZone;
use crate::toast::tag_of;
use crate::ui::Notice;

pub const TOAST_ID: &str = "break";
pub const ACTION_DONE: &str = "break-done";
pub const ACTION_OFF: &str = "break-off";

#[derive(Default)]
pub struct BreakState {
    seen: Option<(f64, f64)>,
}

impl BreakState {
    pub fn step(&mut self, enabled: bool, day_started_at: Option<&str>, now_ms: f64, offset_min: i32) -> Option<i64> {
        if !enabled {
            self.seen = None;
            return None;
        }
        let anchor = break_anchor(day_started_at, now_ms, offset_min)?;
        let slot = break_slot(anchor, now_ms);
        match self.seen {
            Some((a, s)) if a == anchor => {
                if slot <= s {
                    return None;
                }
                self.seen = Some((anchor, slot));
                Some(((now_ms - anchor) / 60_000.0).round() as i64)
            }
            _ => {
                self.seen = Some((anchor, slot));
                None
            }
        }
    }
}

pub fn run_with(core: &Arc<HostCore>, day_started_at: Option<&str>, now_ms: i64, offset_min: i32) -> bool {
    let svc = core.services();
    let enabled = flag(core, KEY_BREAK, true);
    let Some(minutes) = svc.break_step(enabled, day_started_at, now_ms as f64, offset_min) else { return false };
    let t = text(&core.locale());
    let body = t.break_body.replace("{n}", &(BREAK_MINUTES as i64).to_string());
    svc.toasts.push(
        core,
        ToastInput {
            id: Some(TOAST_ID.to_owned()),
            kind: ToastKind::Break,
            text: t.break_title.to_owned(),
            title: None,
            detail: Some(body.clone()),
            meta: Some(minutes.to_string()),
            art: None,
            timeout_ms: Some(0),
            actions: vec![
                ToastAction { id: ACTION_DONE.to_owned(), label: t.break_done.to_owned(), primary: true },
                ToastAction { id: ACTION_OFF.to_owned(), label: t.break_off.to_owned(), primary: false },
            ],
        },
    );
    let ui = core.ui();
    if flag(core, KEY_NOTIFY, true) && !ui.window_focused() {
        let mut n = Notice::plain(t.break_title, &body);
        n.tag = Some(tag_of("break"));
        if svc.share_on() {
            mask_for_share(t, &mut n);
        }
        ui.notify(&n);
    }
    true
}

pub fn run(core: &Arc<HostCore>, now_ms: i64) -> bool {
    let day = core.vm().snapshot().state.extras.day_started_at.clone();
    run_with(core, day.as_deref(), now_ms, HostZone::local().0(now_ms))
}

#[cfg(test)]
mod tests;
