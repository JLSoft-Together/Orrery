use std::collections::VecDeque;

pub const FRAME_MS: u64 = 16;
pub const BATCH_FALLBACK_MS: u64 = 50;
pub const RATE_WINDOW_MS: u64 = 1_000;
pub const HEAVY_ENTER_RATE: u32 = 20;
pub const HEAVY_ENTER_WINDOW_MS: u64 = 250;
pub const HEAVY_ENTER_BURST: u32 = 10;
pub const HEAVY_EXIT_RATE: u32 = 8;
pub const HEAVY_FLUSH_MS: u64 = 300;
pub const HIDDEN_FLUSH_MS: u64 = 1_000;

#[derive(Debug, Clone, Default)]
pub struct FlushPolicy {
    heavy: bool,
    hidden: bool,
    rate: VecDeque<(u64, u32)>,
    fast: Option<u64>,
    slow: Option<u64>,
}

impl FlushPolicy {
    pub fn is_heavy(&self) -> bool {
        self.heavy
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.hidden = !visible;
    }

    pub fn due(&self) -> Option<u64> {
        match (self.fast, self.slow) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    pub fn flushed(&mut self) {
        self.fast = None;
        self.slow = None;
    }

    pub fn note_rate(&mut self, now_ms: u64, count: u32) {
        self.rate.push_back((now_ms, count));
        let cutoff = now_ms.saturating_sub(RATE_WINDOW_MS);
        let burst_cutoff = now_ms.saturating_sub(HEAVY_ENTER_WINDOW_MS);
        while self.rate.front().is_some_and(|(t, _)| now_ms >= RATE_WINDOW_MS && *t <= cutoff) {
            self.rate.pop_front();
        }
        let rate: u32 = self.rate.iter().map(|(_, n)| *n).sum();
        let burst: u32 = self.rate.iter().filter(|(t, _)| now_ms < HEAVY_ENTER_WINDOW_MS || *t > burst_cutoff).map(|(_, n)| *n).sum();
        if self.heavy {
            if rate < HEAVY_EXIT_RATE {
                self.heavy = false;
            }
        } else if rate >= HEAVY_ENTER_RATE || burst >= HEAVY_ENTER_BURST {
            self.heavy = true;
        }
    }

    pub fn schedule(&mut self, now_ms: u64, urgent: bool) {
        if self.fast.is_some() {
            return;
        }
        if (self.heavy || self.hidden) && !urgent {
            if self.slow.is_none() {
                self.slow = Some(now_ms + if self.hidden { HIDDEN_FLUSH_MS } else { HEAVY_FLUSH_MS });
            }
            return;
        }
        self.slow = None;
        self.fast = Some(now_ms + FRAME_MS);
    }

    pub fn next(&mut self, now_ms: u64, count: u32, urgent: bool) -> Option<u64> {
        self.note_rate(now_ms, count);
        self.schedule(now_ms, urgent);
        self.due()
    }
}
