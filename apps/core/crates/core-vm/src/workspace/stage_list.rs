use serde::Serialize;

use crate::collate::locale_compare;
use crate::derive::rail::{RailCluster, RailRow, RailState, RowKind};
use crate::workspace::PaneKind;

pub fn need_rank(state: RailState) -> Option<u8> {
    match state {
        RailState::Asked => Some(0),
        RailState::Failed => Some(1),
        _ => None,
    }
}

pub fn is_need(state: RailState) -> bool {
    need_rank(state).is_some()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StageNeed {
    pub row: RailRow,
    pub project: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StageProject {
    pub key: String,
    pub name: String,
    pub dir: Option<String>,
    pub rows: Vec<RailRow>,
    pub chips: Vec<String>,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StageList {
    pub needs: Vec<StageNeed>,
    pub projects: Vec<StageProject>,
}

pub fn stage_list(clusters: &[RailCluster], pane_keys_of: &dyn Fn(&str) -> Vec<String>) -> StageList {
    let mut needs: Vec<StageNeed> = Vec::new();
    let mut projects = Vec::new();
    for c in clusters.iter().filter(|c| c.live) {
        let agents: Vec<&RailRow> = c.checkouts.iter().flat_map(|k| k.rows.iter()).filter(|r| r.kind == RowKind::Agent || (r.kind == RowKind::Other && r.pane.kind == Some(PaneKind::Run))).collect();
        for r in agents.iter().filter(|r| is_need(r.state)) {
            needs.push(StageNeed { row: (*r).clone(), project: c.name.clone() });
        }
        let mut chips: Vec<String> = Vec::new();
        for k in c.tab_keys.iter().flat_map(|t| pane_keys_of(t)) {
            if !chips.contains(&k) && !agents.iter().any(|r| r.pane_key == k) {
                chips.push(k);
            }
        }
        let dir = c.root.clone().or_else(|| c.checkouts.iter().find_map(|k| k.path.clone().filter(|p| !p.is_empty())));
        projects.push(StageProject { key: c.key.clone(), name: c.name.clone(), dir, rows: agents.iter().filter(|r| !is_need(r.state)).map(|r| (*r).clone()).collect(), chips, active: c.active });
    }
    needs.sort_by(|a, b| {
        need_rank(a.row.state)
            .cmp(&need_rank(b.row.state))
            .then(a.row.since.partial_cmp(&b.row.since).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| locale_compare(&a.row.pane_key, &b.row.pane_key))
    });
    StageList { needs, projects }
}

pub fn stage_word(state: RailState) -> &'static str {
    match state {
        RailState::Failed => "failed",
        RailState::Asked => "asked",
        RailState::Ended => "ended",
        RailState::Working | RailState::Subagents => "working",
        RailState::Done => "done",
        RailState::Starting => "starting",
        RailState::Idle => "idle",
        RailState::Parked => "parked",
    }
}

pub fn stage_badge(state: RailState) -> &'static str {
    match state {
        RailState::Failed => "error",
        RailState::Asked => "waiting",
        RailState::Ended | RailState::Done => "completed",
        RailState::Working | RailState::Subagents => "working",
        RailState::Starting | RailState::Idle => "idle",
        RailState::Parked => "stale",
    }
}
