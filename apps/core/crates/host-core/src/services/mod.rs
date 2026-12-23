pub mod actions;
pub mod agent_alert;
pub mod app_flags;
pub mod answer;
pub mod auto;
pub mod away;
pub mod badge;
pub mod breaks;
pub mod checkpoints;
pub mod ci;
pub mod facts;
pub mod inbox;
pub mod level_gate;
pub mod notify;
pub mod push;
pub mod resources;
pub mod shell_notice;
pub mod text;
pub mod toast;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use core_vm::share_mode::{ShareMode, StoreWrite, SHARE_KEY};
use serde_json::Value;

use self::badge::{BadgeIn, BadgeState};
use self::facts::{flag, Facts, KEY_BADGE};
use crate::core::HostCore;
use crate::monitor::{HostZone, VmFrame, VmView};
use crate::sync::lock;
use crate::term_hub::BoardPane;

pub const TICK: Duration = Duration::from_secs(15);

pub struct Services {
    core: Weak<HostCore>,
    started: AtomicBool,
    stop: Arc<AtomicBool>,
    share: Mutex<ShareMode>,
    badge: Mutex<BadgeState>,
    breaks: Mutex<breaks::BreakState>,
    push: Mutex<push::PushFeed>,
    gate: Mutex<notify::Gate>,
    pub(crate) recent: Mutex<agent_alert::Recent>,
    pub ci: ci::CiLinks,
    pub(crate) away: Mutex<away::AwayState>,
    cp: Mutex<checkpoints::CpState>,
    pub(crate) text_gate: Mutex<answer::TextGate>,
    keys: Mutex<Option<answer::KeyRoute>>,
    res_gate: Mutex<resources::ResGate>,
    pub toasts: toast::ToastHub,
    guard: Mutex<Option<crate::monitor::ObserveGuard>>,
}

impl HostCore {
    pub fn services(&self) -> Arc<Services> {
        self.services.get_or_init(|| Arc::new(Services::new(self.weak()))).clone()
    }
}

fn now_ms() -> i64 {
    core_prefs::now_ms() as i64
}

impl Services {
    pub fn new(core: Weak<HostCore>) -> Services {
        Services {
            core,
            started: AtomicBool::new(false),
            stop: Arc::new(AtomicBool::new(false)),
            share: Mutex::new(ShareMode::default()),
            badge: Mutex::new(BadgeState::default()),
            breaks: Mutex::new(breaks::BreakState::default()),
            push: Mutex::new(push::PushFeed::default()),
            gate: Mutex::new(notify::Gate::default()),
            recent: Mutex::new(agent_alert::Recent::default()),
            ci: ci::CiLinks::default(),
            away: Mutex::new(away::AwayState::default()),
            cp: Mutex::new(checkpoints::CpState::default()),
            text_gate: Mutex::new(answer::TextGate::default()),
            keys: Mutex::new(None),
            res_gate: Mutex::new(resources::ResGate::default()),
            toasts: toast::ToastHub::default(),
            guard: Mutex::new(None),
        }
    }

    pub fn running(&self) -> bool {
        self.started.load(Ordering::SeqCst)
    }

    pub fn share_on(&self) -> bool {
        lock(&self.share).on()
    }

    pub fn set_share(&self, on: bool) -> bool {
        let write = lock(&self.share).set(on);
        if let (Some(w), Some(core)) = (write, self.core.upgrade()) {
            if let Some(prefs) = core.prefs() {
                let op = match w {
                    StoreWrite::Set(v) => core_prefs::PrefOp::Set { key: SHARE_KEY.to_owned(), value: v.to_owned() },
                    StoreWrite::Remove => core_prefs::PrefOp::Remove { key: SHARE_KEY.to_owned() },
                };
                if let Err(e) = prefs.apply(&[op]) {
                    eprintln!("[host] share mode save: {e:?}");
                }
            }
        }
        on
    }

    pub fn toggle_share(&self) -> bool {
        let next = !self.share_on();
        self.set_share(next)
    }

    pub fn set_notes(&self, raw: &Value) {
        if let Some(core) = self.core.upgrade() {
            inbox::set_notes(&core, raw);
        }
    }

    pub(crate) fn admit(&self, tag: &str, at_ms: i64) -> bool {
        lock(&self.gate).admit(tag, at_ms)
    }

