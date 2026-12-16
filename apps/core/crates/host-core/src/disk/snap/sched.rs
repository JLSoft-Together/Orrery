use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct ScheduleFile {
    pub freq: String,
    pub telegram: bool,
    pub last_at: Option<u64>,
    pub fail_at: Option<u64>,
    pub attempt_at: Option<u64>,
}

pub(super) fn is_freq(v: &str) -> bool {
    matches!(v, "off" | "daily" | "weekly")
}

pub(super) fn stamp(v: &Value) -> Option<u64> {
    v.as_f64().filter(|n| n.is_finite() && *n > 0.0).map(|n| n.floor() as u64)
}

pub fn read_schedule(file: &Path) -> ScheduleFile {
    let raw = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(Value::is_object).unwrap_or(json!({}));
    ScheduleFile {
        freq: raw["freq"].as_str().filter(|f| is_freq(f)).unwrap_or("daily").to_owned(),
        telegram: raw["telegram"] != json!(false),
        last_at: stamp(&raw["lastAt"]),
        fail_at: stamp(&raw["failAt"]),
        attempt_at: stamp(&raw["attemptAt"]),
    }
}

pub(super) struct Sched {
    pub(super) data: ScheduleFile,
    pub(super) running: bool,
    pub(super) started_at: u64,
    pub(super) paused_by_us: bool,
}

pub struct DiskSnap {
    pub(super) store: Store,
    pub(super) file: PathBuf,
    pub(super) sched: Mutex<Sched>,
    pub(super) serial: Mutex<()>,
    pub(super) ticking: AtomicBool,
    pub(super) stopped: AtomicBool,
    pub(super) cache: Mutex<Option<(String, u64, Value, Compared)>>,
    pub(super) alert_at: Mutex<Option<u64>>,
}

pub(super) fn freq_ms(freq: &str) -> Option<u64> {
    match freq {
        "daily" => Some(24 * 3_600_000),
        "weekly" => Some(7 * 24 * 3_600_000),
        _ => None,
    }
}

pub fn due(data: &ScheduleFile, now: u64) -> bool {
    let Some(every) = freq_ms(&data.freq) else { return false };
    let ok = |t: Option<u64>| t.filter(|t| *t <= now + SKEW_MS);
    let since = |t: Option<u64>| ok(t).map_or(u64::MAX, |t| now.saturating_sub(t));
    since(data.last_at) >= every && since(data.attempt_at) >= RETRY_MS
}

pub(super) fn e2e_allowed() -> bool {
    cfg!(debug_assertions) || crate::config::e2e_isolated()
}

pub(super) fn tick_ms() -> u64 {
    if !e2e_allowed() {
        return TICK_MS;
    }
    std::env::var("CCM_E2E_DISKSNAP_TICK").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|t| *t >= 200).unwrap_or(TICK_MS)
}

pub(super) fn fake() -> Value {
    if !e2e_allowed() {
        return Value::Null;
    }
    std::env::var("CCM_E2E_DISKSNAP_FAKE").ok().filter(|v| !v.is_empty()).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

pub(super) fn idle_seconds() -> f64 {
    fake()["idle"].as_f64().unwrap_or_else(crate::hosts::extra::idle_seconds)
}

pub(super) fn on_battery() -> bool {
    fake()["battery"].as_bool().unwrap_or_else(|| core_desk::power::native::power().on_battery())
}
