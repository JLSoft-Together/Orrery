use super::view::RailView;
use crate::ui::motion::{self, SpinnerPlan};
use crate::ui::tokens::shell::AgentMark;
use gpui::{App, Context, Subscription, Task, Window};
use std::time::Duration;

pub const STEP: Duration = Duration::from_millis(1000 / AgentMark::STEPS as u64);
pub const BLUR_SLEEP: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Beat {
    turn: usize,
    running: bool,
    asleep: bool,
    shown: bool,
    tick: Option<Task<()>>,
    blur: Option<Task<()>>,
    watch: Option<Subscription>,
}

pub fn spins(shown: bool, asleep: bool, plan: SpinnerPlan) -> bool {
    shown && !asleep && plan == SpinnerPlan::Rotating
}

fn plan(cx: &App) -> SpinnerPlan {
    motion::spinner_plan(&motion::prefs(cx), motion::visible())
}

impl RailView {
    pub(super) fn turn(&self, cx: &App) -> Option<usize> {
        spins(true, self.beat.asleep, plan(cx)).then_some(self.beat.turn)
    }

    pub fn is_beating(&self) -> bool {
        self.beat.running
    }

    pub(super) fn sync_beat(&mut self, shown: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.beat.watch.is_none() {
            self.beat.watch = Some(cx.observe_window_activation(window, |this, window, cx| this.focus_changed(window.is_window_active(), cx)));
            self.focus_changed(window.is_window_active(), cx);
        }
        self.beat.shown = shown;
        if self.beat.running || !spins(shown, self.beat.asleep, plan(cx)) {
            return;
        }
        self.beat.running = true;
        self.beat.tick = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(STEP).await;
                if !this.update(cx, |r, cx| r.step(cx)).unwrap_or(false) {
                    break;
                }
            }
        }));
    }

    fn step(&mut self, cx: &mut Context<Self>) -> bool {
        let drawn = std::mem::take(&mut self.beat.shown);
        self.beat.running = spins(drawn, self.beat.asleep, plan(cx));
        if self.beat.running {
            self.beat.turn = (self.beat.turn + 1) % AgentMark::STEPS;
            cx.notify();
        }
        self.beat.running
    }

    fn focus_changed(&mut self, active: bool, cx: &mut Context<Self>) {
        if active {
            self.beat.blur = None;
            if std::mem::take(&mut self.beat.asleep) {
                cx.notify();
            }
            return;
        }
        self.beat.blur = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(BLUR_SLEEP).await;
            let _ = this.update(cx, |r, cx| {
                r.beat.asleep = true;
                cx.notify();
            });
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_steps_a_second_and_only_when_seen() {
        assert_eq!(STEP.as_millis(), 83);
        assert!(spins(true, false, SpinnerPlan::Rotating));
        assert!(!spins(false, false, SpinnerPlan::Rotating));
        assert!(!spins(true, true, SpinnerPlan::Rotating));
        assert!(!spins(true, false, SpinnerPlan::Static));
    }
}
