use super::registry::{self, FrameStats};
use super::sys;
use gpui::App;
use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::Instant;

const KEEP: usize = 512;
const DEFAULT_WINDOW_MS: u64 = 1000;

static CPU: Mutex<Vec<(Instant, f64)>> = Mutex::new(Vec::new());

pub fn cpu_percent(samples: &[(Instant, f64)], now: (Instant, f64), window_ms: u64) -> f64 {
    let from = now.0.checked_sub(std::time::Duration::from_millis(window_ms));
    let base = samples.iter().find(|(t, _)| from.is_none_or(|f| *t >= f)).or_else(|| samples.last());
    let Some(&(t0, c0)) = base else { return 0.0 };
    let dt = now.0.duration_since(t0).as_secs_f64();
    if dt <= 0.0 { 0.0 } else { ((now.1 - c0) / dt * 100.0).max(0.0) }
}

pub fn prime() {
    let p = sys::sample();
    let mut g = CPU.lock().unwrap_or_else(|e| e.into_inner());
    g.push((Instant::now(), p.cpu_secs));
}

pub fn frames_json(f: FrameStats) -> Value {
    json!({"n": f.n, "p50": f.p50, "p95": f.p95, "p99": f.p99, "max": f.max})
}

pub fn read(window: Option<u64>, cx: &mut App) -> Value {
    let window_ms = window.unwrap_or(DEFAULT_WINDOW_MS);
    let p = sys::sample();
    let now = (Instant::now(), p.cpu_secs);
    let cpu = {
        let mut g = CPU.lock().unwrap_or_else(|e| e.into_inner());
        let v = cpu_percent(&g, now, window_ms);
        g.push(now);
        if g.len() > KEEP {
            g.remove(0);
        }
        v
    };
    let frames = registry::with(cx, |r| r.frames(window_ms));
    json!({"rssPrivate": p.rss_private, "cpu": cpu, "frames": frames_json(frames), "threads": p.threads, "handles": p.handles})
}

pub fn metric_value(name: &str, cx: &mut App) -> Option<f64> {
    let v = read(None, cx);
    match name {
        "rssPrivate" | "cpu" | "threads" | "handles" => v.get(name).and_then(Value::as_f64),
        other => other.strip_prefix("frames.").and_then(|k| v.get("frames")?.get(k)?.as_f64()),
    }
}

pub fn compare(op: &str, a: f64, b: f64) -> Option<bool> {
    Some(match op {
        "<" | "lt" => a < b,
        "<=" | "le" => a <= b,
        ">" | "gt" => a > b,
        ">=" | "ge" => a >= b,
        "==" | "eq" => (a - b).abs() < f64::EPSILON,
        "!=" | "ne" => (a - b).abs() >= f64::EPSILON,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn cpu_percent_is_delta_over_wall_time() {
        let t0 = Instant::now();
        let t1 = t0 + Duration::from_secs(2);
        let v = cpu_percent(&[(t0, 1.0)], (t1, 2.0), 5000);
        assert!((v - 50.0).abs() < 1e-6);
        assert_eq!(cpu_percent(&[], (t1, 2.0), 5000), 0.0);
    }

    #[test]
    fn compare_ops() {
        assert_eq!(compare("<", 1.0, 2.0), Some(true));
        assert_eq!(compare(">=", 1.0, 2.0), Some(false));
        assert_eq!(compare("??", 1.0, 2.0), None);
    }

    #[test]
    fn frame_percentiles() {
        let s = registry::stats_of((1..=100).map(f64::from).collect());
        assert_eq!(s.n, 100);
        assert_eq!(s.max, 100.0);
        assert!((s.p50 - 50.0).abs() <= 1.0);
        assert!((s.p95 - 95.0).abs() <= 1.0);
    }
}
