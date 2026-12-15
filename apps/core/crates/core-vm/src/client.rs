mod flush;
mod seq;
mod urgent;

use std::sync::Arc;

use core_store::{MonitorEvent, ServerMessage};

pub use flush::{
    FlushPolicy, BATCH_FALLBACK_MS, FRAME_MS, HEAVY_ENTER_BURST, HEAVY_ENTER_RATE, HEAVY_ENTER_WINDOW_MS, HEAVY_EXIT_RATE, HEAVY_FLUSH_MS, HIDDEN_FLUSH_MS,
    RATE_WINDOW_MS,
};
pub use seq::{Accept, SeqGate};
pub use urgent::is_urgent;

pub use crate::state::Focus;
use crate::frame::Changes;
use crate::state::MonitorState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Received {
    Applied(Changes),
    Queued { due: Option<u64>, urgent: bool },
    Dropped,
    Resync,
}

#[derive(Debug, Clone, Default)]
pub struct Client {
    gate: SeqGate,
    policy: FlushPolicy,
    queue: Vec<MonitorEvent>,
    queued_urgent: bool,
    applies: u64,
    state: Arc<MonitorState>,
}

impl Client {
    pub fn state(&self) -> &Arc<MonitorState> {
        &self.state
    }

    pub fn gate(&self) -> &SeqGate {
        &self.gate
    }

    pub fn policy(&self) -> &FlushPolicy {
        &self.policy
    }

    pub fn applies(&self) -> u64 {
        self.applies
    }

    pub fn pending(&self) -> usize {
        self.queue.len()
    }

    pub fn due(&self) -> Option<u64> {
        self.policy.due()
    }

    pub fn focus(&self) -> &Focus {
        &self.state.focus
    }

    pub fn set_focus(&mut self, focus: Focus) {
        if self.state.focus != focus {
            Arc::make_mut(&mut self.state).focus = focus;
        }
    }

    pub fn reset(&mut self) {
        self.gate.reset();
    }

    pub fn lost(&mut self) -> bool {
        self.gate.lost()
    }

    pub fn apply(&mut self, events: &[MonitorEvent], wall_ms: i64) -> Changes {
        self.applies += 1;
        Arc::make_mut(&mut self.state).apply(events, wall_ms)
    }

    pub fn flush(&mut self, wall_ms: i64) -> Option<(Changes, bool)> {
        self.policy.flushed();
        if self.queue.is_empty() {
            return None;
        }
        let batch = std::mem::take(&mut self.queue);
        let urgent = std::mem::take(&mut self.queued_urgent);
        Some((self.apply(&batch, wall_ms), urgent))
    }

    fn apply_now(&mut self, events: &[MonitorEvent], wall_ms: i64) -> Changes {
        let mut changes = self.flush(wall_ms).map(|(c, _)| c).unwrap_or_default();
        changes.merge(self.apply(events, wall_ms));
        changes
    }

    pub fn on_message(&mut self, m: &ServerMessage, wall_ms: i64) -> Received {
        match self.gate.accept(m) {
            Accept::Drop => Received::Dropped,
            Accept::Resync => Received::Resync,
            Accept::Apply { .. } => Received::Applied(self.apply_now(&m.events, wall_ms)),
        }
    }

    pub fn receive(&mut self, m: &ServerMessage, now_ms: u64, wall_ms: i64) -> Received {
        match self.gate.accept(m) {
            Accept::Drop => Received::Dropped,
            Accept::Resync => Received::Resync,
            Accept::Apply { immediate: true } => Received::Applied(self.apply_now(&m.events, wall_ms)),
            Accept::Apply { immediate: false } => {
                let mut urgent = false;
                for event in &m.events {
                    if !urgent && is_urgent(event, &self.state.focus, &self.state.agents) {
                        urgent = true;
                    }
                    self.queue.push(event.clone());
                }
                self.queued_urgent |= urgent;
                let due = self.policy.next(now_ms, m.events.len() as u32, urgent);
                Received::Queued { due, urgent }
            }
        }
    }

    pub fn set_visible(&mut self, visible: bool, wall_ms: i64) -> Option<(Changes, bool)> {
        self.policy.set_visible(visible);
        if visible {
            self.flush(wall_ms)
        } else {
            None
        }
    }
}
