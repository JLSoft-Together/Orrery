use super::model::{RailCluster, RepoFacts};
use crate::entities::dir_key;
use crate::workspace::folder_name;

pub const MAX_RAIL_ORDER: usize = 200;
pub const PROJECT_TONES: u32 = 8;

pub trait Ordered {
    fn order_key(&self) -> &str;
    fn order_aliases(&self) -> &[String];
}

impl Ordered for RailCluster {
    fn order_key(&self) -> &str {
        &self.key
    }

    fn order_aliases(&self) -> &[String] {
        &self.aliases
    }
}

pub fn apply_order<T: Ordered>(clusters: Vec<T>, order: &[String]) -> Vec<T> {
    if order.is_empty() {
        return clusters;
    }
    let mut used = vec![false; clusters.len()];
    let mut pinned = Vec::new();
    for entry in order {
        let hit = clusters.iter().enumerate().position(|(i, x)| !used[i] && (x.order_key() == entry || x.order_aliases().iter().any(|a| a == entry)));
        if let Some(i) = hit {
            used[i] = true;
            pinned.push(i);
        }
    }
    let mut slots: Vec<Option<T>> = clusters.into_iter().map(Some).collect();
    let mut out: Vec<T> = pinned.iter().filter_map(|&i| slots[i].take()).collect();
    out.extend(slots.into_iter().flatten());
    out
}

pub fn pin_at(keys: &[String], from: usize, to: usize, order: &[String]) -> Option<Vec<String>> {
    let n = keys.len();
    if from == to || from >= n || to >= n {
        return None;
    }
    let mut uniq = keys.to_vec();
    uniq.sort();
    uniq.dedup();
    if uniq.len() != n {
        return None;
    }
    let mut moved = keys.to_vec();
    let item = moved.remove(from);
    moved.insert(to, item);
    let prefix: Vec<String> = moved[..=to].to_vec();
    let mut next = prefix.clone();
    next.extend(order.iter().filter(|o| !prefix.contains(o)).cloned());
    if next.len() <= MAX_RAIL_ORDER {
        return Some(next);
    }
    let mut i = next.len();
    while i > 0 && next.len() > MAX_RAIL_ORDER {
        i -= 1;
        if !keys.contains(&next[i]) {
            next.remove(i);
        }
    }
    next.truncate(MAX_RAIL_ORDER);
    Some(next)
}

pub fn project_tone(key: &str) -> u32 {
    let mut h: u32 = 0;
    for u in key.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(u32::from(u));
    }
    h % PROJECT_TONES
}

pub fn main_checkout(common: &str) -> Option<String> {
    if folder_name(common) != ".git" {
        return None;
    }
    let i = common.rfind(['/', '\\'])?;
    (i > 0).then(|| common[..i].to_string())
}

pub fn repo_facts(top: &str, repo: bool, common: Option<&str>) -> RepoFacts {
    if !repo {
        return RepoFacts { key: format!("plain:{}", dir_key(top)), top: top.to_string(), main: None, repo: false };
    }
    match common.filter(|c| !c.is_empty()) {
        None => RepoFacts { key: format!("repo:{}", dir_key(top)), top: top.to_string(), main: Some(top.to_string()), repo: true },
        Some(c) => RepoFacts { key: format!("repo:{}", dir_key(c)), top: top.to_string(), main: main_checkout(c), repo: true },
    }
}
