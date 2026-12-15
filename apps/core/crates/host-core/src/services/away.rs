use std::sync::Arc;

use core_store::model::ActivityEvent;
use core_vm::derive::away::{AwaySummary, AwayTerminal, AwayTracker, BackInput};
use core_vm::frame::VmSnapshot;

use crate::core::HostCore;
use crate::sync::lock;
use crate::ui::Target;

pub const EVENT: &str = "ccm:away";

#[derive(Default)]
pub struct AwayState {
    tracker: AwayTracker,
    summary: Option<AwaySummary>,
}

pub struct Inputs<'a> {
    pub now_ms: f64,
    pub focused: bool,
    pub terminals: &'a [AwayTerminal],
    pub limit_pct: Option<f64>,
}

impl AwayState {
    pub fn summary(&self) -> Option<&AwaySummary> {
        self.summary.as_ref()
    }

    pub fn dismiss(&mut self) {
        self.summary = None;
    }

    pub fn away(&self) -> bool {
        self.tracker.away_since().is_some()
    }

    pub fn step(&mut self, input: &Inputs<'_>, loops: impl FnOnce() -> Vec<String>, activity: impl FnOnce() -> Vec<ActivityEvent>) -> Option<AwaySummary> {
        for t in input.terminals {
            self.tracker.note_status(&t.id, &t.status);
        }
        if !input.focused {
            self.tracker.leave(input.now_ms, input.limit_pct);
            return None;
        }
        if !self.away() {
            return None;
        }
        let (loops, activity) = (loops(), activity());
        let back = BackInput { now: input.now_ms, still_away: false, terminals: input.terminals, loops: &loops, limit_pct: input.limit_pct, activity: &activity };
        let next = self.tracker.back(&back);
        self.summary = next.clone();
        next
    }
}

pub fn terminals_of(snap: &VmSnapshot) -> Vec<AwayTerminal> {
    snap.state
        .terminals
        .values()
        .map(|t| AwayTerminal { id: t.id.clone(), status: t.status.as_str().to_owned(), status_since: t.status_since.clone(), live: t.status.as_str() != "stale" })
        .collect()
}

pub fn limit_pct(snap: &VmSnapshot) -> Option<f64> {
    snap.state.extras.limits.as_ref()?.five_hour.as_ref().map(|w| w.used_pct.0)
}

pub fn sync(core: &Arc<HostCore>, snap: &VmSnapshot, now_ms: i64) -> Option<AwaySummary> {
    let svc = core.services();
    let terminals = terminals_of(snap);
    let input = Inputs { now_ms: now_ms as f64, focused: core.ui().window_focused(), terminals: &terminals, limit_pct: limit_pct(snap) };
    let vm = core.vm();
    let loops = || {
        let mut ids: Vec<String> = lock(&vm.inputs().inbox).loops.keys().cloned().collect();
        ids.sort();
        ids
    };
    let activity = || snap.state.activity.items().iter().map(|e| (**e).clone()).collect();
    let next = lock(&svc.away).step(&input, loops, activity);
    if let Some(summary) = &next {
        if let Ok(v) = serde_json::to_value(summary) {
            core.ui().emit(Target::Main, EVENT, v);
        }
    }
    next
}

pub fn poll(core: &Arc<HostCore>, now_ms: i64) -> Option<AwaySummary> {
    let snap = core.vm().snapshot();
    snap.state.has_data.then(|| sync(core, &snap, now_ms)).flatten()
}

#[cfg(test)]
mod tests;
