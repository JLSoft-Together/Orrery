use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::{js_number, js_trim};

pub const SEEN_KEY: &str = "ccm.bugReport.seen";
const EVENTS_NAME: &str = "crashes/events.txt";
pub const UI_ERROR_GRACE_MS: f64 = 3000.0;
pub const CRASH_PROMPT_DELAY_MS: f64 = 5000.0;
pub const KIND_ORDER: [&str; 4] = ["report", "log", "crash", "dump"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BugReportItem {
    pub name: String,
    pub bytes: f64,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemGroup {
    pub kind: &'static str,
    pub items: Vec<BugReportItem>,
    pub bytes: f64,
}

fn group_digits(int: &str, sep: char) -> String {
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

pub(crate) fn fmt_number(n: f64, digits: usize, locale: &str) -> String {
    let scale = 10f64.powi(digits as i32);
    let rounded = (n * scale).round() / scale;
    let text = format!("{rounded:.digits$}");
    let (int, frac) = text.split_once('.').map_or((text.as_str(), ""), |(a, b)| (a, b));
    let frac = frac.trim_end_matches('0');
    let vi = locale.starts_with("vi");
    let int = group_digits(int, if vi { '.' } else { ',' });
    if frac.is_empty() {
        int
    } else {
        format!("{int}{}{frac}", if vi { ',' } else { '.' })
    }
}

pub fn format_bytes(bytes: f64, locale: &str) -> String {
    if !bytes.is_finite() || bytes < 0.0 {
        return "-".into();
    }
    if bytes < 1024.0 {
        return format!("{} B", crate::js::js_num(bytes));
    }
    if bytes < 1024f64.powi(2) {
        return format!("{} KB", fmt_number(bytes / 1024.0, 0, locale));
    }
    let digits = if bytes >= 100.0 * 1024f64.powi(2) { 0 } else { 1 };
    format!("{} MB", fmt_number(bytes / 1024f64.powi(2), digits, locale))
}

pub fn group_items(items: &[BugReportItem]) -> Vec<ItemGroup> {
    KIND_ORDER
        .iter()
        .map(|kind| {
            let list: Vec<BugReportItem> = items.iter().filter(|i| i.kind == *kind).cloned().collect();
            let bytes = list.iter().map(|i| i.bytes).sum();
            ItemGroup { kind, items: list, bytes }
        })
        .filter(|g| !g.items.is_empty())
        .collect()
}

pub fn total_bytes(items: &[BugReportItem], dumps: bool) -> f64 {
    items.iter().filter(|i| dumps || i.kind != "dump").map(|i| i.bytes).sum()
}

pub fn over_limit(total: f64, limit: f64) -> bool {
    limit > 0.0 && total > limit
}

pub fn read_seen(raw: Option<&str>) -> Option<Vec<String>> {
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw?) else { return None };
    let mut out: Vec<String> = Vec::new();
    for s in list.iter().filter_map(Value::as_str) {
        if !out.iter().any(|x| x == s) {
            out.push(s.to_string());
        }
    }
    Some(out)
}

pub fn write_seen(seen: &[String]) -> String {
    let skip = seen.len().saturating_sub(200);
    Value::from(seen[skip..].to_vec()).to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CrashDiff {
    pub fresh: Vec<String>,
    pub next: Vec<String>,
    pub first: bool,
}

fn key_of(i: &BugReportItem) -> String {
    if i.name == EVENTS_NAME {
        format!("{}#{}", i.name, crate::js::js_num(i.bytes))
    } else {
        i.name.clone()
    }
}

fn event_bytes(k: &str) -> Option<f64> {
    let n = js_number(k.strip_prefix(EVENTS_NAME)?.strip_prefix('#')?);
    Some(if n.is_nan() || n == 0.0 { 0.0 } else { n })
}

pub fn diff_crashes(items: &[BugReportItem], seen: Option<&[String]>) -> CrashDiff {
    let crashes: Vec<&BugReportItem> = items.iter().filter(|i| i.kind == "crash" || i.kind == "dump").collect();
    let mut next: Vec<String> = Vec::new();
    let kept = seen.unwrap_or(&[]).iter().filter(|k| event_bytes(k).is_none()).cloned();
    for k in kept.chain(crashes.iter().map(|i| key_of(i))) {
        if !next.contains(&k) {
            next.push(k);
        }
    }
    let Some(seen) = seen else { return CrashDiff { fresh: Vec::new(), next, first: true } };
    let seen_events = seen.iter().filter_map(|k| event_bytes(k)).fold(0.0f64, f64::max);
    let fresh = crashes
        .iter()
        .filter(|i| if i.name == EVENTS_NAME { i.bytes > seen_events } else { !seen.contains(&i.name) })
        .map(|i| i.name.clone())
        .collect();
    CrashDiff { fresh, next, first: false }
}

fn has_extension_url(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    ["chrome", "moz", "safari", "webkit-masked-url"].iter().any(|p| low.contains(&format!("{p}extension:")) || low.contains(&format!("{p}-extension:")))
}

pub fn is_noise(message: &str, stack: &str) -> bool {
    let text = js_trim(message);
    let low = text.to_ascii_lowercase();
    if low.contains("resizeobserver loop") || low == "script error" || low == "script error." || text.is_empty() {
        return true;
    }
    has_extension_url(text) || has_extension_url(stack)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiErrorGate {
    started_at: f64,
    grace_ms: f64,
    shown: bool,
}

impl UiErrorGate {
    pub fn new(now: f64, grace_ms: f64) -> UiErrorGate {
        UiErrorGate { started_at: now, grace_ms, shown: false }
    }

    pub fn allow(&mut self, now: f64, message: &str) -> bool {
        if self.shown || now - self.started_at < self.grace_ms || is_noise(message, "") {
            return false;
        }
        self.shown = true;
        true
    }
}
