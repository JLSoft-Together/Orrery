use crate::util::{lock, percentile, sorted};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Default)]
pub struct FrameLog {
    pub collecting: bool,
    last_start: Option<Instant>,
    cur_start: Option<Instant>,
    pub intervals_ms: Vec<f32>,
    pub paint_ms: Vec<f32>,
    pub lock_ms: Vec<f32>,
    pub pre_ms: Vec<f32>,
    pub shaped: Vec<f32>,
    pub inactive: usize,
}

#[derive(Clone, Copy)]
pub struct KeyProbe {
    pub t0: Instant,
    pub seq: u64,
}

#[derive(Default)]
pub struct Metrics {
    pub continuous: AtomicBool,
    pub frames_total: AtomicU64,
    pub frame: Mutex<FrameLog>,
    pub probe: Mutex<Option<KeyProbe>>,
    pub latency_ms: Mutex<Vec<f32>>,
    pub handler_ms: Mutex<Vec<f32>>,
    pub last_copy: Mutex<String>,
    pub selection_text: Mutex<String>,
    pub key_events: AtomicU64,
    pub lock_ns: AtomicU64,
    pub shaped: AtomicU64,
    pub render_at: Mutex<Option<Instant>>,
    pub key_t0: Mutex<Option<Instant>>,
}

impl Metrics {
    pub fn frame_begin(&self) -> Instant {
        let now = Instant::now();
        self.frames_total.fetch_add(1, Ordering::Relaxed);
        let mut f = lock(&self.frame);
        if f.collecting {
            if let Some(prev) = f.last_start {
                f.intervals_ms.push((now - prev).as_secs_f32() * 1000.0);
            }
        }
        if f.collecting {
            if let Some(r) = lock(&self.render_at).take() {
                f.pre_ms.push((now - r).as_secs_f32() * 1000.0);
            }
        }
        f.last_start = Some(now);
        f.cur_start = Some(now);
        now
    }

    pub fn render_mark(&self) {
        *lock(&self.render_at) = Some(Instant::now());
    }

    pub fn pane_painted(&self, lock_wait_ns: u64, shaped: u64) {
        self.lock_ns.fetch_add(lock_wait_ns, Ordering::Relaxed);
        self.shaped.fetch_add(shaped, Ordering::Relaxed);
    }

    pub fn frame_end(&self, feed_seq: u64, active: bool) {
        let now = Instant::now();
        *lock(&self.render_at) = None;
        {
            let lock_ns = self.lock_ns.swap(0, Ordering::Relaxed);
            let shaped = self.shaped.swap(0, Ordering::Relaxed);
            let mut f = lock(&self.frame);
            if f.collecting {
                if let Some(s) = f.cur_start {
                    f.paint_ms.push((now - s).as_secs_f32() * 1000.0);
                }
                f.lock_ms.push(lock_ns as f32 / 1e6);
                f.shaped.push(shaped as f32);
                f.inactive += usize::from(!active);
            }
        }
        let mut p = lock(&self.probe);
        if let Some(probe) = *p {
            if feed_seq > probe.seq {
                lock(&self.latency_ms).push((now - probe.t0).as_secs_f32() * 1000.0);
                *p = None;
            }
        }
    }

    pub fn start_collect(&self) {
        let mut f = lock(&self.frame);
        *f = FrameLog { collecting: true, ..FrameLog::default() };
    }

    pub fn stop_collect(&self) -> FrameStats {
        let mut f = lock(&self.frame);
        f.collecting = false;
        let mut s = FrameStats::of(&f.intervals_ms, &f.paint_ms);
        let (l, pre) = (sorted(&f.lock_ms), sorted(&f.pre_ms));
        s.lock_p95 = percentile(&l, 0.95);
        s.lock_max = l.last().copied().unwrap_or(0.0);
        s.pre_p95 = percentile(&pre, 0.95);
        s.shaped_avg = f.shaped.iter().sum::<f32>() / f.shaped.len().max(1) as f32;
        s.inactive = f.inactive;
        s
    }
}

