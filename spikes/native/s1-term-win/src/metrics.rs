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
        f.last_start = Some(now);
        f.cur_start = Some(now);
        now
    }

    pub fn frame_end(&self, feed_seq: u64) {
        let now = Instant::now();
        {
            let mut f = lock(&self.frame);
            if f.collecting {
                if let Some(s) = f.cur_start {
                    f.paint_ms.push((now - s).as_secs_f32() * 1000.0);
                }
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
        FrameStats::of(&f.intervals_ms, &f.paint_ms)
    }
}

pub struct FrameStats {
    pub frames: usize,
    pub int_p50: f32,
    pub int_p95: f32,
    pub int_p99: f32,
    pub int_max: f32,
    pub over33: usize,
    pub paint_p50: f32,
    pub paint_p95: f32,
    pub paint_max: f32,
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
            paint_p50: percentile(&p, 0.5),
            paint_p95: percentile(&p, 0.95),
            paint_max: p.last().copied().unwrap_or(0.0),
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
    }
}
