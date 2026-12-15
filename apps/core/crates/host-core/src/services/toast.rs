use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use core_vm::toasts::{DismissReason, TimerOp, ToastInput, ToastOut, ToastQueue};
use serde_json::json;

use crate::core::HostCore;
use crate::sync::lock;
use crate::ui::Target;

pub const EVENT: &str = "ccm:toasts";

pub type ActionSink = Arc<dyn Fn(&HostCore, &str, &str) + Send + Sync>;

#[derive(Default)]
pub struct ToastHub {
    queue: Mutex<ToastQueue>,
    timers: Mutex<HashMap<String, u64>>,
    seq: Mutex<u64>,
    sink: Mutex<Option<ActionSink>>,
}

impl ToastHub {
    pub fn dismiss_close(&self, core: &Arc<HostCore>, id: &str) {
        self.dismiss(core, id, DismissReason::Close);
    }

    pub fn on_action(&self, sink: Option<ActionSink>) {
        *lock(&self.sink) = sink;
    }

    pub fn visible_json(&self) -> serde_json::Value {
        let q = lock(&self.queue);
        json!({ "toasts": q.visible() })
    }

    pub fn len(&self) -> usize {
        lock(&self.queue).list().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn push(&self, core: &Arc<HostCore>, input: ToastInput) -> String {
        let (id, out) = lock(&self.queue).push(input);
        self.settle(core, out);
        id
    }

    pub fn dismiss(&self, core: &Arc<HostCore>, id: &str, reason: DismissReason) {
        let out = lock(&self.queue).dismiss(id, reason);
        self.settle(core, out);
    }

    pub fn fire(&self, core: &Arc<HostCore>, id: &str) {
        let out = lock(&self.queue).fire(id);
        self.settle(core, out);
    }

    pub fn remove(&self, core: &Arc<HostCore>, id: &str) {
        let out = lock(&self.queue).remove(id);
        self.settle(core, out);
    }

    pub fn hold(&self, core: &Arc<HostCore>, id: &str, on: bool) {
        let out = lock(&self.queue).hold(id, on);
        self.settle(core, out);
    }

    pub fn dismiss_top(&self, core: &Arc<HostCore>, reason: DismissReason) {
        let out = lock(&self.queue).dismiss_top(reason);
        if let Some(out) = out {
            self.settle(core, out);
        }
    }

    pub fn act(&self, core: &Arc<HostCore>, toast_id: &str, action_id: &str) {
        let known = lock(&self.queue).list().iter().any(|t| t.id == toast_id && t.input.actions.iter().any(|a| a.id == action_id));
        if !known {
            return;
        }
        if super::ci::on_act(core, toast_id, action_id) || crate::bug_report::nudge::on_act(core, toast_id, action_id) {
            return;
        }
        let sink = lock(&self.sink).clone();
        if let Some(sink) = sink {
            sink(core, toast_id, action_id);
        }
    }

    fn settle(&self, core: &Arc<HostCore>, out: ToastOut) {
        for op in out.ops {
            match op {
                TimerOp::Clear { id } => {
                    lock(&self.timers).remove(&id);
                }
                TimerOp::Arm { id, ms } => self.arm(core, id, ms),
            }
        }
        core.ui().emit(Target::Main, EVENT, self.visible_json());
    }

    fn arm(&self, core: &Arc<HostCore>, id: String, ms: u64) {
        let gen = {
            let mut seq = lock(&self.seq);
            *seq += 1;
            *seq
        };
        lock(&self.timers).insert(id.clone(), gen);
        let weak: Weak<HostCore> = Arc::downgrade(core);
        let spawned = std::thread::Builder::new().name("toast-timer".into()).spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            let Some(core) = weak.upgrade() else { return };
            let hub = &core.services().toasts;
            if lock(&hub.timers).get(&id) != Some(&gen) {
                return;
            }
            lock(&hub.timers).remove(&id);
            hub.fire(&core, &id);
        });
        if let Err(e) = spawned {
            eprintln!("[host] toast timer: {e}");
        }
    }
}

pub fn bug_report_input(core: &HostCore) -> ToastInput {
    use core_vm::toasts::{ToastAction, ToastKind};
    let t = super::text::text(&core.locale());
    ToastInput {
        id: Some(crate::bug_report::nudge::TOAST_ID.to_owned()),
        kind: ToastKind::Warning,
        text: t.bug_crash.to_owned(),
        title: Some(t.bug_title.to_owned()),
        detail: None,
        meta: None,
        art: None,
        timeout_ms: Some(12_000),
        actions: vec![ToastAction { id: crate::bug_report::nudge::ACTION_OPEN.to_owned(), label: t.bug_open.to_owned(), primary: true }],
    }
}

#[cfg(test)]
mod tests;