pub struct FrameStats {
    pub frames: usize,
    pub int_p50: f32,
    pub int_p95: f32,
    pub int_p99: f32,
    pub int_max: f32,
    pub over33: usize,
    pub over100: usize,
    pub paint_p50: f32,
    pub paint_p95: f32,
    pub paint_max: f32,
    pub lock_p95: f32,
    pub lock_max: f32,
    pub pre_p95: f32,
    pub shaped_avg: f32,
    pub inactive: usize,
}

impl FrameStats {
    pub fn of(intervals: &[f32], paint: &[f32]) -> FrameStats {
        let (i, p) = (sorted(intervals), sorted(paint));
        FrameStats {
            frames: intervals.len(),
            int_p50: percentile(&i, 0.5),
            int_p95: percentile(&i, 0.95),
            int_p99: percentile(&i, 0.99),
            int_max: i.last().copied().unwrap_or(0.0),
            over33: intervals.iter().filter(|v| **v > 33.4).count(),
            over100: intervals.iter().filter(|v| **v > 100.0).count(),
            paint_p50: percentile(&p, 0.5),
            paint_p95: percentile(&p, 0.95),
            paint_max: p.last().copied().unwrap_or(0.0),
            lock_p95: 0.0,
            lock_max: 0.0,
            pre_p95: 0.0,
            shaped_avg: 0.0,
            inactive: 0,
        }
    }
}

pub struct Csv {
    path: std::path::PathBuf,
}

impl Csv {
    pub fn new(path: &Path) -> Csv {
        if !path.exists() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(path, "scenario,metric,value,unit,threshold,pass,note\n");
        }
        Csv { path: path.to_path_buf() }
    }

    pub fn row(&self, scenario: &str, metric: &str, value: f64, unit: &str, threshold: &str, pass: &str, note: &str) {
        let line = format!("{scenario},{metric},{value:.3},{unit},{threshold},{pass},\"{}\"\n", note.replace('"', "'"));
        print!("{line}");
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&self.path) {
            let _ = f.write_all(line.as_bytes());
        }
    }

    pub fn frames(&self, scenario: &str, s: &FrameStats, refresh_hz: f64) {
        let nominal = 1000.0 / refresh_hz;
        self.row(scenario, "frames", s.frames as f64, "n", "", "", "");
        self.row(scenario, "frame_interval_p50", s.int_p50 as f64, "ms", "", "", "");
        self.row(scenario, "frame_interval_p95", s.int_p95 as f64, "ms", "<=16.7", "", "");
        self.row(scenario, "frame_interval_p99", s.int_p99 as f64, "ms", "", "", "");
        self.row(scenario, "frame_interval_max", s.int_max as f64, "ms", "", "", &format!("vsync {nominal:.2} ms"));
        self.row(scenario, "frames_over_33ms", s.over33 as f64, "n", "0", "", "");
        self.row(scenario, "paint_cpu_p50", s.paint_p50 as f64, "ms", "", "", "thoi gian build scene tren UI thread");
        self.row(scenario, "paint_cpu_p95", s.paint_p95 as f64, "ms", "", "", "");
        self.row(scenario, "paint_cpu_max", s.paint_max as f64, "ms", "", "", "");
        self.row(scenario, "lock_wait_p95", s.lock_p95 as f64, "ms", "", "", "tong thoi gian UI cho khoa model trong 1 frame");
        self.row(scenario, "lock_wait_max", s.lock_max as f64, "ms", "", "", "");
        self.row(scenario, "render_to_paint_p95", s.pre_p95 as f64, "ms", "", "", "render() toi luc bat dau paint pane dau (layout + prepaint GPUI)");
        self.row(scenario, "shaped_rows_per_frame", s.shaped_avg as f64, "rows", "", "", "so dong phai dung lai (shape) moi frame, trung binh");
        self.row(scenario, "inactive_frames", s.inactive as f64, "n", "0", "", "frame ve khi cua so khong active (GPUI mac dinh gioi han 30 fps)");
    }
}
