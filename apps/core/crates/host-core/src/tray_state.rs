pub mod theme;

use std::time::{Duration, Instant};

pub const MIN_GAP: Duration = Duration::from_secs(1);
#[cfg_attr(not(windows), allow(dead_code))]
pub const SIZES: [u32; 4] = [16, 20, 24, 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayState {
    Idle,
    Running,
    Needs,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Variant {
    Light,
    Dark,
    Mid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub state: TrayState,
    pub variant: Variant,
    pub size: u32,
}

pub fn resolve(waiting: usize, running: usize, errors: usize) -> TrayState {
    if errors > 0 {
        TrayState::Error
    } else if waiting > 0 {
        TrayState::Needs
    } else if running > 0 {
        TrayState::Running
    } else {
        TrayState::Idle
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn size_for(scale: f64) -> u32 {
    let want = if scale.is_finite() && scale > 0.0 { 16.0 * scale } else { 32.0 };
    SIZES
        .iter()
        .copied()
        .min_by(|a, b| (*a as f64 - want).abs().total_cmp(&(*b as f64 - want).abs()))
        .unwrap_or(32)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Skip,
    Set(Look),
    Wait(Duration),
}

#[derive(Debug, Default)]
pub struct Gate {
    shown: Option<Look>,
    last: Option<Instant>,
    pending: bool,
}

impl Gate {
    pub const fn new() -> Self {
        Gate { shown: None, last: None, pending: false }
    }

    pub fn step(&mut self, want: Look, now: Instant) -> Step {
        if self.shown == Some(want) {
            return Step::Skip;
        }
        if let Some(last) = self.last {
            let elapsed = now.saturating_duration_since(last);
            if elapsed < MIN_GAP {
                if self.pending {
                    return Step::Skip;
                }
                self.pending = true;
                return Step::Wait(MIN_GAP - elapsed);
            }
        }
        self.shown = Some(want);
        self.last = Some(now);
        self.pending = false;
        Step::Set(want)
    }

    pub fn release(&mut self) {
        self.pending = false;
    }
}

pub struct Tips<'a> {
    pub waiting: &'a str,
    pub running: &'a str,
    pub error: &'a str,
}

pub fn tooltip(tips: &Tips, waiting: usize, running: usize, errors: usize) -> String {
    let fill = |template: &str, n: usize| template.replace("{n}", &n.to_string());
    let mut parts = Vec::new();
    if errors > 0 {
        parts.push(fill(tips.error, errors));
    }
    if waiting > 0 {
        parts.push(fill(tips.waiting, waiting));
    }
    if running > 0 {
        parts.push(fill(tips.running, running));
    }
    if parts.is_empty() {
        "Orrery".to_owned()
    } else {
        format!("Orrery - {}", parts.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(state: TrayState) -> Look {
        Look { state, variant: Variant::Light, size: 16 }
    }

    #[test]
    fn priority_is_error_then_needs_then_running_then_idle() {
        assert_eq!(resolve(0, 0, 0), TrayState::Idle);
        assert_eq!(resolve(0, 3, 0), TrayState::Running);
        assert_eq!(resolve(2, 3, 0), TrayState::Needs);
        assert_eq!(resolve(2, 3, 1), TrayState::Error);
        assert_eq!(resolve(0, 0, 1), TrayState::Error);
    }

    #[test]
    fn size_follows_the_display_scale() {
        assert_eq!(size_for(1.0), 16);
        assert_eq!(size_for(1.25), 20);
        assert_eq!(size_for(1.5), 24);
        assert_eq!(size_for(2.0), 32);
        assert_eq!(size_for(3.0), 32);
        assert_eq!(size_for(f64::NAN), 32);
        assert_eq!(size_for(0.0), 32);
    }

    #[test]
    fn first_look_is_set_and_an_identical_one_is_skipped() {
        let mut g = Gate::new();
        let t0 = Instant::now();
        assert_eq!(g.step(look(TrayState::Idle), t0), Step::Set(look(TrayState::Idle)));
        assert_eq!(g.step(look(TrayState::Idle), t0 + Duration::from_secs(5)), Step::Skip);
    }

    #[test]
    fn a_change_inside_one_second_waits_once_then_sets() {
        let mut g = Gate::new();
        let t0 = Instant::now();
        g.step(look(TrayState::Idle), t0);
        let t1 = t0 + Duration::from_millis(300);
        assert_eq!(g.step(look(TrayState::Running), t1), Step::Wait(Duration::from_millis(700)));
        assert_eq!(g.step(look(TrayState::Needs), t1 + Duration::from_millis(100)), Step::Skip);
        g.release();
        let t2 = t0 + MIN_GAP;
        assert_eq!(g.step(look(TrayState::Needs), t2), Step::Set(look(TrayState::Needs)));
    }

    #[test]
    fn a_change_after_the_gap_is_set_right_away() {
        let mut g = Gate::new();
        let t0 = Instant::now();
        g.step(look(TrayState::Idle), t0);
        assert_eq!(g.step(look(TrayState::Error), t0 + Duration::from_millis(1500)), Step::Set(look(TrayState::Error)));
    }

    #[test]
    fn a_timer_that_fires_early_waits_again() {
        let mut g = Gate::new();
        let t0 = Instant::now();
        g.step(look(TrayState::Idle), t0);
        g.step(look(TrayState::Running), t0 + Duration::from_millis(100));
        g.release();
        assert_eq!(g.step(look(TrayState::Running), t0 + Duration::from_millis(990)), Step::Wait(Duration::from_millis(10)));
    }

    #[test]
    fn size_or_variant_change_counts_as_a_new_look() {
        let mut g = Gate::new();
        let t0 = Instant::now();
        g.step(look(TrayState::Idle), t0);
        let bigger = Look { size: 32, ..look(TrayState::Idle) };
        assert!(matches!(g.step(bigger, t0 + Duration::from_secs(2)), Step::Set(_)));
    }

    #[test]
    fn tooltip_lists_errors_then_waiting_then_running() {
        let tips = Tips { waiting: "{n} waiting for you", running: "{n} running", error: "{n} error" };
        assert_eq!(tooltip(&tips, 0, 0, 0), "Orrery");
        assert_eq!(tooltip(&tips, 2, 3, 0), "Orrery - 2 waiting for you, 3 running");
        assert_eq!(tooltip(&tips, 0, 3, 0), "Orrery - 3 running");
        assert_eq!(tooltip(&tips, 1, 0, 4), "Orrery - 4 error, 1 waiting for you");
    }
}
