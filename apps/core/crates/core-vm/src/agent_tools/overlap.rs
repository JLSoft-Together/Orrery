use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutChanges {
    pub root: String,
    pub common: Option<String>,
    pub branch: Option<String>,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlapHit {
    pub root: String,
    pub branch: Option<String>,
    pub files: Vec<String>,
}

pub fn root_key(p: &str) -> String {
    p.trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase()
}

pub fn intersect(a: &[String], b: &[String]) -> Vec<String> {
    let set: HashSet<&String> = b.iter().collect();
    a.iter().filter(|f| set.contains(f)).cloned().collect()
}

fn utf16_sort(list: &mut [String]) {
    list.sort_by(|x, y| x.encode_utf16().cmp(y.encode_utf16()));
}

pub fn overlap_hits(checkouts: &[CheckoutChanges]) -> BTreeMap<String, Vec<OverlapHit>> {
    let mut order: Vec<String> = Vec::new();
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, c) in checkouts.iter().enumerate() {
        let Some(common) = c.common.as_deref().filter(|s| !s.is_empty()) else { continue };
        if c.files.is_empty() {
            continue;
        }
        let gk = root_key(common);
        let g = groups.entry(gk.clone()).or_insert_with(|| {
            order.push(gk.clone());
            Vec::new()
        });
        if !g.iter().any(|j| root_key(&checkouts[*j].root) == root_key(&c.root)) {
            g.push(i);
        }
    }
    let mut out = BTreeMap::new();
    for gk in &order {
        let g = &groups[gk];
        for &i in g {
            let c = &checkouts[i];
            let mut hits: Vec<OverlapHit> = g
                .iter()
                .filter(|&&j| j != i)
                .map(|&j| {
                    let o = &checkouts[j];
                    let mut files = intersect(&c.files, &o.files);
                    utf16_sort(&mut files);
                    OverlapHit { root: o.root.clone(), branch: o.branch.clone(), files }
                })
                .filter(|h| !h.files.is_empty())
                .collect();
            hits.sort_by_key(|h| std::cmp::Reverse(h.files.len()));
            if !hits.is_empty() {
                out.insert(root_key(&c.root), hits);
            }
        }
    }
    out
}
