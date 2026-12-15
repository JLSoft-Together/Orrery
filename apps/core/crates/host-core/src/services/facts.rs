use std::sync::Arc;

use core_store::extra::QuietHours;
use core_vm::derive::inbox::InboxItem;
use core_vm::frame::VmSnapshot;
use core_vm::notify::level::{parse_levels, LevelMap};

use crate::core::HostCore;

pub const KEY_LEVELS: &str = "ccm.notify.projects";
pub const KEY_NOTIFY: &str = "ccm.notify";
pub const KEY_BADGE: &str = "ccm.taskbarBadge";
pub const KEY_BREAK: &str = "ccm.breakReminder";
pub const KEY_MENU_TOAST: &str = "ccm.menuToast";
pub const KEY_CLICK_MENU: &str = "ccm.clickMenu";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Term {
    pub id: String,
    pub cwd: Option<String>,
    pub provider: Option<String>,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub has_data: bool,
    pub items: Arc<Vec<InboxItem>>,
    pub terminals: Vec<Term>,
    pub quiet: Option<QuietHours>,
    pub waiting_covered: bool,
    pub day_started_at: Option<String>,
    pub levels: LevelMap,
}

pub fn flag(core: &HostCore, key: &str, default: bool) -> bool {
    match core.prefs().and_then(|p| p.get(key)) {
        Some(v) => v != "0",
        None => default,
    }
}

pub fn in_quiet(quiet: &QuietHours, now_ms: i64, offset_min: i32) -> bool {
    if !quiet.enabled || quiet.from == quiet.to {
        return false;
    }
    let minutes = |hm: &str| -> i64 {
        let mut parts = hm.split(':').map(|p| p.parse::<i64>().unwrap_or(0));
        parts.next().unwrap_or(0) * 60 + parts.next().unwrap_or(0)
    };
    let local = (now_ms + i64::from(offset_min) * 60_000).rem_euclid(86_400_000) / 60_000;
    let (from, to) = (minutes(&quiet.from), minutes(&quiet.to));
    if from < to {
        local >= from && local < to
    } else {
        local >= from || local < to
    }
}

impl Facts {
    pub fn read(core: &HostCore, snap: &VmSnapshot, items: Arc<Vec<InboxItem>>) -> Facts {
        let st = &snap.state;
        let terminals = st
            .terminals
            .values()
            .map(|t| Term { id: t.id.clone(), cwd: t.cwd.clone(), provider: t.provider.map(|p| p.as_str().to_owned()), status: t.status.as_str().to_owned() })
            .collect();
        let notify = st.extras.notify.as_ref();
        let waiting_covered = notify.is_some_and(|n| n.toast.as_str() == "on" && n.kinds.get("waiting").copied().unwrap_or(true));
        Facts {
            has_data: st.has_data,
            items,
            terminals,
            quiet: notify.map(|n| n.quiet.clone()),
            waiting_covered,
            day_started_at: st.extras.day_started_at.clone(),
            levels: parse_levels(core.prefs().and_then(|p| p.get(KEY_LEVELS)).as_deref()),
        }
    }

    pub fn is_quiet(&self, now_ms: i64, offset_min: i32) -> bool {
        self.quiet.as_ref().is_some_and(|q| in_quiet(q, now_ms, offset_min))
    }

    pub fn term(&self, id: &str) -> Option<&Term> {
        self.terminals.iter().find(|t| t.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet(from: &str, to: &str) -> QuietHours {
        QuietHours { enabled: true, from: from.into(), to: to.into() }
    }

    #[test]
    fn quiet_hours_wrap_midnight_and_follow_the_zone() {
        let q = quiet("22:00", "07:00");
        let at = |h: i64, m: i64| (h * 60 + m) * 60_000;
        assert!(in_quiet(&q, at(23, 0), 0));
        assert!(in_quiet(&q, at(6, 59), 0));
        assert!(!in_quiet(&q, at(7, 0), 0));
        assert!(!in_quiet(&q, at(12, 0), 0));
        assert!(in_quiet(&q, at(16, 30), 420));
        assert!(!in_quiet(&quiet("08:00", "08:00"), at(8, 0), 0));
        let off = QuietHours { enabled: false, ..q };
        assert!(!in_quiet(&off, at(23, 0), 0));
        assert!(in_quiet(&quiet("09:00", "17:00"), at(9, 0), 0));
        assert!(!in_quiet(&quiet("09:00", "17:00"), at(17, 0), 0));
    }
}
