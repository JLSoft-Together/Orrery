use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::tree::{can_expand, is_visible, Listings};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RevealStep {
    Done,
    OpenRoot,
    Expand { directory: String },
    Wait,
    None,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealState {
    pub target: String,
    pub root: String,
    pub listings: Listings,
    pub expanded: BTreeSet<String>,
    pub root_expanded: bool,
    pub show_hidden: bool,
    pub errors: BTreeMap<String, Value>,
}

fn norm(p: &str) -> String {
    p.replace('\\', "/")
}

fn on_path(entry: &str, target: &str) -> bool {
    target == entry || target.strip_prefix(entry).is_some_and(|r| r.starts_with('/'))
}

fn has_drive(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

pub fn next_reveal_step(state: &RevealState) -> RevealStep {
    let win = has_drive(&state.target);
    let fold = |p: &str| if win { norm(p).to_lowercase() } else { norm(p) };
    let t = fold(&norm(&state.target));
    let mut closed: Option<RevealStep> = if state.root_expanded { None } else { Some(RevealStep::OpenRoot) };
    let mut dir = state.root.clone();
    let mut walked: BTreeSet<String> = BTreeSet::new();
    loop {
        let Some(listing) = state.listings.get(&dir) else {
            if state.errors.contains_key(&dir) {
                return RevealStep::None;
            }
            return if dir == state.root { RevealStep::Wait } else { closed.unwrap_or(RevealStep::Wait) };
        };
        let Some(entry) = listing.iter().find(|e| is_visible(e, state.show_hidden) && on_path(&fold(&e.path), &t)) else {
            return RevealStep::None;
        };
        if fold(&entry.path) == t {
            return closed.unwrap_or(RevealStep::Done);
        }
        if !can_expand(entry) || walked.contains(&entry.path) {
            return RevealStep::None;
        }
        walked.insert(entry.path.clone());
        if closed.is_none() && !state.expanded.contains(&entry.path) {
            closed = Some(RevealStep::Expand { directory: entry.path.clone() });
        }
        dir = entry.path.clone();
    }
}
