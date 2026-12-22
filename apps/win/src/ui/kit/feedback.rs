use core_vm::feedback::{Pending, Phase};
use gpui::{Context, Task};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feedback {
    phase: Phase,
    shown: Phase,
}

impl Default for Feedback {
    fn default() -> Feedback {
        Feedback::IDLE
    }
}

impl Feedback {
    pub const IDLE: Feedback = Feedback { phase: Phase::None, shown: Phase::None };

    pub fn new(phase: Phase, shown: Phase) -> Feedback {
        Feedback { phase, shown }
    }

    pub fn at(elapsed_ms: u64) -> Feedback {
        Feedback { phase: core_vm::feedback::phase(elapsed_ms), shown: core_vm::feedback::shown(elapsed_ms) }
    }

    pub fn active(self) -> bool {
        self.phase != Phase::None
    }

    pub fn blocks_input(self) -> bool {
        self.phase.disables_input()
    }

    pub fn holds_width(self) -> bool {
        self.phase.keeps_width()
    }

    pub fn spinner(self) -> bool {
        self.shown.has_indicator()
    }

    pub fn step_label(self) -> bool {
        self.shown == Phase::StepLabel
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wait {
    pending: Pending,
}

static START: OnceLock<Instant> = OnceLock::new();

pub fn now_ms() -> u64 {
    u64::try_from(START.get_or_init(Instant::now).elapsed().as_millis()).unwrap_or(u64::MAX)
}

impl Wait {
    pub fn begin(&mut self) {
        self.begin_at(now_ms());
    }

    pub fn begin_at(&mut self, now: u64) {
        self.pending.begin(now);
    }

    pub fn end(&mut self) {
        self.pending.end();
    }

    pub fn is_active(&self) -> bool {
        self.pending.is_active()
    }

    pub fn feedback(&self) -> Feedback {
        self.feedback_at(now_ms())
    }

    pub fn feedback_at(&self, now: u64) -> Feedback {
        Feedback::new(self.pending.phase(now), self.pending.shown(now))
    }

    pub fn next_delay(&self) -> Option<Duration> {
        self.next_delay_at(now_ms())
    }

    pub fn next_delay_at(&self, now: u64) -> Option<Duration> {
        self.pending.next_change_ms(now).map(|t| Duration::from_millis(t.saturating_sub(now)))
    }
}

pub fn delayed<V: 'static>(cx: &mut Context<V>, after: Duration, f: impl FnOnce(&mut V, &mut Context<V>) + 'static) {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(after).await;
        let _ = this.update(cx, |v, cx| f(v, cx));
    })
    .detach();
}

#[derive(Default)]
pub struct Timer(Option<Task<()>>);

impl Timer {
    pub fn set<V: 'static>(&mut self, cx: &mut Context<V>, after: Duration, f: impl FnOnce(&mut V, &mut Context<V>) + 'static) {
        self.0 = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(after).await;
            let _ = this.update(cx, |v, cx| f(v, cx));
        }));
    }

    pub fn cancel(&mut self) {
        self.0 = None;
    }

    pub fn is_set(&self) -> bool {
        self.0.is_some()
    }
}

pub fn follow<V: 'static>(cx: &mut Context<V>, get: fn(&V) -> &Wait, next: Option<Duration>) {
    if let Some(after) = next {
        delayed(cx, after, move |v, cx| {
            cx.notify();
            let next = get(v).next_delay();
            follow(cx, get, next);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_feedback_does_nothing() {
        let f = Feedback::IDLE;
        assert!(!f.active() && !f.blocks_input() && !f.holds_width() && !f.spinner() && !f.step_label());
        assert_eq!(Feedback::default(), f);
        assert_eq!(Feedback::at(99), f);
    }

    #[test]
    fn phases_follow_core_vm_boundaries() {
        let dis = Feedback::at(100);
        assert!(dis.blocks_input() && dis.holds_width() && !dis.spinner());
        assert!(!Feedback::at(999).spinner());
        assert!(!Feedback::at(1199).spinner());
        assert!(Feedback::at(1200).spinner() && !Feedback::at(1200).step_label());
        assert!(Feedback::at(3200).spinner() && !Feedback::at(3200).step_label());
        let step = Feedback::at(3201);
        assert!(step.spinner() && step.step_label());
    }

    #[test]
    fn wait_tracks_pending_and_ends() {
        let mut w = Wait::default();
        assert!(!w.is_active());
        assert_eq!(w.feedback_at(5_000), Feedback::IDLE);
        assert_eq!(w.next_delay_at(0), None);
        w.begin_at(1_000);
        assert!(w.is_active());
        assert_eq!(w.feedback_at(1_050), Feedback::IDLE);
        assert!(w.feedback_at(1_100).blocks_input());
        assert!(w.feedback_at(2_300).spinner());
        w.end();
        assert_eq!(w.feedback_at(9_000), Feedback::IDLE);
    }

    #[test]
    fn next_delay_walks_every_boundary_then_stops() {
        let mut w = Wait::default();
        w.begin_at(1_000);
        let ms = |n| w.next_delay_at(n).map(|d| d.as_millis());
        assert_eq!(ms(1_000), Some(100));
        assert_eq!(ms(1_100), Some(900));
        assert_eq!(ms(2_000), Some(200));
        assert_eq!(ms(2_200), Some(1_801));
        assert_eq!(ms(4_001), Some(200));
        assert_eq!(ms(4_201), None);
    }

    #[test]
    fn begin_twice_keeps_first_start() {
        let mut w = Wait::default();
        w.begin_at(100);
        w.begin_at(5_000);
        assert!(w.feedback_at(1_300).spinner());
    }
}
