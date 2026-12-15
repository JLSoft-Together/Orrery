use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::num::write_f64;
use crate::derive::rail::RailCluster;
use crate::entities::dir_key;
use crate::js::js_trim;
use crate::search::fuzzy::fuzzy_score;

pub const MRU_KEY: &str = "ccm.workspace.projectMru";
pub const MRU_LIMIT: usize = 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MruEntry {
    pub dir: String,
    #[serde(serialize_with = "write_f64")]
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEntry {
    pub key: String,
    pub dir: String,
    pub name: String,
    pub branch: Option<String>,
    pub tabs: usize,
    pub tab_keys: Vec<String>,
    pub needs: usize,
    pub failed: usize,
    pub live: bool,
    pub active: bool,
    pub favorite: bool,
    #[serde(serialize_with = "write_f64")]
    pub used_at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectHit {
    pub entry: ProjectEntry,
    pub name: Vec<usize>,
    pub dir: Vec<usize>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FavoriteDir {
    pub dir: String,
    pub label: Option<String>,
}

fn dir_name(dir: &str) -> String {
    dir.split(['/', '\\']).rfind(|s| !s.is_empty()).unwrap_or(dir).to_string()
}

pub fn read_mru(raw: Option<&str>) -> Vec<MruEntry> {
    let Some(Value::Array(items)) = raw.map_or(Some(Value::Array(Vec::new())), |r| serde_json::from_str(r).ok()) else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|v| {
            let dir = v.get("dir")?.as_str()?.to_string();
            let at = v.get("at")?.as_f64()?;
            Some(MruEntry { dir, at })
        })
        .collect()
}

pub fn touch_mru(list: &[MruEntry], dir: &str, at: f64) -> Vec<MruEntry> {
    let key = dir_key(dir);
    let mut out = vec![MruEntry { dir: dir.to_string(), at }];
    out.extend(list.iter().filter(|x| dir_key(&x.dir) != key).cloned());
    out.truncate(MRU_LIMIT);
    out
}

pub fn drop_mru(list: &[MruEntry], dir: &str) -> Vec<MruEntry> {
    let key = dir_key(dir);
    list.iter().filter(|x| dir_key(&x.dir) != key).cloned().collect()
}

pub fn project_entries(clusters: &[RailCluster], mru: &[MruEntry], favorites: &[FavoriteDir]) -> Vec<ProjectEntry> {
    let mut list: Vec<ProjectEntry> = Vec::new();
    let mut by_key: HashMap<String, usize> = HashMap::new();
    let add = |list: &mut Vec<ProjectEntry>, by_key: &mut HashMap<String, usize>, dir: &str, name: String| -> usize {
        let key = dir_key(dir);
        if let Some(i) = by_key.get(&key) {
            return *i;
        }
        list.push(ProjectEntry { key: key.clone(), dir: dir.to_string(), name, branch: None, tabs: 0, tab_keys: Vec::new(), needs: 0, failed: 0, live: false, active: false, favorite: false, used_at: 0.0 });
        by_key.insert(key, list.len() - 1);
        list.len() - 1
    };
    for c in clusters {
        let Some(root) = c.root.as_deref().filter(|r| !r.is_empty()) else { continue };
        let name = if c.name.is_empty() { dir_name(root) } else { c.name.clone() };
        let i = add(&mut list, &mut by_key, root, name);
        let e = &mut list[i];
        e.tabs = c.tab_keys.len();
        e.branch = c.checkouts.iter().find(|k| k.active).or(c.checkouts.first()).and_then(|k| k.branch.clone());
        e.tab_keys = c.tab_keys.clone();
        e.needs = c.needs;
        e.failed = c.failed;
        e.live = c.live;
        e.active = c.active;
        for h in &c.history {
            by_key.entry(dir_key(h)).or_insert(i);
        }
    }
    for m in mru {
        let i = match by_key.get(&dir_key(&m.dir)) {
            Some(i) => *i,
            None => add(&mut list, &mut by_key, &m.dir, dir_name(&m.dir)),
        };
        list[i].used_at = list[i].used_at.max(m.at);
    }
    for f in favorites {
        let i = match by_key.get(&dir_key(&f.dir)) {
            Some(i) => *i,
            None => add(&mut list, &mut by_key, &f.dir, f.label.clone().filter(|l| !l.is_empty()).unwrap_or_else(|| dir_name(&f.dir))),
        };
        list[i].favorite = true;
    }
    let mut ranked: Vec<(usize, ProjectEntry)> = list.into_iter().enumerate().collect();
    ranked.sort_by(|a, b| b.1.used_at.total_cmp(&a.1.used_at).then(a.0.cmp(&b.0)));
    ranked.into_iter().map(|(_, e)| e).collect()
}

pub fn filter_projects(entries: &[ProjectEntry], query: &str) -> Vec<ProjectHit> {
    let q = js_trim(query);
    if q.is_empty() {
        return entries.iter().map(|e| ProjectHit { entry: e.clone(), name: Vec::new(), dir: Vec::new() }).collect();
    }
    let mut out: Vec<(ProjectHit, f64)> = Vec::new();
    for e in entries {
        let bonus = if e.tabs > 0 { 2.0 } else { 0.0 };
        let by_name = fuzzy_score(q, &e.name);
        let by_dir = fuzzy_score(q, &e.dir);
        match (by_name, by_dir) {
            (Some(n), d) if d.as_ref().is_none_or(|d| n.score + 20.0 >= d.score) => {
                out.push((ProjectHit { entry: e.clone(), name: n.positions, dir: Vec::new() }, n.score + 20.0 + bonus));
            }
            (_, Some(d)) => out.push((ProjectHit { entry: e.clone(), name: Vec::new(), dir: d.positions }, d.score + bonus)),
            _ => {}
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.entry.used_at.total_cmp(&a.0.entry.used_at)));
    out.into_iter().map(|(h, _)| h).collect()
}

pub fn landing_tab(tab_keys: &[String], focused_at: impl Fn(&str) -> f64) -> Option<String> {
    let mut best: Option<&String> = None;
    let mut top = -1.0;
    for k in tab_keys {
        let at = focused_at(k);
        if at > top {
            top = at;
            best = Some(k);
        }
    }
    best.cloned()
}
