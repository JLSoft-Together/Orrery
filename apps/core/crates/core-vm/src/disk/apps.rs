use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::collate::locale_compare;

pub const RAM_KILL_MAX: usize = 64;
pub const RAM_POLL_MS: u32 = 3000;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: Option<String>,
    pub version: Option<String>,
    pub installed_at: Option<f64>,
    pub size: Option<f64>,
    pub size_from: Option<String>,
    pub location: Option<String>,
    pub source: String,
    pub scope: String,
    pub arch: Option<String>,
    pub bundle_id: Option<String>,
    pub last_used: Option<f64>,
    pub uninstall: Option<String>,
    pub blocked: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSort {
    Size,
    Name,
    Date,
}

pub const APP_SORTS: [AppSort; 3] = [AppSort::Size, AppSort::Name, AppSort::Date];

pub fn filter_apps(apps: &[InstalledApp], query: &str, sort: AppSort) -> Vec<InstalledApp> {
    let q = crate::js::js_trim(query).to_lowercase();
    let mut list: Vec<InstalledApp> =
        if q.is_empty() { apps.to_vec() } else { apps.iter().filter(|a| format!("{} {}", a.name, a.publisher.as_deref().unwrap_or("")).to_lowercase().contains(&q)).cloned().collect() };
    let by_name = |a: &InstalledApp, b: &InstalledApp| locale_compare(&a.name, &b.name);
    match sort {
        AppSort::Name => list.sort_by(by_name),
        AppSort::Date => list.sort_by(|a, b| b.installed_at.unwrap_or(0.0).total_cmp(&a.installed_at.unwrap_or(0.0)).then_with(|| by_name(a, b))),
        AppSort::Size => list.sort_by(|a, b| b.size.unwrap_or(-1.0).total_cmp(&a.size.unwrap_or(-1.0)).then_with(|| by_name(a, b))),
    }
    list
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RamProc {
    pub pid: f64,
    pub ppid: f64,
    pub start: String,
    pub name: String,
    pub ram_bytes: Option<f64>,
    pub cpu: Option<f64>,
    pub tag: Option<String>,
    pub lock: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RamKillTarget {
    pub pid: f64,
    pub start: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RamGroup {
    pub key: String,
    pub name: String,
    pub ram_bytes: f64,
    pub cpu: Option<f64>,
    pub count: usize,
    pub tag: Option<String>,
    pub lock: Option<String>,
    pub targets: Vec<RamKillTarget>,
}

pub fn proc_base(name: &str) -> String {
    let t = crate::js::js_trim(name);
    let lower = t.to_ascii_lowercase();
    if lower.ends_with(".exe") { t[..t.len() - 4].to_string() } else { t.to_string() }
}

fn merge_lock(cur: &Option<String>, next: &str) -> String {
    let c = cur.as_deref();
    if c == Some("self") || next == "self" {
        "self".into()
    } else if c == Some("parent") || next == "parent" {
        "parent".into()
    } else {
        c.unwrap_or(next).to_string()
    }
}

pub fn group_ram(procs: &[RamProc]) -> Vec<RamGroup> {
    struct Acc {
        g: RamGroup,
        killable: Vec<RamProc>,
        order: usize,
    }
    let mut map: BTreeMap<String, Acc> = BTreeMap::new();
    for p in procs {
        let base = proc_base(&p.name);
        let name = if base.is_empty() { format!("{}", p.pid as i64) } else { base };
        let key = name.to_lowercase();
        let order = map.len();
        let acc = map.entry(key.clone()).or_insert_with(|| Acc { g: RamGroup { key, name, ram_bytes: 0.0, cpu: None, count: 0, tag: None, lock: None, targets: Vec::new() }, killable: Vec::new(), order });
        acc.g.count += 1;
        acc.g.ram_bytes += p.ram_bytes.unwrap_or(0.0);
        if let Some(c) = p.cpu {
            acc.g.cpu = Some(acc.g.cpu.unwrap_or(0.0) + c);
        }
        if let Some(t) = p.tag.as_deref().filter(|t| !t.is_empty()) {
            if t == "self" || acc.g.tag.is_none() {
                acc.g.tag = Some(t.to_string());
            }
        }
        if let Some(l) = p.lock.as_deref().filter(|l| !l.is_empty()) {
            acc.g.lock = Some(merge_lock(&acc.g.lock, l));
        } else if !p.start.is_empty() {
            acc.killable.push(p.clone());
        }
    }
    let mut list: Vec<Acc> = map.into_values().collect();
    list.sort_by_key(|a| a.order);
    let mut out: Vec<RamGroup> = list
        .into_iter()
        .map(|mut a| {
            if !matches!(a.g.lock.as_deref(), Some("self" | "parent")) {
                a.killable.sort_by(|x, y| y.ram_bytes.unwrap_or(0.0).total_cmp(&x.ram_bytes.unwrap_or(0.0)));
                a.g.targets = a.killable.iter().take(RAM_KILL_MAX).map(|p| RamKillTarget { pid: p.pid, start: p.start.clone() }).collect();
            }
            a.g
        })
        .collect();
    out.sort_by(|a, b| b.ram_bytes.partial_cmp(&a.ram_bytes).unwrap_or(Ordering::Equal));
    out
}

pub fn filter_ram<T: Clone>(rows: &[T], query: &str, name: impl Fn(&T) -> &str) -> Vec<T> {
    let q = crate::js::js_trim(query).to_lowercase();
    if q.is_empty() {
        return rows.to_vec();
    }
    rows.iter().filter(|r| name(r).to_lowercase().contains(&q)).cloned().collect()
}

pub fn ram_share(bytes: Option<f64>, total: f64) -> Option<f64> {
    let b = bytes?;
    if total == 0.0 || total.is_nan() {
        return None;
    }
    Some(((b / total) * 100.0).min(100.0))
}

pub fn format_pct(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(v) if v >= 10.0 => format!("{}%", (v + 0.5).floor() as i64),
        Some(v) => format!("{}%", super::map::to_fixed1(v)),
    }
}
