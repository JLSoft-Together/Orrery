use std::time::{Duration, Instant};

pub const MAX_REATTACH: u32 = 5;
pub const REATTACH_WINDOW: Duration = Duration::from_secs(30);
pub const RESET_TERMINAL: &[u8] = b"\x1bc";

#[derive(Debug, Clone)]
pub struct ReattachPolicy {
    max: u32,
    window: Duration,
    count: u32,
    since: Option<Instant>,
}

impl Default for ReattachPolicy {
    fn default() -> Self {
        ReattachPolicy::new(MAX_REATTACH, REATTACH_WINDOW)
    }
}

impl ReattachPolicy {
    pub fn new(max: u32, window: Duration) -> ReattachPolicy {
        ReattachPolicy { max, window, count: 0, since: None }
    }

    pub fn allow(&mut self, now: Instant) -> bool {
        if self.since.is_none_or(|t| now.saturating_duration_since(t) > self.window) {
            self.count = 0;
        }
        if self.count >= self.max {
            return false;
        }
        self.count += 1;
        self.since = Some(now);
        true
    }

    pub fn attempts(&self) -> u32 {
        self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_five_within_the_window_then_refuses() {
        let mut p = ReattachPolicy::default();
        let t0 = Instant::now();
        for i in 0..5 {
            assert!(p.allow(t0 + Duration::from_secs(i)), "attempt {i}");
        }
        assert!(!p.allow(t0 + Duration::from_secs(6)));
        assert_eq!(p.attempts(), 5);
    }

    #[test]
    fn a_quiet_window_resets_the_count() {
        let mut p = ReattachPolicy::default();
        let t0 = Instant::now();
        for _ in 0..5 {
            assert!(p.allow(t0));
        }
        assert!(!p.allow(t0 + Duration::from_secs(10)));
        assert!(p.allow(t0 + Duration::from_secs(41)));
        assert_eq!(p.attempts(), 1);
    }

    #[test]
    fn reset_sequence_is_esc_c() {
        assert_eq!(RESET_TERMINAL, [0x1b, b'c']);
    }
}
