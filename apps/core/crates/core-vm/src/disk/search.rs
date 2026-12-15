use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::time::{local_midnight, local_parts, local_to_utc, month_len, Offset, DAY_MS};
use crate::js::js_trim;

pub const SIZE_PRESETS: [f64; 3] = [100.0 * 1_048_576.0, 1_073_741_824.0, 10.0 * 1_073_741_824.0];
pub const OLD_MONTHS: [u32; 4] = [3, 6, 12, 24];
pub const BIG_MIN_DEFAULT: f64 = SIZE_PRESETS[0];
pub const SEARCH_LIMIT: u32 = 500;
pub const SEARCH_DEBOUNCE_MS: u32 = 120;
pub const DISK_KINDS: [&str; 7] = ["image", "video", "audio", "doc", "archive", "installer", "code"];
pub const DISK_SORTS: [&str; 3] = ["size", "name", "mtime"];
pub const DISK_MODES: [&str; 4] = ["browse", "search", "big", "old"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiskMode {
    Browse,
    Search,
    Big,
    Old,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DiskFilters {
    pub text: String,
    pub kind: String,
    pub min_size: Option<f64>,
    pub max_size: Option<f64>,
    pub after: Option<f64>,
    pub before: Option<f64>,
    pub only: String,
    pub scoped: bool,
    pub sort: String,
}

impl Default for DiskFilters {
    fn default() -> Self {
        DiskFilters { text: String::new(), kind: String::new(), min_size: None, max_size: None, after: None, before: None, only: String::new(), scoped: false, sort: "size".into() }
    }
}

pub fn default_filters() -> DiskFilters {
    DiskFilters::default()
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskSearchQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub under: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    pub limit: u32,
}

fn truthy(v: Option<f64>) -> bool {
    v.is_some_and(|n| n != 0.0 && !n.is_nan())
}

fn positive(v: Option<f64>) -> Option<f64> {
    v.filter(|n| *n > 0.0)
}

pub fn has_criteria(f: &DiskFilters) -> bool {
    !js_trim(&f.text).is_empty() || !f.kind.is_empty() || truthy(f.min_size) || truthy(f.max_size) || truthy(f.after) || truthy(f.before) || !f.only.is_empty()
}

pub fn months_ago(now: f64, months: i64, off: Offset) -> f64 {
    let p = local_parts(now as i64, off);
    let total = p.year * 12 + (p.month - 1) - months;
    let (y, m) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    let days = super::time::civil_days(y, m, 1) + p.day - 1;
    local_to_utc(days * 86_400_000 + p.rest_ms, off) as f64
}

pub struct SearchCtx<'a> {
    pub now: f64,
    pub path: &'a str,
    pub old_months: i64,
}

pub fn build_search_query(mode: DiskMode, f: &DiskFilters, ctx: &SearchCtx, off: Offset) -> Option<DiskSearchQuery> {
    if mode == DiskMode::Browse || (mode == DiskMode::Search && !has_criteria(f)) {
        return None;
    }
    let mut q = DiskSearchQuery { limit: SEARCH_LIMIT, ..DiskSearchQuery::default() };
    let text = js_trim(&f.text);
    if !text.is_empty() {
        q.query = Some(text.to_string());
    }
    if !f.kind.is_empty() {
        q.kind = Some(f.kind.clone());
    }
    q.max_size = positive(f.max_size);
    if f.scoped && !ctx.path.is_empty() {
        q.under = Some(ctx.path.to_string());
    }
    match mode {
        DiskMode::Big => {
            q.only = Some("file".into());
            q.sort = Some("size".into());
            q.min_size = Some(positive(f.min_size).unwrap_or(BIG_MIN_DEFAULT));
        }
        DiskMode::Old => {
            q.only = Some("file".into());
            q.sort = Some("size".into());
            q.before = Some(months_ago(ctx.now, ctx.old_months, off));
            q.min_size = positive(f.min_size);
        }
        _ => {
            q.min_size = positive(f.min_size);
            q.after = f.after.filter(|_| truthy(f.after));
            q.before = f.before.filter(|_| truthy(f.before));
            if !f.only.is_empty() {
                q.only = Some(f.only.clone());
            }
            q.sort = Some(f.sort.clone());
        }
    }
    Some(q)
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn js_year(y: i64) -> i64 {
    if (0..100).contains(&y) { 1900 + y } else { y }
}

pub fn date_to_ms(value: &str, end_of_day: bool, off: Offset) -> Option<f64> {
    let parts: Vec<&str> = value.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 || !parts.iter().all(|p| all_digits(p)) {
        return None;
    }
    let n: Vec<i64> = parts.iter().map(|p| p.parse().unwrap_or(0)).collect();
    let ms = local_midnight(js_year(n[0]), n[1], n[2], off) as f64;
    Some(if end_of_day { ms + DAY_MS } else { ms })
}

pub fn ms_to_date(ms: Option<f64>, end_of_day: bool, off: Offset) -> String {
    let Some(ms) = ms.filter(|m| *m != 0.0 && !m.is_nan()) else { return String::new() };
    let at = if end_of_day { ms - DAY_MS } else { ms };
    let p = local_parts(at as i64, off);
    format!("{:04}-{:02}-{:02}", p.year, p.month, p.day)
}

fn is_vi(locale: &str) -> bool {
    locale.to_lowercase().starts_with("vi")
}

pub fn date_pattern(locale: &str) -> &'static str {
    if is_vi(locale) { "dd/mm/yyyy" } else { "yyyy-mm-dd" }
}

pub fn format_date_input(ms: Option<f64>, locale: &str, end_of_day: bool, off: Offset) -> String {
    let iso = ms_to_date(ms, end_of_day, off);
    if iso.is_empty() || !is_vi(locale) {
        return iso;
    }
    let p: Vec<&str> = iso.split('-').collect();
    format!("{}/{}/{}", p[2], p[1], p[0])
}

fn num(s: &str) -> i64 {
    s.parse().unwrap_or(0)
}

pub fn parse_date_input(value: &str, locale: &str, end_of_day: bool, off: Offset) -> Option<f64> {
    let raw = js_trim(value);
    let (y, m, d) = if let Some(t) = split_iso(raw) {
        t
    } else if let Some((a, b, c)) = split_slash(raw) {
        (c, if is_vi(locale) { b } else { a }, if is_vi(locale) { a } else { b })
    } else {
        return None;
    };
    if !(1..=12).contains(&m) || d < 1 || d > month_len(y, m) || (0..100).contains(&y) {
        return None;
    }
    let ms = local_midnight(y, m, d, off) as f64;
    Some(if end_of_day { ms + DAY_MS } else { ms })
}

fn split_iso(raw: &str) -> Option<(i64, i64, i64)> {
    let p: Vec<&str> = raw.split('-').collect();
    if p.len() == 3 && p[0].len() == 4 && (1..=2).contains(&p[1].len()) && (1..=2).contains(&p[2].len()) && p.iter().all(|x| all_digits(x)) {
        Some((num(p[0]), num(p[1]), num(p[2])))
    } else {
        None
    }
}

fn split_slash(raw: &str) -> Option<(i64, i64, i64)> {
    let p: Vec<&str> = raw.split(['/', '.', '-']).collect();
    let seps: Vec<char> = raw.chars().filter(|c| matches!(c, '/' | '.' | '-')).collect();
    if p.len() == 3 && seps.len() == 2 && (1..=2).contains(&p[0].len()) && (1..=2).contains(&p[1].len()) && p[2].len() == 4 && p.iter().all(|x| all_digits(x)) {
        Some((num(p[0]), num(p[1]), num(p[2])))
    } else {
        None
    }
}

pub fn mb_to_bytes(mb: f64) -> Option<f64> {
    (mb.is_finite() && mb > 0.0).then(|| (mb * 1_048_576.0 + 0.5).floor())
}

pub fn short_path(p: &str, max: usize) -> String {
    let units: Vec<u16> = p.encode_utf16().collect();
    if units.len() <= max {
        return p.to_string();
    }
    let keep = max.saturating_sub(3);
    let head = (keep as f64 * 0.4).ceil() as usize;
    let tail = keep - head;
    format!("{}...{}", String::from_utf16_lossy(&units[..head]), String::from_utf16_lossy(&units[units.len() - tail..]))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FastVolume {
    pub mount: String,
    pub fs: String,
    pub kind: String,
    pub network: bool,
}

pub fn fast_scan_drive(v: &FastVolume) -> Option<String> {
    if v.network || v.fs != "NTFS" || (v.kind != "fixed" && v.kind != "removable") {
        return None;
    }
    let b = v.mount.as_bytes();
    let ok = (b.len() == 2 || (b.len() == 3 && (b[2] == b'\\' || b[2] == b'/'))) && b[0].is_ascii_alphabetic() && b[1] == b':';
    ok.then(|| (b[0] as char).to_ascii_uppercase().to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FastScanError {
    Declined,
    Unsupported,
    Busy,
    Failed,
}

pub fn fast_scan_error(error: Option<&str>) -> FastScanError {
    match error {
        Some("elevation-declined") => FastScanError::Declined,
        Some("unsupported" | "unavailable") => FastScanError::Unsupported,
        Some("busy") => FastScanError::Busy,
        _ => FastScanError::Failed,
    }
}

pub fn filters_from_json(v: &Value) -> DiskFilters {
    serde_json::from_value(v.clone()).unwrap_or_default()
}
