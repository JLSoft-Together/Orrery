use std::collections::{BTreeMap, BTreeSet};

use core_store::resources::{ResKind, ResourceReport, ServerRes, SessionRes};
use serde::Serialize;

use crate::remote::ser_num;

pub const RES_BUSY_GUARD_MS: f64 = 2.0 * 60_000.0;
pub const RES_TABS: [&str; 4] = ["sessions", "servers", "daemons", "ports"];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortRow {
    pub key: String,
    #[serde(serialize_with = "ser_num")]
    pub port: f64,
    pub address: String,
    #[serde(serialize_with = "ser_num")]
    pub established: f64,
    #[serde(serialize_with = "ser_num")]
    pub pid: f64,
    pub name: String,
    pub server: Option<ServerRes>,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SpanUnit {
    Min,
    Hm,
    Dh,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SpanParts {
    pub unit: SpanUnit,
    #[serde(serialize_with = "ser_num")]
    pub a: f64,
    #[serde(serialize_with = "ser_num")]
    pub b: f64,
}

pub fn is_daemon_kind(kind: ResKind) -> bool {
    matches!(kind, ResKind::Daemon | ResKind::Emulator)
}

pub fn is_busy_daemon(kind: ResKind, last_busy_at: Option<f64>, now: f64) -> bool {
    kind == ResKind::Daemon && last_busy_at.is_some_and(|t| now - t < RES_BUSY_GUARD_MS)
}

pub fn port_rows(report: Option<&ResourceReport>) -> Vec<PortRow> {
    let Some(report) = report else { return Vec::new() };
    let mut rows = Vec::new();
    for s in &report.servers {
        for p in &s.ports {
            rows.push(PortRow {
                key: format!("{}:{}", s.pid, p.port),
                port: p.port as f64,
                address: p.address.clone(),
                established: p.established as f64,
                pid: s.pid as f64,
                name: s.name.clone(),
                server: Some(s.clone()),
                session_id: s.session_id.clone(),
            });
        }
    }
    for o in report.outside.iter().flatten() {
        for p in &o.ports {
            rows.push(PortRow {
                key: format!("{}:{}", o.pid, p.port),
                port: p.port as f64,
                address: p.address.clone(),
                established: p.established as f64,
                pid: o.pid as f64,
                name: o.name.clone(),
                server: None,
                session_id: None,
            });
        }
    }
    rows.sort_by(|a, b| a.server.is_none().cmp(&b.server.is_none()).then(a.port.total_cmp(&b.port)));
    rows
}

fn group_digits(int: &str, sep: char) -> String {
    let n = int.len();
    let mut out = String::with_capacity(n + n / 3);
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (n - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

pub(crate) fn format_number(x: f64, max_fraction: usize, locale: &str) -> String {
    let (group, decimal) = if locale.starts_with("vi") { ('.', ',') } else { (',', '.') };
    let scale = 10f64.powi(max_fraction as i32);
    let rounded = (x * scale).round() / scale;
    let text = format!("{rounded:.max_fraction$}");
    let (int, frac) = text.split_once('.').unwrap_or((&text, ""));
    let frac = frac.trim_end_matches('0');
    let int = group_digits(int, group);
    if frac.is_empty() {
        int
    } else {
        format!("{int}{decimal}{frac}")
    }
}

pub fn format_bytes(bytes: Option<f64>, locale: &str) -> String {
    let Some(bytes) = bytes else { return "-".into() };
    let gb = bytes / 1024f64.powi(3);
    if gb >= 1.0 {
        format!("{} GB", format_number(gb, 1, locale))
    } else {
        format!("{} MB", format_number(bytes / 1024f64.powi(2), 0, locale))
    }
}

pub fn format_cpu(pct: Option<f64>, locale: &str) -> String {
    let Some(pct) = pct else { return "-".into() };
    format!("{} %", format_number(pct, if pct < 10.0 { 1 } else { 0 }, locale))
}

pub fn span_parts(ms: f64) -> SpanParts {
    let min = (ms / 60_000.0).floor().max(0.0);
    if min < 60.0 {
        return SpanParts { unit: SpanUnit::Min, a: min, b: 0.0 };
    }
    let h = (min / 60.0).floor();
    if h < 48.0 {
        return SpanParts { unit: SpanUnit::Hm, a: h, b: min % 60.0 };
    }
    SpanParts { unit: SpanUnit::Dh, a: (h / 24.0).floor(), b: h % 24.0 }
}

pub fn local_url(port: u64) -> String {
    format!("http://localhost:{port}")
}

pub fn conflict_key(session_id: &str, port: u64, at: u64) -> String {
    format!("{session_id}|{port}|{at}")
}

#[derive(Debug, Default)]
pub struct ResourcesView {
    report: Option<ResourceReport>,
    dismissed: BTreeSet<String>,
    pub open: bool,
    pub tab: String,
    pub only_forgotten: bool,
    pub focus_port: Option<u64>,
}

impl ResourcesView {
    pub fn new() -> ResourcesView {
        ResourcesView { tab: "sessions".into(), ..ResourcesView::default() }
    }

    pub fn set(&mut self, next: Option<ResourceReport>) {
        self.report = next;
    }

    pub fn set_value(&mut self, next: &serde_json::Value) {
        self.report = serde_json::from_value(next.clone()).ok();
    }

    pub fn report(&self) -> Option<&ResourceReport> {
        self.report.as_ref()
    }

    pub fn forgotten(&self) -> u64 {
        self.report.as_ref().map_or(0, |r| r.totals.forgotten)
    }

    pub fn by_session(&self) -> BTreeMap<&str, &SessionRes> {
        self.report.iter().flat_map(|r| r.sessions.iter()).map(|s| (s.session_id.as_str(), s)).collect()
    }

    pub fn conflicts(&self) -> Vec<&core_store::resources::PortConflict> {
        self.report
            .iter()
            .flat_map(|r| r.conflicts.iter().flatten())
            .filter(|c| !self.dismissed.contains(&conflict_key(&c.session_id, c.port, c.at)))
            .collect()
    }

    pub fn dismiss_conflict(&mut self, session_id: &str, port: u64, at: u64) {
        self.dismissed.insert(conflict_key(session_id, port, at));
    }

    pub fn show(&mut self, tab: Option<&str>, port: Option<u64>) {
        if let Some(t) = tab {
            self.tab = t.to_string();
        }
        self.focus_port = port;
        if port.is_some() {
            self.only_forgotten = false;
        }
        self.open = true;
    }
}
