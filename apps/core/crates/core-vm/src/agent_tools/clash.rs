use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::touches::{TouchIndex, TouchState};
use crate::collate::locale_compare;
use crate::remote::ser_num;

pub const IGNORED_KEY: &str = "ccm.clash.ignored";
pub const MAX_IGNORED: usize = 200;
pub const TIP_FILES: usize = 3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClashPeer {
    pub terminal_id: String,
    pub name: String,
    #[serde(serialize_with = "ser_num")]
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clash {
    pub file_key: String,
    pub path: String,
    pub peers: Vec<ClashPeer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cross: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cross_project: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IgnoredFile {
    pub key: String,
    pub ids: Vec<String>,
}

pub fn clash_key(file_key: &str, id_a: &str, id_b: &str) -> String {
    if id_a < id_b {
        format!("{file_key}|{id_a}|{id_b}")
    } else {
        format!("{file_key}|{id_b}|{id_a}")
    }
}

pub fn clash_list(index: &TouchIndex) -> Vec<Clash> {
    let mut out: Vec<Clash> = index
        .files
        .iter()
        .filter(|(_, info)| info.state == TouchState::Conflict)
        .filter_map(|(key, info)| {
            let peers: Vec<ClashPeer> = info.touches.iter().filter(|t| t.kind == "edit").map(|t| ClashPeer { terminal_id: t.terminal_id.clone(), name: t.name.clone(), at: t.at }).collect();
            (peers.len() >= 2).then(|| Clash { file_key: key.clone(), path: info.path.clone(), peers, cross: None, cross_project: None })
        })
        .collect();
    out.sort_by(|a, b| locale_compare(&a.file_key, &b.file_key));
    out
}

pub fn clashes_by_terminal(list: &[Clash]) -> BTreeMap<String, Vec<Clash>> {
    let mut out: BTreeMap<String, Vec<Clash>> = BTreeMap::new();
    for c in list {
        for p in &c.peers {
            out.entry(p.terminal_id.clone()).or_default().push(c.clone());
        }
    }
    out
}

pub fn pair_keys(c: &Clash, turn_key: &dyn Fn(&str) -> String) -> Vec<String> {
    let ids: Vec<&str> = c.peers.iter().map(|p| p.terminal_id.as_str()).collect::<BTreeSet<_>>().into_iter().collect();
    let mut keys = Vec::new();
    for i in 0..ids.len() {
        for j in i + 1..ids.len() {
            keys.push(format!("{}|{}|{}", clash_key(&c.file_key, ids[i], ids[j]), turn_key(ids[i]), turn_key(ids[j])));
        }
    }
    keys
}

pub fn new_clashes(prev: &BTreeSet<String>, next: &[Clash], turn_key: &dyn Fn(&str) -> String) -> Vec<Clash> {
    next.iter().filter(|c| pair_keys(c, turn_key).iter().any(|k| !prev.contains(k))).cloned().collect()
}

pub fn others_of(c: &Clash, terminal_id: &str) -> Vec<ClashPeer> {
    c.peers.iter().filter(|p| p.terminal_id != terminal_id).cloned().collect()
}

fn norm(p: &str) -> String {
    p.replace('\\', "/").trim_end_matches('/').to_string()
}

pub fn rel_path(path: &str, cwd: Option<&str>, path_key: &dyn Fn(&str) -> String) -> String {
    let n = norm(path);
    if let Some(cwd) = cwd.filter(|c| !c.is_empty() && is_under(path, c, path_key)) {
        let base = norm(cwd).encode_utf16().count() + 1;
        let units: Vec<u16> = n.encode_utf16().collect();
        return String::from_utf16_lossy(units.get(base..).unwrap_or(&[]));
    }
    n.rfind('/').map_or(n.clone(), |i| n[i + 1..].to_string())
}

pub fn is_under(path: &str, dir: &str, path_key: &dyn Fn(&str) -> String) -> bool {
    let root = path_key(dir).trim_end_matches('/').to_string();
    path_key(path).starts_with(&format!("{root}/"))
}

pub fn summarize<T: Clone>(items: &[T], max: usize) -> (Vec<T>, usize) {
    (items.iter().take(max).cloned().collect(), items.len().saturating_sub(max))
}

pub fn add_ignored(list: &[IgnoredFile], entry: IgnoredFile, max: usize) -> Vec<IgnoredFile> {
    let mut next: Vec<IgnoredFile> = list.iter().filter(|x| x.key != entry.key).cloned().collect();
    next.push(entry);
    if next.len() > max {
        next.drain(..next.len() - max);
    }
    next
}

pub fn remove_ignored(list: &[IgnoredFile], key: &str) -> Vec<IgnoredFile> {
    list.iter().filter(|x| x.key != key).cloned().collect()
}

pub fn prune_ignored(list: &[IgnoredFile], alive: &dyn Fn(&str) -> bool) -> Vec<IgnoredFile> {
    list.iter().filter(|x| x.ids.iter().any(|id| alive(id))).cloned().collect()
}

pub fn parse_ignored(raw: Option<&str>) -> Vec<IgnoredFile> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw) else { return Vec::new() };
    let all: Vec<IgnoredFile> = list
        .iter()
        .filter_map(|x| {
            let key = x.get("key")?.as_str()?;
            let ids = x.get("ids")?.as_array()?;
            Some(IgnoredFile { key: key.to_string(), ids: ids.iter().filter_map(|i| i.as_str().map(String::from)).collect() })
        })
        .collect();
    let skip = all.len().saturating_sub(MAX_IGNORED);
    all.into_iter().skip(skip).collect()
}

pub fn serialize_ignored(list: &[IgnoredFile]) -> String {
    serde_json::to_string(list).unwrap_or_else(|_| "[]".into())
}
