use std::collections::BTreeMap;

use core_store::extra::ToolSpan;
use core_store::model::{Provider, TerminalStatus};
use serde::{Deserialize, Serialize};

use super::groups::{group_of, SessionGroupKey, GROUP_ORDER};
use crate::collate::locale_compare;
use crate::entities::{dir_key, parse_ms};
use crate::remote::{ser_num, ser_opt_num};
use crate::workspace::{folder_name, project_of};

pub const DONE_VISIBLE: usize = 3;
pub const STATUS_CLIP: usize = 40;
pub const NO_PROJECT: &str = "~";
pub const BOARD_GROUP_BY: [&str; 3] = ["status", "project", "agent"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileAction {
    pub access: String,
    pub file: String,
}

pub fn base_name(p: &str) -> String {
    p.split(['/', '\\']).rfind(|s| !s.is_empty()).unwrap_or(p).to_string()
}

pub fn file_action(spans: &[ToolSpan], agent_id: Option<&str>) -> Option<FileAction> {
    let agent_id = agent_id.filter(|a| !a.is_empty())?;
    let mut best: Option<&ToolSpan> = None;
    let mut best_at = f64::NEG_INFINITY;
    for s in spans {
        let live = s.end.as_deref().is_none_or(str::is_empty);
        let has = s.path.as_deref().is_some_and(|p| !p.is_empty()) && s.access.as_deref().is_some_and(|a| !a.is_empty());
        if s.agent_id != agent_id || !live || !has {
            continue;
        }
        let at = parse_ms(&s.start);
        let rank = if at.is_finite() { at } else { 0.0 };
        if rank >= best_at {
            best = Some(s);
            best_at = rank;
        }
    }
    let best = best?;
    let file = base_name(best.path.as_deref()?);
    let access = best.access.clone()?;
    (!file.is_empty()).then_some(FileAction { access, file })
}

pub fn is_strip(count: usize, expanded: bool) -> bool {
    count == 0 && !expanded
}

pub fn column_template(strips: &[bool], strip_px: f64) -> String {
    strips.iter().map(|s| if *s { format!("{}px", crate::js::js_num(strip_px)) } else { "minmax(0, 1fr)".to_string() }).collect::<Vec<_>>().join(" ")
}

pub fn clock_label(ms: f64, offset_min: i32) -> String {
    let local = ms + f64::from(offset_min) * 60_000.0;
    let day = local.rem_euclid(86_400_000.0);
    format!("{:02}:{:02}", (day / 3_600_000.0).floor() as i64, ((day % 3_600_000.0) / 60_000.0).floor() as i64)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DoneDiff {
    pub files: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DoneSource {
    pub id: String,
    pub ended_at: Option<String>,
    pub last_activity_at: Option<String>,
    pub diff: Option<DoneDiff>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DoneRow {
    pub id: String,
    #[serde(serialize_with = "ser_num")]
    pub at: f64,
    pub time: String,
    pub title: String,
    pub project: String,
    #[serde(serialize_with = "ser_opt_num")]
    pub files: Option<f64>,
}

pub fn done_row(t: &DoneSource, title: &str, project: &str, offset_min: i32) -> Option<DoneRow> {
    let raw = t.ended_at.as_deref().or(t.last_activity_at.as_deref()).unwrap_or("");
    let at = parse_ms(raw);
    if !at.is_finite() {
        return None;
    }
    let files = t.diff.as_ref().map(|d| d.files).filter(|f| *f > 0.0);
    Some(DoneRow { id: t.id.clone(), at, time: clock_label(at, offset_min), title: title.to_string(), project: project.to_string(), files })
}

pub fn sort_done(rows: &[DoneRow]) -> Vec<DoneRow> {
    let mut out = rows.to_vec();
    out.sort_by(|a, b| b.at.total_cmp(&a.at).then_with(|| locale_compare(&a.id, &b.id)));
    out
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DoneSplit<T> {
    pub shown: Vec<T>,
    #[serde(serialize_with = "ser_num")]
    pub more: f64,
}

pub fn split_done<T: Clone>(rows: &[T], expanded: bool, limit: usize) -> DoneSplit<T> {
    if expanded || rows.len() <= limit {
        return DoneSplit { shown: rows.to_vec(), more: 0.0 };
    }
    DoneSplit { shown: rows[..limit].to_vec(), more: (rows.len() - limit) as f64 }
}

pub fn parse_group_by(raw: Option<&str>) -> &'static str {
    BOARD_GROUP_BY.iter().find(|k| Some(**k) == raw).copied().unwrap_or("status")
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaneSource {
    pub id: String,
    pub status: TerminalStatus,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub provider: Option<Provider>,
    #[serde(default)]
    pub last_activity_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BoardLane {
    pub key: String,
    pub name: String,
    pub provider: Option<Provider>,
    pub active: Vec<String>,
    pub ended: Vec<String>,
    #[serde(serialize_with = "ser_num")]
    pub needs: f64,
    #[serde(serialize_with = "ser_num")]
    pub latest: f64,
}

const PROVIDER_ORDER: [Provider; 3] = [Provider::Claude, Provider::Codex, Provider::Deepseek];

fn provider_rank(p: Option<Provider>) -> usize {
    PROVIDER_ORDER.iter().position(|x| Some(*x) == p).unwrap_or(usize::MAX)
}

pub fn lane_sessions(rows: &[LaneSource], by_agent: bool) -> Vec<BoardLane> {
    let mut order: Vec<String> = Vec::new();
    let mut lanes: BTreeMap<String, BoardLane> = BTreeMap::new();
    let mut rank: BTreeMap<&str, usize> = BTreeMap::new();
    for s in rows {
        let provider = s.provider.unwrap_or(Provider::Claude);
        let (key, name) = if by_agent {
            (provider.as_str().to_string(), String::new())
        } else {
            match project_of(s.cwd.as_deref()) {
                Some(dir) => (dir_key(&dir), folder_name(&dir)),
                None => (NO_PROJECT.to_string(), String::new()),
            }
        };
        if !lanes.contains_key(&key) {
            order.push(key.clone());
            lanes.insert(
                key.clone(),
                BoardLane { key: key.clone(), name, provider: by_agent.then_some(provider), active: Vec::new(), ended: Vec::new(), needs: 0.0, latest: 0.0 },
            );
        }
        let Some(lane) = lanes.get_mut(&key) else { continue };
        let group = group_of(s.status);
        rank.insert(&s.id, GROUP_ORDER.iter().position(|g| *g == group).unwrap_or(0));
        if group == SessionGroupKey::Ended {
            lane.ended.push(s.id.clone());
        } else {
            lane.active.push(s.id.clone());
        }
        if group == SessionGroupKey::Needs {
            lane.needs += 1.0;
        }
        let at = parse_ms(s.last_activity_at.as_deref().unwrap_or(""));
        if at.is_finite() && at > lane.latest {
            lane.latest = at;
        }
    }
    let mut out: Vec<BoardLane> = order.iter().filter_map(|k| lanes.remove(k)).collect();
    for lane in &mut out {
        lane.active.sort_by_key(|id| rank.get(id.as_str()).copied().unwrap_or(0));
    }
    if by_agent {
        out.sort_by_key(|l| provider_rank(l.provider));
    } else {
        out.sort_by(|a, b| {
            (b.needs > 0.0).cmp(&(a.needs > 0.0)).then(b.latest.total_cmp(&a.latest)).then_with(|| locale_compare(&a.name, &b.name))
        });
    }
    out
}

pub fn clip_status(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_string();
    }
    format!("{}…", chars[..max.saturating_sub(1)].iter().collect::<String>())
}

pub fn board_focus_target<'a>(ids: &'a [String], prev: Option<&str>) -> Option<&'a str> {
    if let Some(p) = prev.filter(|p| !p.is_empty()) {
        if let Some(found) = ids.iter().find(|i| *i == p) {
            return Some(found);
        }
    }
    ids.first().map(String::as_str)
}
