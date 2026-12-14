pub struct Coalescer {
    interval_ms: f64,
    next_flush: f64,
    pending: Vec<u64>,
}

impl Coalescer {
    pub fn new(interval_ms: f64) -> Self {
        Self { interval_ms, next_flush: interval_ms, pending: Vec::new() }
    }

    pub fn push(&mut self, now_ms: f64, seq: u64) -> Option<Vec<u64>> {
        self.pending.push(seq);
        if now_ms >= self.next_flush {
            self.next_flush = now_ms + self.interval_ms;
            return Some(std::mem::take(&mut self.pending));
        }
        None
    }

    pub fn drain(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.pending)
    }
}

pub fn due_events(rate_per_s: f64, from_ms: f64, to_ms: f64) -> std::ops::Range<u64> {
    let a = (from_ms / 1000.0 * rate_per_s).floor() as u64;
    let b = (to_ms / 1000.0 * rate_per_s).floor() as u64;
    a..b
}

pub fn js_array(seqs: &[u64]) -> String {
    let body: Vec<String> = seqs.iter().map(|s| s.to_string()).collect();
    format!("[{}]", body.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalescer_flushes_on_interval_and_keeps_order() {
        let mut c = Coalescer::new(16.0);
        let mut out = Vec::new();
        for i in 0..100u64 {
            if let Some(b) = c.push(i as f64, i) {
                out.extend(b);
            }
        }
        out.extend(c.drain());
        assert_eq!(out, (0..100).collect::<Vec<_>>());
    }

    #[test]
    fn coalescer_batches_around_60_per_second() {
        let mut c = Coalescer::new(1000.0 / 60.0);
        let mut flushes = 0;
        for i in 0..2000u64 {
            if c.push(i as f64 * 0.5, i).is_some() {
                flushes += 1;
            }
        }
        assert!((55..=62).contains(&flushes), "{flushes}");
    }

    #[test]
    fn due_events_cover_without_gap() {
        let a = due_events(2000.0, 0.0, 16.7);
        let b = due_events(2000.0, 16.7, 33.4);
        assert_eq!(a.end, b.start);
        assert_eq!(a.start, 0);
    }

    #[test]
    fn array_literal() {
        assert_eq!(js_array(&[1, 2, 3]), "[1,2,3]");
        assert_eq!(js_array(&[]), "[]");
    }
}
