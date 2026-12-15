mod sections;

pub use sections::{collapsed_projects, compact_elapsed, detail_of, filter_rows, freeze_layout, is_signal_edge, layout_of, needs_layout, time_label, CollapsedProject};

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::rail::{RailCluster, RailRow, RailState, RowKind};
use crate::collate::DEFAULT;
use crate::workspace::num::{write_f64, write_opt_f64};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttnKind {
    Permission,
    Question,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusGroup {
    Failed,
    Working,
    Done,
    Idle,
}

impl StatusGroup {
    pub fn as_str(self) -> &'static str {
        match self {
            StatusGroup::Failed => "failed",
            StatusGroup::Working => "working",
            StatusGroup::Done => "done",
            StatusGroup::Idle => "idle",
        }
    }
}

pub const STATUS_GROUPS: [StatusGroup; 4] = [StatusGroup::Failed, StatusGroup::Working, StatusGroup::Done, StatusGroup::Idle];
pub const SNOOZE_MINUTES: [f64; 3] = [5.0, 15.0, 60.0];
pub const ERROR_SNOOZE_MAX_MIN: f64 = 15.0;
pub const UNDO_MS: u64 = 5000;
pub const SIGNAL_MS: u64 = 450;
pub const RAIL_FILTER_MS: u64 = 80;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RowClash {
    #[serde(serialize_with = "write_f64")]
    pub n: f64,
    pub tip: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LiveExtras {
    pub model: Option<String>,
    #[serde(serialize_with = "write_opt_f64")]
    pub ctx_pct: Option<f64>,
    pub tool: Option<String>,
    pub wait_reason: Option<String>,
    pub wait_text: Option<String>,
    pub state_text: Option<String>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clash: Option<RowClash>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LiveRow {
    pub key: String,
    pub pane_key: String,
    pub tab_key: String,
    pub cluster_key: String,
    pub cluster_name: String,
    #[serde(serialize_with = "write_f64")]
    pub tone: f64,
    pub agent: String,
    pub title: String,
    pub state: RailState,
    pub attn: Option<AttnKind>,
    #[serde(serialize_with = "write_f64")]
    pub since: f64,
    #[serde(serialize_with = "write_f64")]
    pub subagents: f64,
    pub model: Option<String>,
    #[serde(serialize_with = "write_opt_f64")]
    pub ctx_pct: Option<f64>,
    pub tool: Option<String>,
    pub wait_text: Option<String>,
    pub state_text: Option<String>,
    pub shell: bool,
    pub focused: bool,
    pub src: Box<RailRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clash: Option<RowClash>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutSection {
    pub id: String,
    pub keys: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LiveMode {
    Project,
    Status,
    Job,
}

pub fn attn_kind_of(state: RailState, reason: Option<&str>) -> Option<AttnKind> {
    match state {
        RailState::Failed => Some(AttnKind::Error),
        RailState::Asked if reason == Some("permission") => Some(AttnKind::Permission),
        RailState::Asked => Some(AttnKind::Question),
        _ => None,
    }
}

pub fn status_group_of(state: RailState) -> Option<StatusGroup> {
    match state {
        RailState::Asked => None,
        RailState::Failed => Some(StatusGroup::Failed),
        RailState::Working | RailState::Subagents | RailState::Starting => Some(StatusGroup::Working),
        RailState::Done => Some(StatusGroup::Done),
        _ => Some(StatusGroup::Idle),
    }
}

pub fn attn_rank(kind: Option<AttnKind>, state: RailState) -> u8 {
    match kind {
        Some(AttnKind::Permission | AttnKind::Question) => 0,
        Some(AttnKind::Error) => 1,
        None if state == RailState::Done => 2,
        None => 3,
    }
}

fn age(since: f64) -> f64 {
    if since > 0.0 {
        since
    } else {
        f64::INFINITY
    }
}

pub trait NeedsRow {
    fn needs_key(&self) -> &str;
    fn needs_attn(&self) -> Option<AttnKind>;
    fn needs_state(&self) -> RailState;
    fn needs_since(&self) -> f64;
}

impl NeedsRow for LiveRow {
    fn needs_key(&self) -> &str {
        &self.key
    }
    fn needs_attn(&self) -> Option<AttnKind> {
        self.attn
    }
    fn needs_state(&self) -> RailState {
        self.state
    }
    fn needs_since(&self) -> f64 {
        self.since
    }
}

fn num_cmp(d: f64) -> Ordering {
    if d < 0.0 {
        Ordering::Less
    } else if d > 0.0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

pub fn compare_needs<T: NeedsRow>(a: &T, b: &T) -> Ordering {
    let rank = attn_rank(a.needs_attn(), a.needs_state()).cmp(&attn_rank(b.needs_attn(), b.needs_state()));
    if rank != Ordering::Equal {
        return rank;
    }
    let by_age = num_cmp(age(a.needs_since()) - age(b.needs_since()));
    if by_age != Ordering::Equal {
        return by_age;
    }
    DEFAULT.compare(a.needs_key(), b.needs_key())
}

pub fn sort_needs<T: NeedsRow + Clone>(rows: &[T]) -> Vec<T> {
    let mut out = rows.to_vec();
    out.sort_by(compare_needs);
    out
}

pub fn needs_of(rows: &[LiveRow], snoozed: &dyn Fn(&str) -> bool) -> Vec<LiveRow> {
    let live: Vec<LiveRow> = rows.iter().filter(|r| r.attn.is_some() && !snoozed(&r.key)).cloned().collect();
    sort_needs(&live)
}

pub fn recent_first<T: NeedsRow + Clone>(rows: &[T]) -> Vec<T> {
    let mut out = rows.to_vec();
    out.sort_by(|a, b| {
        let d = num_cmp(b.needs_since() - a.needs_since());
        if d != Ordering::Equal {
            d
        } else {
            DEFAULT.compare(a.needs_key(), b.needs_key())
        }
    });
    out
}

pub fn snooze_choices(kind: AttnKind) -> Vec<f64> {
    SNOOZE_MINUTES.iter().copied().filter(|m| kind != AttnKind::Error || *m <= ERROR_SNOOZE_MAX_MIN).collect()
}

pub fn clamp_snooze(kind: AttnKind, minutes: f64) -> f64 {
    let max = if kind == AttnKind::Error { ERROR_SNOOZE_MAX_MIN } else { SNOOZE_MINUTES[SNOOZE_MINUTES.len() - 1] };
    max.min(1f64.max((minutes + 0.5).floor()))
}

pub fn snooze_until(kind: AttnKind, minutes: f64, now_ms: f64) -> f64 {
    now_ms + clamp_snooze(kind, minutes) * 60_000.0
}

pub fn is_snoozed_at(until: &BTreeMap<String, f64>, key: &str, now_ms: f64) -> bool {
    until.get(key).copied().unwrap_or(0.0) > now_ms
}

pub fn prune_snoozed(until: &BTreeMap<String, f64>, now_ms: f64, alive: Option<&dyn Fn(&str) -> bool>) -> BTreeMap<String, f64> {
    until.iter().filter(|(k, v)| **v > now_ms && alive.is_none_or(|f| f(k))).map(|(k, v)| (k.clone(), *v)).collect()
}

pub fn build_live_rows(clusters: &[RailCluster], extras_of: &dyn Fn(&RailRow) -> LiveExtras, tone_of: &dyn Fn(&RailCluster) -> f64) -> Vec<LiveRow> {
    let mut out = Vec::new();
    for c in clusters.iter().filter(|c| c.live) {
        let tone = tone_of(c);
        for k in &c.checkouts {
            for r in &k.rows {
                let x = extras_of(r);
                let shell = r.kind == RowKind::Shell;
                let plain = shell || r.kind == RowKind::Other;
                let path = k.path.clone().filter(|p| !p.is_empty());
                out.push(LiveRow {
                    key: r.key.clone(),
                    pane_key: r.pane_key.clone(),
                    tab_key: r.tab_key.clone(),
                    cluster_key: c.key.clone(),
                    cluster_name: c.name.clone(),
                    tone,
                    agent: r.agent.clone(),
                    title: x.title.clone(),
                    state: r.state,
                    attn: attn_kind_of(r.state, x.wait_reason.as_deref()),
                    since: r.since,
                    subagents: r.subagents,
                    model: if plain { None } else { x.model.clone() },
                    ctx_pct: if plain { None } else { x.ctx_pct },
                    tool: x.tool.clone(),
                    wait_text: x.wait_text.clone(),
                    state_text: x.state_text.clone(),
                    shell,
                    focused: r.focused,
                    src: Box::new(r.clone()),
                    clash: x.clash.clone(),
                    branch: k.branch.clone().filter(|b| !b.is_empty()),
                    worktree: path.as_ref().map(|_| k.tag == Some(super::rail::CheckoutTag::Worktree)),
                    dir: path,
                    job: x.job.clone().filter(|j| !j.is_empty()),
                });
            }
        }
    }
    out
}

