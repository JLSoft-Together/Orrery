pub const NONE_BELOW_MS: u64 = 100;
pub const DISABLE_BELOW_MS: u64 = 1000;
pub const SPINNER_UNTIL_MS: u64 = 3000;
pub const DEFER_MS: u64 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    None,
    DisableOnly,
    Spinner,
    StepLabel,
}

impl Phase {
    pub fn disables_input(self) -> bool {
        self != Phase::None
    }

    pub fn has_indicator(self) -> bool {
        matches!(self, Phase::Spinner | Phase::StepLabel)
    }

    pub fn keeps_width(self) -> bool {
        self != Phase::None
    }
}

pub fn phase(elapsed_ms: u64) -> Phase {
    if elapsed_ms < NONE_BELOW_MS {
        Phase::None
    } else if elapsed_ms < DISABLE_BELOW_MS {
        Phase::DisableOnly
    } else if elapsed_ms <= SPINNER_UNTIL_MS {
        Phase::Spinner
    } else {
        Phase::StepLabel
    }
}

pub fn shown(elapsed_ms: u64) -> Phase {
    match phase(elapsed_ms) {
        Phase::Spinner if elapsed_ms < DISABLE_BELOW_MS + DEFER_MS => Phase::DisableOnly,
        Phase::StepLabel if elapsed_ms < SPINNER_UNTIL_MS + 1 + DEFER_MS => Phase::Spinner,
        p => p,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    started_ms: Option<u64>,
}

impl Pending {
    pub fn begin(&mut self, now_ms: u64) {
        self.started_ms.get_or_insert(now_ms);
    }

    pub fn end(&mut self) {
        self.started_ms = None;
    }

    pub fn is_active(&self) -> bool {
        self.started_ms.is_some()
    }

    pub fn elapsed_ms(&self, now_ms: u64) -> u64 {
        self.started_ms.map_or(0, |s| now_ms.saturating_sub(s))
    }

    pub fn phase(&self, now_ms: u64) -> Phase {
        if self.is_active() {
            phase(self.elapsed_ms(now_ms))
        } else {
            Phase::None
        }
    }

    pub fn shown(&self, now_ms: u64) -> Phase {
        if self.is_active() {
            shown(self.elapsed_ms(now_ms))
        } else {
            Phase::None
        }
    }

    pub fn next_change_ms(&self, now_ms: u64) -> Option<u64> {
        let started = self.started_ms?;
        let elapsed = now_ms.saturating_sub(started);
        [
            NONE_BELOW_MS,
            DISABLE_BELOW_MS,
            DISABLE_BELOW_MS + DEFER_MS,
            SPINNER_UNTIL_MS + 1,
            SPINNER_UNTIL_MS + 1 + DEFER_MS,
        ]
        .into_iter()
        .find(|t| *t > elapsed)
        .map(|t| started + t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_phase_boundaries() {
        assert_eq!(phase(0), Phase::None);
        assert_eq!(phase(99), Phase::None);
        assert_eq!(phase(100), Phase::DisableOnly);
        assert_eq!(phase(999), Phase::DisableOnly);
        assert_eq!(phase(1000), Phase::Spinner);
        assert_eq!(phase(3000), Phase::Spinner);
        assert_eq!(phase(3001), Phase::StepLabel);
    }

    #[test]
    fn feedback_defer_200ms() {
        assert_eq!(shown(99), Phase::None);
        assert_eq!(shown(100), Phase::DisableOnly);
        assert_eq!(shown(1000), Phase::DisableOnly);
        assert_eq!(shown(1199), Phase::DisableOnly);
        assert_eq!(shown(1200), Phase::Spinner);
        assert_eq!(shown(3000), Phase::Spinner);
        assert_eq!(shown(3001), Phase::Spinner);
        assert_eq!(shown(3200), Phase::Spinner);
        assert_eq!(shown(3201), Phase::StepLabel);
        assert!(!shown(1199).has_indicator());
    }

    #[test]
    fn feedback_never_shows_ahead_of_phase() {
        for t in 0..5000u64 {
            let (p, s) = (phase(t), shown(t));
            assert!(rank(s) <= rank(p), "{t}");
        }
    }

    fn rank(p: Phase) -> u8 {
        match p {
            Phase::None => 0,
            Phase::DisableOnly => 1,
            Phase::Spinner => 2,
            Phase::StepLabel => 3,
        }
    }

    #[test]
    fn feedback_phase_flags() {
        assert!(!Phase::None.disables_input());
        assert!(Phase::DisableOnly.disables_input());
        assert!(!Phase::DisableOnly.has_indicator());
        assert!(Phase::Spinner.has_indicator());
        assert!(Phase::StepLabel.keeps_width());
        assert!(!Phase::None.keeps_width());
    }

    #[test]
    fn feedback_pending_tracks_elapsed() {
        let mut p = Pending::default();
        assert_eq!(p.phase(5000), Phase::None);
        p.begin(10_000);
        p.begin(10_500);
        assert_eq!(p.phase(10_050), Phase::None);
        assert_eq!(p.phase(10_100), Phase::DisableOnly);
        assert_eq!(p.shown(11_100), Phase::DisableOnly);
        assert_eq!(p.shown(11_200), Phase::Spinner);
        assert_eq!(p.phase(13_001), Phase::StepLabel);
        assert_eq!(p.phase(9_000), Phase::None);
        p.end();
        assert_eq!(p.shown(13_500), Phase::None);
        assert!(!p.is_active());
    }

    #[test]
    fn feedback_pending_next_change() {
        let mut p = Pending::default();
        assert_eq!(p.next_change_ms(0), None);
        p.begin(1000);
        assert_eq!(p.next_change_ms(1000), Some(1100));
        assert_eq!(p.next_change_ms(1100), Some(2000));
        assert_eq!(p.next_change_ms(2000), Some(2200));
        assert_eq!(p.next_change_ms(2200), Some(4001));
        assert_eq!(p.next_change_ms(4001), Some(4201));
        assert_eq!(p.next_change_ms(4201), None);
    }
}
