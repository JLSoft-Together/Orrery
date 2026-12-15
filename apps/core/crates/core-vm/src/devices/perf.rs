use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::derive::local::civil_from_days;
use crate::js::js_num;
use crate::update::state::to_fixed;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerfFrames {
    pub total: f64,
    pub janky: f64,
    pub janky_pct: f64,
    pub p50: Option<f64>,
    pub p90: Option<f64>,
    pub p95: Option<f64>,
    pub p99: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerfMemory {
    pub total_pss: f64,
    pub java_heap: Option<f64>,
    pub native_heap: Option<f64>,
    pub graphics: Option<f64>,
    pub total_rss: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerfColdStart {
    pub total_ms: Option<f64>,
    pub wait_ms: Option<f64>,
    pub launch_state: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerfSample {
    pub id: String,
    pub at: f64,
    pub pkg: String,
    pub device: String,
    pub kind: String,
    pub frames: Option<PerfFrames>,
    pub memory: Option<PerfMemory>,
    pub cold_start: Option<PerfColdStart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since_reset_ms: Option<f64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PerfMetric {
    JankyPct,
    P50,
    P90,
    P95,
    P99,
    TotalPss,
    JavaHeap,
    NativeHeap,
    Graphics,
    ColdTotal,
    ColdWait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PerfUnit {
    Pct,
    Ms,
    Kb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PerfTrend {
    Better,
    Worse,
    Same,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PerfGroup {
    Frames,
    Memory,
    Cold,
}

pub const PERF_METRICS: [(PerfMetric, PerfUnit, PerfGroup); 11] = [
    (PerfMetric::JankyPct, PerfUnit::Pct, PerfGroup::Frames),
    (PerfMetric::P50, PerfUnit::Ms, PerfGroup::Frames),
    (PerfMetric::P90, PerfUnit::Ms, PerfGroup::Frames),
    (PerfMetric::P95, PerfUnit::Ms, PerfGroup::Frames),
    (PerfMetric::P99, PerfUnit::Ms, PerfGroup::Frames),
    (PerfMetric::TotalPss, PerfUnit::Kb, PerfGroup::Memory),
    (PerfMetric::JavaHeap, PerfUnit::Kb, PerfGroup::Memory),
    (PerfMetric::NativeHeap, PerfUnit::Kb, PerfGroup::Memory),
    (PerfMetric::Graphics, PerfUnit::Kb, PerfGroup::Memory),
    (PerfMetric::ColdTotal, PerfUnit::Ms, PerfGroup::Cold),
    (PerfMetric::ColdWait, PerfUnit::Ms, PerfGroup::Cold),
];

pub fn metric_value(m: PerfMetric, s: &PerfSample) -> Option<f64> {
    let f = s.frames.as_ref();
    let mem = s.memory.as_ref();
    let c = s.cold_start.as_ref();
    match m {
        PerfMetric::JankyPct => f.map(|f| f.janky_pct),
        PerfMetric::P50 => f.and_then(|f| f.p50),
        PerfMetric::P90 => f.and_then(|f| f.p90),
        PerfMetric::P95 => f.and_then(|f| f.p95),
        PerfMetric::P99 => f.and_then(|f| f.p99),
        PerfMetric::TotalPss => mem.map(|m| m.total_pss),
        PerfMetric::JavaHeap => mem.and_then(|m| m.java_heap),
        PerfMetric::NativeHeap => mem.and_then(|m| m.native_heap),
        PerfMetric::Graphics => mem.and_then(|m| m.graphics),
        PerfMetric::ColdTotal => c.and_then(|c| c.total_ms),
        PerfMetric::ColdWait => c.and_then(|c| c.wait_ms),
    }
}

pub fn fmt_mb(kb: f64) -> String {
    format!("{} MB", to_fixed(kb / 1024.0, 1))
}

fn round(v: f64) -> String {
    js_num((v + 0.5).floor())
}

pub fn fmt_value(v: f64, unit: PerfUnit) -> String {
    match unit {
        PerfUnit::Pct => format!("{} %", to_fixed(v, 2)),
        PerfUnit::Ms => format!("{} ms", round(v)),
        PerfUnit::Kb => fmt_mb(v),
    }
}

pub fn fmt_delta(d: f64, unit: PerfUnit) -> String {
    let sign = if d > 0.0 {
        "+"
    } else if d < 0.0 {
        "\u{2212}"
    } else {
        "\u{b1}"
    };
    let a = d.abs();
    match unit {
        PerfUnit::Pct => format!("{sign}{} pt", to_fixed(a, 2)),
        PerfUnit::Ms => format!("{sign}{} ms", round(a)),
        PerfUnit::Kb => format!("{sign}{} MB", to_fixed(a / 1024.0, 1)),
    }
}

fn tolerance(unit: PerfUnit, base: f64) -> f64 {
    match unit {
        PerfUnit::Pct => 0.5,
        PerfUnit::Ms => 1.0,
        PerfUnit::Kb => 256f64.max(base * 0.01),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PerfCompareRow {
    pub key: PerfMetric,
    pub unit: PerfUnit,
    pub cur: f64,
    pub base: f64,
    pub delta: f64,
    pub trend: PerfTrend,
}

pub fn compare_samples(cur: &PerfSample, base: &PerfSample) -> Vec<PerfCompareRow> {
    let mut rows = Vec::new();
    for (key, unit, _) in PERF_METRICS {
        let (Some(a), Some(b)) = (metric_value(key, cur), metric_value(key, base)) else { continue };
        let delta = a - b;
        let trend = if delta.abs() < tolerance(unit, b) {
            PerfTrend::Same
        } else if delta < 0.0 {
            PerfTrend::Better
        } else {
            PerfTrend::Worse
        };
        rows.push(PerfCompareRow { key, unit, cur: a, base: b, delta, trend });
    }
    rows
}

fn shares_metric(a: &PerfSample, b: &PerfSample) -> bool {
    PERF_METRICS.iter().any(|(m, _, _)| metric_value(*m, a).is_some() && metric_value(*m, b).is_some())
}

pub fn default_base<'a>(samples: &'a [PerfSample], cur: &PerfSample) -> Option<&'a PerfSample> {
    let start = samples.iter().position(|s| s.id == cur.id).map_or(0, |i| i + 1);
    samples[start..].iter().find(|s| shares_metric(cur, s))
}

pub fn comparable<'a>(samples: &'a [PerfSample], cur: &PerfSample) -> Vec<&'a PerfSample> {
    samples.iter().filter(|s| s.id != cur.id && shares_metric(cur, s)).collect()
}

pub fn metric_label(m: PerfMetric) -> &'static str {
    match m {
        PerfMetric::JankyPct => "janky frames",
        PerfMetric::P50 => "frame p50",
        PerfMetric::P90 => "frame p90",
        PerfMetric::P95 => "frame p95",
        PerfMetric::P99 => "frame p99",
        PerfMetric::TotalPss => "total PSS",
        PerfMetric::JavaHeap => "Java heap",
        PerfMetric::NativeHeap => "native heap",
        PerfMetric::Graphics => "graphics",
        PerfMetric::ColdTotal => "cold start TotalTime",
        PerfMetric::ColdWait => "cold start WaitTime",
    }
}

fn trend_word(t: PerfTrend) -> &'static str {
    match t {
        PerfTrend::Better => "better",
        PerfTrend::Worse => "worse",
        PerfTrend::Same => "same",
    }
}

pub fn stamp(at: f64) -> String {
    let ms = at.floor() as i64;
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3_600_000, rem % 3_600_000 / 60_000)
}

pub fn perf_prompt(cur: &PerfSample, base: Option<&PerfSample>) -> String {
    let device = if cur.device.is_empty() { String::new() } else { format!(" on {}", cur.device) };
    let mut lines = vec![format!("Performance snapshot of {}{device} ({} UTC, measured by Orrery):", cur.pkg, stamp(cur.at))];
    if let Some(f) = &cur.frames {
        let pcs: Vec<String> = [("p50", f.p50), ("p90", f.p90), ("p95", f.p95), ("p99", f.p99)].iter().filter_map(|(k, v)| v.map(|v| format!("{k} {} ms", js_num(v)))).collect();
        let tail = if pcs.is_empty() { String::new() } else { format!(", {}", pcs.join(", ")) };
        lines.push(format!("- Frames: {} rendered, {} janky ({} %){tail}", js_num(f.total), js_num(f.janky), to_fixed(f.janky_pct, 2)));
    }
    if let Some(m) = &cur.memory {
        let mut parts = vec![format!("total PSS {}", fmt_mb(m.total_pss))];
        for (label, v) in [("Java heap", m.java_heap), ("native heap", m.native_heap), ("graphics", m.graphics)] {
            if let Some(v) = v {
                parts.push(format!("{label} {}", fmt_mb(v)));
            }
        }
        lines.push(format!("- Memory: {}", parts.join(", ")));
    }
    if let Some(c) = &cur.cold_start {
        let mut parts = Vec::new();
        if let Some(t) = c.total_ms {
            parts.push(format!("TotalTime {} ms", js_num(t)));
        }
        if let Some(w) = c.wait_ms {
            parts.push(format!("WaitTime {} ms", js_num(w)));
        }
        let state = c.launch_state.as_deref().filter(|s| !s.is_empty()).map_or(String::new(), |s| format!(" ({s})"));
        lines.push(format!("- Cold start (am start -W -S): {}{state}", parts.join(", ")));
    }
    if let Some(base) = base {
        let rows: Vec<PerfCompareRow> = compare_samples(cur, base).into_iter().filter(|r| r.trend != PerfTrend::Same).collect();
        lines.push(String::new());
        lines.push(if rows.is_empty() { format!("No notable change compared with {} UTC.", stamp(base.at)) } else { format!("Compared with {} UTC:", stamp(base.at)) });
        for r in &rows {
            lines.push(format!("- {}: {} \u{2192} {} ({}, {})", metric_label(r.key), fmt_value(r.base, r.unit), fmt_value(r.cur, r.unit), fmt_delta(r.delta, r.unit), trend_word(r.trend)));
        }
    }
    lines.join("\n")
}
