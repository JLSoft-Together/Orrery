use core_prefs::PrefOp;
use core_store::persist::localtime::{parse_iso, Zone};
use core_vm::state::MonitorState;

use super::facts::{flag, KEY_NOTIFY};
use crate::core::HostCore;

pub const KINDS: [(&str, &str); 4] = [("stuck", KEY_STUCK), ("loop", KEY_LOOP), ("context", KEY_CONTEXT), ("limit", KEY_LIMIT)];
pub const KEY_STUCK: &str = "ccm.notify.stuck";
pub const KEY_LOOP: &str = "ccm.notify.loop";
pub const KEY_CONTEXT: &str = "ccm.notify.context";
pub const KEY_LIMIT: &str = "ccm.notify.limit";
pub const KEY_LIMIT_SEEN: &str = "ccm.notify.limitSeen";
const SAME_WINDOW_MS: i64 = 30 * 60_000;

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

pub fn allowed(core: &HostCore, kind: &str, terminal_id: Option<&str>, now_ms: i64) -> bool {
    let Some((_, key)) = KINDS.iter().find(|(k, _)| *k == kind) else { return false };
    if !flag(core, KEY_NOTIFY, true) || !flag(core, key, true) || core.ui().window_focused() {
        return false;
    }
    match terminal_id {
        Some(id) => !snoozed(&core.vm().snapshot().state, id, now_ms) && super::level_gate::terminal_allowed(core, id, "error"),
        None => limit_is_new(core),
    }
}

#[cfg(test)]
mod tests;
