mod build;
mod diff;
mod model;
mod order;

pub use build::{build_rail, group_tone, RailInput};
pub use diff::{diff_items, RailDelta};
pub use model::{
    CheckoutTag, Lines, PeerDir, PeerKind, RailCheckout, RailCluster, RailGroup, RailGroupProject, RailItem, RailPeer, RailRow, RailSession, RailState, RepoFacts, RowKind,
    RunBadge, StateWord,
};
pub use order::{apply_order, main_checkout, pin_at, project_tone, repo_facts, Ordered, MAX_RAIL_ORDER, PROJECT_TONES};

use crate::workspace::{Attention, Pane, PaneState};
use std::collections::HashMap;

pub fn needs_user(s: RailState) -> bool {
    matches!(s, RailState::Asked | RailState::Failed)
}

pub fn is_busy_state(s: RailState) -> bool {
    matches!(s, RailState::Working | RailState::Subagents)
}

pub fn is_peer_news(p: Option<&RailPeer>) -> bool {
    p.is_some_and(|p| p.kind == PeerKind::Message && p.dir != PeerDir::Out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PeerSlot {
    Line,
    Badge,
}

pub fn peer_slot(state: Option<RailState>, has_peer: bool) -> Option<PeerSlot> {
    if !has_peer {
        return None;
    }
    Some(if state.is_some_and(needs_user) { PeerSlot::Badge } else { PeerSlot::Line })
}

pub fn pane_state(pane: &Pane, session: Option<&RailSession>) -> RailState {
    let status = session.map(|s| s.status.as_str());
    match pane.state {
        PaneState::Parked => return RailState::Parked,
        PaneState::Starting => return RailState::Starting,
        PaneState::Error | PaneState::Gone => return RailState::Failed,
        _ => {}
    }
    if status == Some("error") {
        return RailState::Failed;
    }
    if pane.attention == Some(Attention::Waiting) || status == Some("waiting") {
        return RailState::Asked;
    }
    if pane.attention == Some(Attention::Done) && pane.shell_last.as_ref().is_some_and(|l| l.code != 0.0) {
        return RailState::Failed;
    }
    if pane.state == PaneState::Exited {
        return RailState::Ended;
    }
    if status == Some("working") {
        return RailState::Working;
    }
    if status == Some("idle") && session.is_some_and(|s| s.subagents > 0.0) {
        return RailState::Subagents;
    }
    if pane.attention == Some(Attention::Done) {
        return RailState::Done;
    }
    RailState::Idle
}

const GROUP_RANK: [RailState; 9] = [
    RailState::Failed,
    RailState::Asked,
    RailState::Working,
    RailState::Subagents,
    RailState::Starting,
    RailState::Done,
    RailState::Ended,
    RailState::Idle,
    RailState::Parked,
];

pub fn group_state(states: &[RailState]) -> RailState {
    let rank = |s: &RailState| GROUP_RANK.iter().position(|x| x == s).unwrap_or(GROUP_RANK.len() - 1);
    if states.is_empty() {
        return RailState::Idle;
    }
    GROUP_RANK[states.iter().map(rank).min().unwrap_or(GROUP_RANK.len() - 1)]
}

pub fn state_word(state: RailState, subagents: f64) -> StateWord {
    match state {
        RailState::Subagents => StateWord { key: "workspace.subagentState.waiting".into(), n: Some(subagents) },
        RailState::Working if subagents > 0.0 => StateWord { key: "workspace.subagentState.working".into(), n: Some(subagents) },
        _ => StateWord { key: format!("workspace.rail.state.{}", state.as_str()), n: None },
    }
}

pub fn run_state(badge: Option<RunBadge>) -> RailState {
    match badge {
        Some(RunBadge::Failed) => RailState::Failed,
        Some(_) => RailState::Working,
        None => RailState::Idle,
    }
}

pub fn rail_items(rows: &[RailRow], groups: &[RailGroup]) -> Vec<RailItem> {
    let by_key: HashMap<&str, &RailGroup> = groups.iter().map(|g| (g.key.as_str(), g)).collect();
    let mut items = Vec::new();
    let mut open: Option<String> = None;
    let mut sub: Option<String> = None;
    for row in rows {
        let group = row.group.as_deref().filter(|g| !g.is_empty()).and_then(|g| by_key.get(g).copied());
        if let Some(g) = group {
            if open.as_deref() != Some(g.key.as_str()) {
                items.push(RailItem::Group { key: g.key.clone(), group: g.clone() });
                sub = None;
            }
        }
        open = group.map(|g| g.key.clone());
        let project = group.and(row.sub.as_ref()).and_then(|s| group.and_then(|g| g.projects.as_ref()).and_then(|ps| ps.iter().find(|p| &p.key == s)));
        if let (Some(g), Some(p)) = (group, project) {
            if sub.as_deref() != Some(p.key.as_str()) {
                items.push(RailItem::Sub { key: format!("{}|{}", g.key, p.key), project: p.clone(), group: g.clone() });
            }
        }
        sub = project.map(|p| p.key.clone());
        items.push(RailItem::Row { key: row.key.clone(), row: Box::new(row.clone()), group: group.cloned() });
    }
    items
}

pub(crate) fn plain_lines(kind: RowKind, agent: &str, task: Option<&str>, ordinal: &str, word: &str) -> Lines {
    let l = |a: &str, b: String| Lines { first: a.to_string(), second: b };
    match kind {
        RowKind::Other => l(agent, word.to_string()),
        RowKind::Shell => match task {
            Some(t) if !t.is_empty() && t != agent => l(t, format!("{agent}, {word}")),
            _ => l(agent, word.to_string()),
        },
        RowKind::Agent => match task {
            None => l(ordinal, format!("{agent}, {word}")),
            Some(t) => l(t, format!("{ordinal}, {word}")),
        },
    }
}

pub fn row_lines(row: &RailRow, word: &str) -> Lines {
    let lines = plain_lines(row.kind, &row.agent, row.task.as_deref(), &row.ordinal, word);
    let second = match row.project.as_deref().filter(|p| !p.is_empty()) {
        Some(p) => format!("{p}, {}", lines.second),
        None => lines.second,
    };
    let first = match row.twin.as_deref().filter(|t| !t.is_empty()) {
        Some(t) => format!("{} {t}", lines.first),
        None => lines.first,
    };
    Lines { first, second }
}

pub fn shows_checkouts(checkouts: &[RailCheckout]) -> bool {
    checkouts.iter().any(|c| c.path.as_deref().is_some_and(|p| !p.is_empty())) && (checkouts.len() > 1 || checkouts.iter().any(|c| c.tag == Some(CheckoutTag::Worktree)))
}

pub fn is_solo(live: bool, checkouts: &[RailCheckout]) -> bool {
    live && !shows_checkouts(checkouts) && checkouts.len() == 1 && checkouts[0].rows.len() == 1 && checkouts[0].groups.is_empty()
}

pub fn rail_badge(state: RailState) -> Option<&'static str> {
    match state {
        RailState::Failed => Some("error"),
        RailState::Asked => Some("waiting"),
        RailState::Working | RailState::Subagents => Some("working"),
        RailState::Done | RailState::Ended => Some("completed"),
        RailState::Parked => Some("stale"),
        RailState::Starting | RailState::Idle => None,
    }
}

pub fn head_id(cluster_key: &str) -> String {
    format!("head:{cluster_key}")
}

pub fn checkout_id(cluster_key: &str, checkout_key: &str) -> String {
    format!("co:{cluster_key}|{checkout_key}")
}

pub fn row_id(row_key: &str) -> String {
    format!("row:{row_key}")
}

pub fn tree_ids(clusters: &[RailCluster], collapsed: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut ids = Vec::new();
    for c in clusters {
        ids.push(head_id(&c.key));
        if collapsed(&c.key) {
            continue;
        }
        let lines = shows_checkouts(&c.checkouts);
        for k in &c.checkouts {
            if lines && k.path.as_deref().is_some_and(|p| !p.is_empty()) {
                ids.push(checkout_id(&c.key, &k.key));
            }
            for item in rail_items(&k.rows, &k.groups) {
                match item {
                    RailItem::Group { key, .. } => ids.push(key),
                    RailItem::Row { key, group, .. } if !group.as_ref().is_some_and(|g| g.folded) => ids.push(row_id(&key)),
                    _ => {}
                }
            }
        }
    }
    ids
}

pub fn tab_stop_of(clusters: &[RailCluster], collapsed: &dyn Fn(&str) -> bool, last: Option<&str>) -> Option<String> {
    let ids = tree_ids(clusters, collapsed);
    let has = |id: &str| ids.iter().any(|x| x == id);
    if let Some(l) = last.filter(|l| !l.is_empty() && has(l)) {
        return Some(l.to_string());
    }
    for r in clusters.iter().flat_map(|c| &c.checkouts).flat_map(|k| &k.rows) {
        if !r.focused {
            continue;
        }
        if has(&row_id(&r.key)) {
            return Some(row_id(&r.key));
        }
        if let Some(g) = r.group.as_deref().filter(|g| !g.is_empty() && has(g)) {
            return Some(g.to_string());
        }
    }
    ids.into_iter().next()
}

pub fn latest_peer<'a>(peers: impl IntoIterator<Item = Option<&'a RailPeer>>, keep: &dyn Fn(&RailPeer) -> bool) -> Option<&'a RailPeer> {
    let mut best: Option<&RailPeer> = None;
    for p in peers.into_iter().flatten() {
        if keep(p) && best.is_none_or(|b| p.at > b.at) {
            best = Some(p);
        }
    }
    best
}
