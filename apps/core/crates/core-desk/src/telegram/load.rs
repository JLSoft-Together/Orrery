use super::base::Tg;
use super::brief::pane_counts;
use super::message::TgMessage;
use serde_json::Value;

pub const SYS_WARN_AT: i64 = 70;
pub const SYS_HIGH_AT: i64 = 90;
pub const SLOT_MAX: i64 = 6;
const SLOT_SHARE: f64 = 0.9;
const MB: f64 = 1_048_576.0;
const MB_PER_SLOT: i64 = 2048;
const GB: f64 = 1_073_741_824.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub cpu: Option<i64>,
    pub ram: Option<i64>,
    pub total_bytes: f64,
    pub used_bytes: f64,
    pub threads: i64,
}

pub fn read_sample(v: &Value) -> Option<Sample> {
    let pct = |k: &str| v[k].as_f64().filter(|n| n.is_finite()).map(|n| n.round().clamp(0.0, 100.0) as i64);
    let (cpu, ram) = (pct("cpu"), pct("ram"));
    if cpu.is_none() && ram.is_none() {
        return None;
    }
    let bytes = |k: &str| v[k].as_f64().filter(|n| n.is_finite() && *n >= 0.0).unwrap_or(0.0);
    let threads = v["threads"].as_f64().filter(|n| n.is_finite()).map(|n| n.round() as i64).unwrap_or(1).max(1);
    Some(Sample { cpu, ram, total_bytes: bytes("totalBytes"), used_bytes: bytes("usedBytes"), threads })
}

pub fn slot_cap(threads: i64, total_bytes: f64) -> i64 {
    let by_threads = ((threads as f64 * SLOT_SHARE).floor() as i64).max(1);
    let by_mb = (total_bytes / MB * SLOT_SHARE).floor() as i64;
    1.max(SLOT_MAX.min(by_threads / 2).min(by_mb / MB_PER_SLOT))
}

pub fn slot_pct(used: i64, cap: i64) -> i64 {
    if cap > 0 { (used as f64 / cap as f64 * 100.0).round() as i64 } else { 0 }
}

fn level(pct: i64) -> u8 {
    if pct >= SYS_HIGH_AT { 2 } else if pct >= SYS_WARN_AT { 1 } else { 0 }
}

pub fn load_line(vi: bool, s: &Sample, used: Option<i64>) -> String {
    let cap = slot_cap(s.threads, s.total_bytes);
    let mut worst = 0;
    let mut parts: Vec<String> = Vec::new();
    if let Some(c) = s.cpu {
        worst = worst.max(level(c));
        parts.push(format!("CPU {c}%"));
    }
    if let Some(r) = s.ram {
        worst = worst.max(level(r));
        let mem = if s.total_bytes > 0.0 { format!(" ({:.1}/{:.1} GB)", s.used_bytes / GB, s.total_bytes / GB) } else { String::new() };
        parts.push(format!("RAM {r}%{mem}"));
    }
    if let Some(u) = used {
        worst = worst.max(level(slot_pct(u, cap)));
        parts.push(format!("{} {u}/{cap}", if vi { "slot agent" } else { "agent slots" }));
    }
    let icon = ["🟢", "🟡", "🔴"][worst as usize];
    format!("{icon} {}", parts.join(", "))
}

pub fn load_text(vi: bool, key: &str) -> &'static str {
    match (vi, key) {
        (false, "unavailable") => "Computer load is not readable right now.",
        (true, "unavailable") => "Chưa đọc được tải của máy.",
        _ => "",
    }
}

impl Tg {
    fn working_agents(&self) -> Option<i64> {
        let mut projects: Vec<String> = Vec::new();
        for r in &self.lock().data.routes {
            if !projects.contains(&r.project) {
                projects.push(r.project.clone());
            }
        }
        let mut seen = false;
        let mut total = 0;
        for p in &projects {
            if let Some(panes) = self.status_panes(p) {
                seen = true;
                total += pane_counts(&panes).0;
            }
        }
        seen.then_some(total)
    }

    pub fn load_reply(&self, msg: &TgMessage) {
        let vi = self.vi();
        let sample = (self.deps.host)("telegram.load", Value::Null).ok().and_then(|v| read_sample(&v));
        let Some(sample) = sample else {
            self.reply(msg, load_text(vi, "unavailable"), None);
            return;
        };
        let used = self.working_agents();
        self.reply(msg, &load_line(vi, &sample, used), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const G: f64 = 1_073_741_824.0;

    #[test]
    fn cap_matches_the_web_formula() {
        assert_eq!(slot_cap(8, 16.0 * G), 3);
        assert_eq!(slot_cap(2, 4.0 * G), 1);
        assert_eq!(slot_cap(64, 256.0 * G), 6);
    }

    #[test]
    fn sample_needs_cpu_or_ram() {
        assert_eq!(read_sample(&json!({"cpu": null, "ram": null, "threads": 8})), None);
        let s = read_sample(&json!({"cpu": 33.6, "ram": null, "totalBytes": 0, "usedBytes": 0, "threads": 8})).unwrap();
        assert_eq!(s.cpu, Some(34));
        assert_eq!(s.ram, None);
    }

    #[test]
    fn line_shows_level_and_skips_unknown() {
        let s = Sample { cpu: Some(34), ram: Some(91), total_bytes: 16.0 * G, used_bytes: 14.6 * G, threads: 8 };
        assert_eq!(load_line(false, &s, Some(2)), "🔴 CPU 34%, RAM 91% (14.6/16.0 GB), agent slots 2/3");
        assert_eq!(load_line(true, &s, None), "🔴 CPU 34%, RAM 91% (14.6/16.0 GB)");
        let low = Sample { cpu: Some(10), ram: None, total_bytes: 0.0, used_bytes: 0.0, threads: 8 };
        assert_eq!(load_line(false, &low, Some(3)), "🔴 CPU 10%, agent slots 3/1");
    }
}
