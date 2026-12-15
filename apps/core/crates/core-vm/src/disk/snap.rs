use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::map::DiskEntry;

pub const DISK_FREQS: [&str; 3] = ["off", "daily", "weekly"];
pub const DISK_SNAPSHOT_DEPTH: u32 = 4;
pub const DISK_SNAPSHOT_KEEP: u32 = 30;
pub const DISK_SNAPSHOT_TOP: u32 = 20;

pub fn is_disk_freq(v: &Value) -> bool {
    v.as_str().is_some_and(|s| DISK_FREQS.contains(&s))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SnapshotMeta {
    pub id: String,
    pub at: f64,
    pub bytes: f64,
    pub roots: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffRow {
    pub path: String,
    pub name: String,
    pub before: f64,
    pub after: f64,
    pub delta: f64,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Compare {
    pub base: SnapshotMeta,
    pub path: String,
    pub covered: bool,
    pub rows: Vec<DiffRow>,
    pub top: Vec<DiffRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScheduleLast {
    pub at: f64,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Schedule {
    pub freq: String,
    pub telegram: bool,
    pub last: Option<ScheduleLast>,
    pub running: bool,
    pub paused: bool,
}

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).filter(|n| n.is_finite()).unwrap_or(0.0)
}

fn meta_of(m: &Value) -> Option<SnapshotMeta> {
    let o = m.as_object()?;
    let id = o.get("id")?.as_str().filter(|s| !s.is_empty())?;
    let at = o.get("at")?.as_f64()?;
    let roots = o.get("roots").and_then(Value::as_array).map_or_else(Vec::new, |a| a.iter().filter_map(|r| r.as_str().map(String::from)).collect());
    Some(SnapshotMeta { id: id.to_string(), at, bytes: num(o.get("bytes")), roots })
}

pub fn clean_metas(raw: &Value) -> Vec<SnapshotMeta> {
    raw.as_array().map_or_else(Vec::new, |a| a.iter().filter_map(meta_of).collect())
}

fn clean_row(raw: &Value) -> Option<DiffRow> {
    let o = raw.as_object()?;
    let path = o.get("path")?.as_str()?.to_string();
    let state = o.get("state").and_then(Value::as_str).filter(|s| matches!(*s, "new" | "gone" | "changed" | "same")).unwrap_or("same");
    let (before, after) = (num(o.get("before")), num(o.get("after")));
    let name = o.get("name").and_then(Value::as_str).map_or_else(|| path.clone(), String::from);
    Some(DiffRow { path, name, before, after, delta: after - before, state: state.into() })
}

pub fn clean_compare(raw: &Value) -> Option<Compare> {
    let o = raw.as_object()?;
    let base = o.get("base").and_then(meta_of)?;
    let rows = |k: &str| o.get(k).and_then(Value::as_array).map_or_else(Vec::new, |a| a.iter().filter_map(clean_row).collect());
    Some(Compare { base, path: o.get("path").and_then(Value::as_str).unwrap_or("").to_string(), covered: o.get("covered") == Some(&Value::Bool(true)), rows: rows("rows"), top: rows("top") })
}

pub fn clean_schedule(raw: &Value) -> Option<Schedule> {
    let o = raw.as_object()?;
    let freq = o.get("freq").filter(|f| is_disk_freq(f))?.as_str()?.to_string();
    let last = o.get("last").and_then(Value::as_object).and_then(|l| Some(ScheduleLast { at: l.get("at")?.as_f64()?, ok: l.get("ok") == Some(&Value::Bool(true)) }));
    let flag = |k: &str| o.get(k) == Some(&Value::Bool(true));
    Some(Schedule { freq, telegram: flag("telegram"), last, running: flag("running"), paused: flag("paused") })
}

pub fn size_sign(delta: f64) -> &'static str {
    if delta > 0.0 {
        "up"
    } else if delta < 0.0 {
        "down"
    } else {
        "same"
    }
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffIndex {
    pub exact: BTreeMap<String, DiffRow>,
    pub folded: BTreeMap<String, DiffRow>,
}

pub fn index_rows(rows: &[DiffRow]) -> DiffIndex {
    let mut idx = DiffIndex::default();
    for r in rows {
        idx.exact.insert(r.path.clone(), r.clone());
        idx.folded.insert(r.path.to_lowercase(), r.clone());
    }
    idx
}

pub fn find_row<'a>(index: &'a DiffIndex, path: &str) -> Option<&'a DiffRow> {
    index.exact.get(path).or_else(|| index.folded.get(&path.to_lowercase()))
}

pub fn sort_by_delta(items: &[DiskEntry], index: &DiffIndex) -> Vec<DiskEntry> {
    let delta = |e: &DiskEntry| if e.dir { find_row(index, &e.path).map_or(0.0, |r| r.delta) } else { f64::NEG_INFINITY };
    let mut out = items.to_vec();
    out.sort_by(|a, b| {
        let d = delta(b) - delta(a);
        if d.is_nan() || d == 0.0 {
            b.size.total_cmp(&a.size)
        } else {
            d.total_cmp(&0.0)
        }
    });
    out
}
