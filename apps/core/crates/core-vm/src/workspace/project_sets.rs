use std::fmt;
use std::marker::PhantomData;

use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::disk::time::civil_from_days;
use crate::entities::dir_key;
use crate::js::{cut_utf16, js_trim};

pub const SETS_KEY: &str = "ccm.projectSets.v1";
pub const DAYS_KEY: &str = "ccm.projectDays.v1";
pub const DISMISS_KEY: &str = "ccm.projectSetsDismissed.v1";
pub const SUGGEST_MIN_DAYS: usize = 3;
pub const KEEP_DAYS: usize = 30;
pub const MAX_SETS: usize = 8;
pub const MAX_ITEMS: usize = 6;
const NAME_MAX: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ordered<V>(pub Vec<(String, V)>);

impl<V> Ordered<V> {
    pub fn get(&self, k: &str) -> Option<&V> {
        self.0.iter().find(|(x, _)| x == k).map(|(_, v)| v)
    }
}

impl<V: Serialize> Serialize for Ordered<V> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in &self.0 {
            m.serialize_entry(k, v)?;
        }
        m.end()
    }
}

struct OrderedVisitor<V>(PhantomData<V>);

impl<'de, V: Deserialize<'de>> Visitor<'de> for OrderedVisitor<V> {
    type Value = Ordered<V>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("map")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
        let mut out: Vec<(String, V)> = Vec::new();
        while let Some((k, v)) = a.next_entry::<String, V>()? {
            match out.iter_mut().find(|(x, _)| *x == k) {
                Some(slot) => slot.1 = v,
                None => out.push((k, v)),
            }
        }
        Ok(Ordered(out))
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for Ordered<V> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_map(OrderedVisitor(PhantomData))
    }
}

