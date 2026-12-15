use core_store::extra::PlanLimits;
use serde::{Deserialize, Serialize};

use super::header::LimitLevel;
use super::quota::{quota_agents, FullAtOf, QuotaAgentId, QuotaWindowView};
use super::resources::format_bytes;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CellId {
    Claude,
    Codex,
    Ram,
    Terminals,
    Ports,
    Machines,
    Update,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Metric<T> {
    pub value: Option<T>,
    #[serde(default)]
    pub stale: bool,
}

impl<T> Default for Metric<T> {
    fn default() -> Metric<T> {
        Metric { value: None, stale: false }
    }
}

impl<T> Metric<T> {
    pub fn fresh(value: T) -> Metric<T> {
        Metric { value: Some(value), stale: false }
    }

    pub fn stale(value: T) -> Metric<T> {
        Metric { value: Some(value), stale: true }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct UpdateInfo {
    pub version: Option<String>,
    #[serde(default)]
    pub ready: bool,
}

#[derive(Clone, Copy)]
pub struct QuotaSource<'a> {
    pub claude: Option<&'a PlanLimits>,
    pub codex: Option<&'a PlanLimits>,
    pub full_at_of: Option<FullAtOf<'a>>,
}

pub struct StatusBarInput<'a> {
    pub quota: QuotaSource<'a>,
    pub now_ms: f64,
    pub locale: &'a str,
    pub ram_bytes: Metric<f64>,
    pub terminals: Metric<u32>,
    pub ports: Metric<u32>,
    pub machines: Metric<u32>,
    pub update: Option<&'a UpdateInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cell {
    pub id: CellId,
    pub stale: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<LimitLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<QuotaWindowView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready: Option<bool>,
}

fn blank(id: CellId, stale: bool) -> Cell {
    Cell { id, stale, tone: None, text: None, count: None, name: None, windows: Vec::new(), ready: None }
}

fn rank(l: LimitLevel) -> u8 {
    match l {
        LimitLevel::Ok => 0,
        LimitLevel::Warn => 1,
        LimitLevel::Critical => 2,
    }
}

fn counted(id: CellId, m: &Metric<u32>, hide_zero: bool) -> Option<Cell> {
    let n = m.value.filter(|n| !hide_zero || *n > 0)?;
    Some(Cell { count: Some(n), ..blank(id, m.stale) })
}

pub fn status_bar(input: &StatusBarInput<'_>) -> Vec<Cell> {
    let mut cells = Vec::new();
    for a in quota_agents(input.quota.claude, input.quota.codex, input.now_ms, input.quota.full_at_of) {
        let id = if a.id == QuotaAgentId::Claude { CellId::Claude } else { CellId::Codex };
        let tone = a.windows.iter().map(|w| w.tone).max_by_key(|t| rank(*t));
        cells.push(Cell { tone, name: Some(a.name), windows: a.windows, ..blank(id, a.stale) });
    }
    if let Some(bytes) = input.ram_bytes.value.filter(|b| b.is_finite() && *b >= 0.0) {
        cells.push(Cell { text: Some(format_bytes(Some(bytes), input.locale)), ..blank(CellId::Ram, input.ram_bytes.stale) });
    }
    cells.extend(counted(CellId::Terminals, &input.terminals, false));
    cells.extend(counted(CellId::Ports, &input.ports, false));
    cells.extend(counted(CellId::Machines, &input.machines, true));
    if let Some(u) = input.update {
        cells.push(Cell { text: u.version.clone(), ready: Some(u.ready), ..blank(CellId::Update, false) });
    }
    cells
}

pub fn cell_ids(cells: &[Cell]) -> Vec<CellId> {
    cells.iter().map(|c| c.id).collect()
}