    pub(crate) fn break_step(&self, enabled: bool, day: Option<&str>, now_ms: f64, offset: i32) -> Option<i64> {
        lock(&self.breaks).step(enabled, day, now_ms, offset)
    }

    pub(crate) fn checkpoint_step(&self, seen: &[checkpoints::Seen], now_ms: i64) -> Vec<checkpoints::Take> {
        lock(&self.cp).step(seen, now_ms)
    }

    pub(crate) fn res_gate_step(&self, visible: bool) -> Option<bool> {
        lock(&self.res_gate).step(visible)
    }

    pub fn set_key_route(&self, route: Option<answer::KeyRoute>) {
        *lock(&self.keys) = route;
    }

    pub(crate) fn key_route(&self) -> Option<answer::KeyRoute> {
        lock(&self.keys).clone()
    }

    pub fn away_summary(&self) -> Option<core_vm::derive::away::AwaySummary> {
        lock(&self.away).summary().cloned()
    }

    pub fn away_dismiss(&self) {
        lock(&self.away).dismiss();
    }

    pub(crate) fn push_next(&self, facts: &Facts, panes: &[BoardPane], terminal_of: &dyn Fn(u32) -> Option<String>) -> Option<Value> {
        lock(&self.push).next(facts, panes, terminal_of)
    }

    pub fn start(core: &Arc<HostCore>) {
        let svc = core.services();
        if svc.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let stored = core.prefs().and_then(|p| p.get(SHARE_KEY));
        *lock(&svc.share) = ShareMode::from_stored(stored.as_deref());
        if core.is_native() {
            crate::menu_toast::install(core);
            crate::crash::install(core);
            auto::start_remote(core);
            auto::start_update(core);
            crate::bug_report::nudge::start(core);
            crate::adopt::install(core);
        }
        svc.toasts.on_action(Some(actions::sink()));
        let vm = core.vm();
        *lock(&svc.guard) = Some(vm.observe(VmView::Inbox));
        let weak = Arc::downgrade(core);
        vm.add_tap(Arc::new(move |frame: &VmFrame| {
            if let Some(core) = weak.upgrade() {
                core.services().on_frame(&core, frame);
            }
        }));
        let stop = svc.stop.clone();
        let weak = Arc::downgrade(core);
        let ticker = std::thread::Builder::new().name("services-tick".into()).spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                std::thread::sleep(TICK);
                let Some(core) = weak.upgrade() else { return };
                if stop.load(Ordering::SeqCst) {
                    return;
                }
                breaks::run(&core, now_ms());
                if core.is_native() {
                    away::poll(&core, now_ms());
                    resources::poll(&core);
                }
            }
        });
        if let Err(e) = ticker {
            eprintln!("[host] services ticker: {e}");
        }
        let stop = svc.stop.clone();
        core.before_stop(move || stop.store(true, Ordering::SeqCst));
    }

    pub fn on_frame(&self, core: &Arc<HostCore>, frame: &VmFrame) {
        let vm = core.vm();
        let facts = Facts::read(core, &frame.snapshot, vm.inbox());
        if !facts.has_data {
            return;
        }
        let now = now_ms();
        self.apply(core, &facts, now);
        if core.is_native() {
            agent_alert::withdraw_told(core, &self.recent, &frame.snapshot.state, now);
            away::sync(core, &frame.snapshot, now);
            checkpoints::on_snapshot(core, &frame.snapshot, now);
        }
    }

    pub fn apply(&self, core: &Arc<HostCore>, facts: &Facts, now: i64) {
        let offset = HostZone::local().0(now);
        let ui = core.ui();
        let quiet = facts.is_quiet(now, offset);
        let step = lock(&self.badge).step(&BadgeIn { items: &facts.items, enabled: flag(core, KEY_BADGE, true), focused: ui.window_focused(), quiet });
        if let Some((count, flash)) = step {
            ui.badge(count, flash);
        }
        if core.tray_waiting.set(&badge::tray_raw(facts)) {
            ui.tray_refresh();
        }
        if core.is_native() {
            let vm = core.vm();
            let panes = vm.inputs().board.panes();
            let payload = inbox::menu_payload(inbox::menu_enabled(core, facts, now, offset), text::text(&core.locale()), facts, &panes, &|pid| vm.terminal_of_pid(pid));
            crate::menu_toast::sync(core, &payload);
            push::publish(core, facts);
        }
    }
}

#[cfg(test)]
mod tests;