pub type ProjectDays = Ordered<Ordered<String>>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSetItem {
    pub root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSet {
    pub id: String,
    pub name: String,
    pub items: Vec<ProjectSetItem>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PairSuggestion {
    pub a: String,
    pub b: String,
    pub days: usize,
}

pub fn day_of(utc_ms: i64, offset_min: i32) -> String {
    let local = utc_ms + i64::from(offset_min) * 60_000;
    let (y, m, d) = civil_from_days(local.div_euclid(86_400_000));
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn record_day(days: &ProjectDays, day: &str, roots: &[String]) -> (ProjectDays, bool) {
    let mut today: Vec<(String, String)> = days.get(day).map(|d| d.0.clone()).unwrap_or_default();
    let mut changed = false;
    for root in roots {
        let key = dir_key(root);
        if !key.is_empty() && !today.iter().any(|(k, v)| *k == key && !v.is_empty()) {
            match today.iter_mut().find(|(k, _)| *k == key) {
                Some(slot) => slot.1 = root.clone(),
                None => today.push((key, root.clone())),
            }
            changed = true;
        }
    }
    if !changed {
        return (days.clone(), false);
    }
    let mut next = days.0.clone();
    match next.iter_mut().find(|(k, _)| k == day) {
        Some(slot) => slot.1 = Ordered(today),
        None => next.push((day.to_string(), Ordered(today))),
    }
    let mut names: Vec<String> = next.iter().map(|(k, _)| k.clone()).collect();
    names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    let keep: Vec<String> = names.split_off(names.len().saturating_sub(KEEP_DAYS));
    next.retain(|(k, _)| keep.contains(k));
    (Ordered(next), true)
}

pub fn pair_key(a: &str, b: &str) -> String {
    let mut v = [dir_key(a), dir_key(b)];
    v.sort_by(|x, y| x.encode_utf16().cmp(y.encode_utf16()));
    v.join("|")
}

pub fn suggest_pairs(days: &ProjectDays, sets: &[ProjectSet], dismissed: &[String], min_days: usize) -> Vec<PairSuggestion> {
    let mut counts: Vec<(String, PairSuggestion)> = Vec::new();
    for (_, day) in &days.0 {
        let roots: Vec<&String> = day.0.iter().map(|(_, v)| v).collect();
        for i in 0..roots.len() {
            for j in i + 1..roots.len() {
                let k = pair_key(roots[i], roots[j]);
                match counts.iter_mut().find(|(x, _)| *x == k) {
                    Some((_, p)) => p.days += 1,
                    None => counts.push((k, PairSuggestion { a: roots[i].clone(), b: roots[j].clone(), days: 1 })),
                }
            }
        }
    }
    let covered = |a: &str, b: &str| {
        let (ka, kb) = (dir_key(a), dir_key(b));
        sets.iter().any(|s| {
            let keys: Vec<String> = s.items.iter().map(|i| dir_key(&i.root)).collect();
            keys.contains(&ka) && keys.contains(&kb)
        })
    };
    let mut out: Vec<(String, PairSuggestion)> = counts.into_iter().filter(|(k, v)| v.days >= min_days && !dismissed.contains(k) && !covered(&v.a, &v.b)).collect();
    out.sort_by(|(kx, x), (ky, y)| y.days.cmp(&x.days).then_with(|| crate::collate::locale_compare(&pair_key(&x.a, &x.b), &pair_key(&y.a, &y.b))).then_with(|| kx.cmp(ky)));
    out.into_iter().map(|(_, v)| v).collect()
}

pub fn folder_name(path: &str) -> String {
    path.split(['/', '\\']).rfind(|s| !s.is_empty()).unwrap_or(path).to_string()
}

pub fn suggested_name(roots: &[String]) -> String {
    roots.iter().map(|r| folder_name(r)).collect::<Vec<_>>().join(" + ")
}

pub fn add_set(sets: &[ProjectSet], name: &str, items: &[ProjectSetItem], now_iso: &str, id: &str) -> Option<Vec<ProjectSet>> {
    let mut seen: Vec<String> = Vec::new();
    let mut kept: Vec<ProjectSetItem> = Vec::new();
    for i in items {
        let k = dir_key(&i.root);
        if k.is_empty() || seen.contains(&k) {
            continue;
        }
        seen.push(k);
        kept.push(i.clone());
    }
    if kept.len() < 2 || kept.len() > MAX_ITEMS || sets.len() >= MAX_SETS {
        return None;
    }
    let trimmed = cut_utf16(js_trim(name), NAME_MAX);
    let name = if trimmed.is_empty() { suggested_name(&kept.iter().map(|i| i.root.clone()).collect::<Vec<_>>()) } else { trimmed.to_string() };
    let mut out = sets.to_vec();
    out.push(ProjectSet { id: id.to_string(), name, items: kept, created_at: now_iso.to_string() });
    Some(out)
}

pub fn remove_set(sets: &[ProjectSet], id: &str) -> Vec<ProjectSet> {
    sets.iter().filter(|s| s.id != id).cloned().collect()
}

pub fn set_layout(sets: &[ProjectSet], id: &str, root: &str, layout_id: Option<&str>) -> Vec<ProjectSet> {
    let key = dir_key(root);
    sets.iter()
        .map(|s| {
            if s.id != id {
                return s.clone();
            }
            let items = s.items.iter().map(|i| if dir_key(&i.root) == key { ProjectSetItem { root: i.root.clone(), layout_id: layout_id.filter(|l| !l.is_empty()).map(String::from) } } else { i.clone() }).collect();
            ProjectSet { items, ..s.clone() }
        })
        .collect()
}

pub fn clean_sets(raw: &Value) -> Vec<ProjectSet> {
    let Some(list) = raw.as_array() else { return Vec::new() };
    let mut out: Vec<ProjectSet> = Vec::new();
    for s in list {
        let (Some(id), Some(name), Some(items)) = (s.get("id").and_then(Value::as_str), s.get("name").and_then(Value::as_str), s.get("items").and_then(Value::as_array)) else { continue };
        let items: Vec<ProjectSetItem> = items
            .iter()
            .filter_map(|i| {
                let root = i.get("root").and_then(Value::as_str).filter(|r| !r.is_empty())?;
                Some((root, i.get("layoutId").and_then(Value::as_str).filter(|l| !l.is_empty())))
            })
            .take(MAX_ITEMS)
            .map(|(root, layout)| ProjectSetItem { root: root.to_string(), layout_id: layout.map(String::from) })
            .collect();
        if items.len() >= 2 {
            let created = s.get("createdAt").and_then(Value::as_str).unwrap_or("").to_string();
            out.push(ProjectSet { id: id.to_string(), name: cut_utf16(name, NAME_MAX).to_string(), items, created_at: created });
        }
    }
    out.truncate(MAX_SETS);
    out
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct GitSummary {
    pub branch: Option<String>,
    pub changed: f64,
    pub ahead: f64,
    pub behind: f64,
}

impl Default for GitSummary {
    fn default() -> Self {
        GitSummary { branch: None, changed: 0.0, ahead: 0.0, behind: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GitChipState {
    Clean,
    Dirty,
    Behind,
}

pub fn git_state(g: &GitSummary) -> GitChipState {
    if g.changed > 0.0 {
        GitChipState::Dirty
    } else if g.behind > 0.0 {
        GitChipState::Behind
    } else {
        GitChipState::Clean
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemPlan {
    #[serde(rename_all = "camelCase")]
    Layout { layout_id: String },
    Launch,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LayoutRef {
    pub id: String,
    pub open_on_start: bool,
}

pub fn plan_item(item: &ProjectSetItem, layouts: &[LayoutRef]) -> ItemPlan {
    let picked = item.layout_id.as_deref().and_then(|id| layouts.iter().find(|l| l.id == id));
    match picked.or_else(|| layouts.iter().find(|l| l.open_on_start)) {
        Some(l) => ItemPlan::Layout { layout_id: l.id.clone() },
        None => ItemPlan::Launch,
    }
}
