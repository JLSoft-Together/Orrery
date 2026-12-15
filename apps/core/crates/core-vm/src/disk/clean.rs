use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::time::DAY_MS;

pub const DAYS_KEY: &str = "ccm.diskCleanDays";
pub const FOLDERS_KEY: &str = "ccm.diskCleanFolders";
pub const DAYS_DEFAULT: f64 = 30.0;
pub const DAYS_MIN: f64 = 1.0;
pub const DAYS_MAX: f64 = 3650.0;
pub const SDK_IDS: [&str; 5] = ["sdk", "avd", "gradle_dists", "ios", "docker"];
pub const PROJECT_IDS: [&str; 2] = ["node_modules", "build"];
pub const ON_DEMAND: [&str; 1] = ["cache"];
pub const CLEAN_ONE_TAP: [&str; 6] = ["temp", "browser", "crash", "logs", "node_modules", "build"];

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanItem {
    pub path: String,
    pub size: f64,
    pub group: String,
    pub category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_touched: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restore: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unknown: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warn: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CategoryPick {
    pub id: String,
    pub preselect: bool,
}

pub fn js_number(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => str_number(s),
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        _ => f64::NAN,
    }
}

fn str_number(s: &str) -> f64 {
    let t = crate::js::js_trim(s);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u64::from_str_radix(hex, 16).map_or(f64::NAN, |n| n as f64);
    }
    if t.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) {
        t.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

pub fn clamp_days(v: &Value) -> f64 {
    let n = js_number(v);
    if !n.is_finite() {
        return DAYS_DEFAULT;
    }
    DAYS_MAX.min(DAYS_MIN.max((n + 0.5).floor()))
}

pub fn load_days(raw: Option<&str>) -> f64 {
    raw.map_or(DAYS_DEFAULT, |r| clamp_days(&Value::String(r.to_string())))
}

pub fn days_to_store(days: f64) -> String {
    format!("{}", clamp_days(&Value::from(days)) as i64)
}

pub fn load_folders(raw: Option<&str>) -> Vec<String> {
    let parsed: Value = serde_json::from_str(raw.unwrap_or("[]")).unwrap_or(Value::Null);
    parsed.as_array().map_or_else(Vec::new, |a| a.iter().filter_map(|x| x.as_str().filter(|s| !s.is_empty()).map(String::from)).take(50).collect())
}

pub fn folders_to_store(list: &[String]) -> String {
    serde_json::to_string(&list[..list.len().min(50)]).unwrap_or_default()
}

fn norm(p: &str) -> String {
    p.replace('\\', "/").trim_end_matches('/').to_lowercase()
}

pub fn under(child: &str, base: &str) -> bool {
    if child.is_empty() || base.is_empty() {
        return false;
    }
    let (c, b) = (norm(child), norm(base));
    c == b || c.starts_with(&format!("{b}/"))
}

pub fn lock_reason(item: &CleanItem, open: &[String]) -> Option<String> {
    if let Some(l) = item.locked.as_ref().filter(|l| !l.is_empty()) {
        return Some(l.clone());
    }
    let inside = |cwd: &str| item.project.as_deref().is_some_and(|p| !p.is_empty() && under(cwd, p)) || under(cwd, &item.path);
    open.iter().any(|c| inside(c)).then(|| "open".to_string())
}

pub fn is_stale(last_touched: Option<f64>, days: f64, now: f64) -> bool {
    last_touched.is_some_and(|t| now - t > days * DAY_MS)
}

pub fn pickable(item: &CleanItem, open: &[String]) -> bool {
    !matches!(item.action.as_deref(), Some("bin" | "command")) && lock_reason(item, open).is_none()
}

fn old_enough(i: &CleanItem, days: f64, now: f64) -> bool {
    let age_ok = if i.group == "system" { i.file != Some(true) } else { SDK_IDS.contains(&i.category.as_str()) || is_stale(i.last_touched, days, now) };
    age_ok && i.kind.as_deref() != Some("python") && i.hold != Some(true)
}

pub fn preselect(items: &[CleanItem], categories: &[CategoryPick], days: f64, now: f64, open: &[String]) -> BTreeSet<String> {
    let on: BTreeSet<&str> = categories.iter().filter(|c| c.preselect).map(|c| c.id.as_str()).collect();
    items.iter().filter(|i| on.contains(i.category.as_str()) && pickable(i, open) && old_enough(i, days, now)).map(|i| i.path.clone()).collect()
}

pub fn one_tap_items(items: &[CleanItem], days: f64, now: f64, open: &[String]) -> Vec<CleanItem> {
    items.iter().filter(|i| CLEAN_ONE_TAP.contains(&i.category.as_str()) && i.file != Some(true) && pickable(i, open) && old_enough(i, days, now)).cloned().collect()
}

pub fn in_project(path: &str, project: Option<&str>, dir: Option<&str>) -> bool {
    let Some(dir) = dir.filter(|d| !d.is_empty()) else { return true };
    under(path, dir) || project.is_some_and(|p| !p.is_empty() && (under(p, dir) || under(dir, p)))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OpenTerminal {
    pub cwd: Option<String>,
    pub status: Option<String>,
    pub ended_at: Value,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct OpenPane {
    pub cwd: Option<String>,
    pub running: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct OpenRun {
    pub cwd: String,
    pub live: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct OpenSources {
    pub terminals: Vec<OpenTerminal>,
    pub panes: Vec<OpenPane>,
    pub runs: Vec<OpenRun>,
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

pub fn open_roots(src: &OpenSources) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |p: Option<&str>| {
        if let Some(p) = p.filter(|p| !p.is_empty()) {
            if !out.iter().any(|o| norm(o) == norm(p)) {
                out.push(p.to_string());
            }
        }
    };
    for t in &src.terminals {
        if t.cwd.as_deref().is_some_and(|c| !c.is_empty()) && t.status.as_deref() != Some("stale") && !truthy(&t.ended_at) {
            add(t.cwd.as_deref());
        }
    }
    for p in &src.panes {
        if p.running {
            add(p.cwd.as_deref());
        }
    }
    for r in &src.runs {
        if r.live {
            add(Some(&r.cwd));
        }
    }
    out.truncate(500);
    out
}

pub fn base_name(p: &str) -> String {
    p.split(['\\', '/']).rfind(|s| !s.is_empty()).unwrap_or(p).to_string()
}

pub fn rel_to(p: &str, base: Option<&str>) -> String {
    let Some(base) = base.filter(|b| !b.is_empty() && under(p, b)) else { return p.to_string() };
    let cut = base.trim_end_matches(['\\', '/']).encode_utf16().count();
    let units: Vec<u16> = p.encode_utf16().collect();
    let rest = String::from_utf16_lossy(&units[cut.min(units.len())..]);
    let rest = rest.trim_start_matches(['\\', '/']);
    if rest.is_empty() { base_name(p) } else { rest.to_string() }
}

pub fn age_days(last_touched: Option<f64>, now: f64) -> Option<f64> {
    last_touched.map(|t| ((now - t) / DAY_MS).floor().max(0.0))
}
