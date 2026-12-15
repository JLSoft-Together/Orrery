use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

fn norm(p: &str) -> String {
    p.trim_end_matches(['\\', '/']).replace('\\', "/").to_lowercase()
}

pub fn unique_dirs<'a>(dirs: impl IntoIterator<Item = Option<&'a str>>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for d in dirs.into_iter().flatten().filter(|d| !d.is_empty()) {
        if keys.insert(norm(d)) {
            out.push(d.to_string());
        }
    }
    out
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Checkout {
    pub path: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ClusterLike {
    pub root: Option<String>,
    pub live: bool,
    pub checkouts: Vec<Checkout>,
    pub history: Vec<String>,
}

pub fn known_projects(clusters: &[ClusterLike], session_roots: &[String], open_only: bool) -> Vec<String> {
    let mut dirs: Vec<Option<&str>> = Vec::new();
    for c in clusters {
        if open_only && !c.live {
            continue;
        }
        dirs.push(c.root.as_deref());
        dirs.extend(c.checkouts.iter().map(|k| k.path.as_deref()));
        if !open_only {
            dirs.extend(c.history.iter().map(|h| Some(h.as_str())));
        }
    }
    if !open_only {
        dirs.extend(session_roots.iter().map(|s| Some(s.as_str())));
    }
    unique_dirs(dirs)
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct BuildBusy {
    pub name: String,
    pub cwd: String,
}

pub fn busy_in(busy: &[BuildBusy], root: &str) -> Vec<BuildBusy> {
    let r = norm(root);
    busy.iter().filter(|b| norm(&b.cwd) == r || norm(&b.cwd).starts_with(&format!("{r}/"))).cloned().collect()
}

pub fn parse_trash(raw: Option<&str>) -> bool {
    raw == Some("1")
}
