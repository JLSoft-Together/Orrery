#[derive(Debug, Default, Clone, Copy)]
pub struct CpuTracker {
    last: Option<(u64, u64)>,
}

impl CpuTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, cpu_ns: u64, now_ns: u64) -> Option<f64> {
        let prev = self.last.replace((cpu_ns, now_ns));
        let (pc, pt) = prev?;
        if now_ns <= pt || cpu_ns < pc {
            return None;
        }
        Some((cpu_ns - pc) as f64 * 100.0 / (now_ns - pt) as f64)
    }
}
