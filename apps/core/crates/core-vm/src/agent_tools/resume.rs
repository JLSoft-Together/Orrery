use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::entities::parse_ms;
use crate::js::{cut_utf16, js_trim};
use crate::remote::ser_num;

pub const RESUME_STORAGE_KEY: &str = "ccm.resumeSchedule";
pub const RESUME_TEXT_KEY: &str = "ccm.resumeText";
pub const RESUME_TEXT_MAX: usize = 2000;
pub const RESET_GRACE_MS: f64 = 15_000.0;
pub const STALE_MS: f64 = 6.0 * 3_600_000.0;
pub const MAX_DELAY_MS: f64 = 2_147_000_000.0;
const MAX_ENTRIES: usize = 100;
const PANE_KEY_MAX: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeEntry {
    pub pane_key: String,
    pub text: String,
    #[serde(serialize_with = "ser_num")]
    pub at: f64,
    #[serde(serialize_with = "ser_num")]
    pub created_at: f64,
}

pub fn reset_at_of(resets_at: Option<&str>, now_ms: f64) -> Option<f64> {
    let at = resets_at.filter(|s| !s.is_empty()).map_or(f64::NAN, parse_ms);
    (at.is_finite() && at + RESET_GRACE_MS > now_ms).then_some(at)
}

pub fn upsert(list: &[ResumeEntry], entry: ResumeEntry) -> Vec<ResumeEntry> {
    let mut out: Vec<ResumeEntry> = list.iter().filter(|e| e.pane_key != entry.pane_key).cloned().collect();
    out.push(entry);
    out
}

pub fn without(list: &[ResumeEntry], pane_key: &str) -> Vec<ResumeEntry> {
    list.iter().filter(|e| e.pane_key != pane_key).cloned().collect()
}

pub fn next_fire(list: &[ResumeEntry]) -> Option<f64> {
    list.iter().map(|e| e.at).reduce(f64::min)
}

pub fn split_due(list: &[ResumeEntry], now_ms: f64) -> (Vec<ResumeEntry>, Vec<ResumeEntry>) {
    list.iter().cloned().partition(|e| e.at <= now_ms)
}

pub fn fill_order(due: &[ResumeEntry]) -> Vec<ResumeEntry> {
    let mut out = due.to_vec();
    out.sort_by(|a, b| b.created_at.partial_cmp(&a.created_at).unwrap_or(std::cmp::Ordering::Equal));
    out
}

pub fn delay_to(at: f64, now_ms: f64) -> f64 {
    MAX_DELAY_MS.min((at - now_ms).max(0.0))
}

pub fn clean_text(text: &str) -> String {
    let mut flat = String::with_capacity(text.len());
    let mut gap = false;
    for c in text.chars() {
        if c == '\r' || c == '\n' {
            if !gap {
                flat.push(' ');
                gap = true;
            }
        } else {
            flat.push(c);
            gap = false;
        }
    }
    cut_utf16(js_trim(&flat), RESUME_TEXT_MAX).to_string()
}

fn entry_of(v: &Value) -> Option<ResumeEntry> {
    let pane_key = v.get("paneKey")?.as_str()?;
    if pane_key.encode_utf16().count() > PANE_KEY_MAX {
        return None;
    }
    let text = v.get("text")?.as_str()?;
    let at = v.get("at")?.as_f64()?;
    let created_at = v.get("createdAt")?.as_f64()?;
    Some(ResumeEntry { pane_key: pane_key.to_string(), text: clean_text(text), at, created_at })
}

pub fn parse_entries(raw: Option<&str>, now_ms: f64) -> Vec<ResumeEntry> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw) else { return Vec::new() };
    list.iter().filter_map(entry_of).filter(|e| !e.text.is_empty() && e.at > now_ms - STALE_MS).take(MAX_ENTRIES).collect()
}

pub fn serialize_entries(list: &[ResumeEntry]) -> String {
    serde_json::to_string(list).unwrap_or_else(|_| "[]".into())
}

const DAY_MS: f64 = 86_400_000.0;

fn local_day(ms: f64, offset_min: i32) -> f64 {
    ((ms + f64::from(offset_min) * 60_000.0) / DAY_MS).floor()
}

fn weekday_short(day: f64, locale: &str) -> &'static str {
    let dow = (day + 4.0).rem_euclid(7.0) as usize;
    if locale.to_ascii_lowercase().starts_with("vi") {
        ["CN", "Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7"][dow]
    } else {
        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][dow]
    }
}

pub fn reset_label(at: f64, now_ms: f64, locale: &str, offset_min: impl Fn(f64) -> i32) -> String {
    let at_off = offset_min(at);
    let local = at + f64::from(at_off) * 60_000.0;
    let mins = (local.rem_euclid(DAY_MS) / 60_000.0).floor() as i64;
    let time = format!("{:02}:{:02}", mins / 60, mins % 60);
    let day = local_day(at, at_off);
    if day == local_day(now_ms, offset_min(now_ms)) {
        return time;
    }
    format!("{} {time}", weekday_short(day, locale))
}
