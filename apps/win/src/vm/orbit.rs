use super::dto::{Agent, ToolSpan};
use super::fold::{fold, matches};
use super::machines::{MachineInfo, PeerMachine};
use super::state::MonitorState;
use super::status::Status;
use super::tree::{Provider, project_name, session_status, session_title, short_model};
use jiff::Timestamp;
use std::collections::{HashMap, HashSet};

pub const STRIP_SECS: i64 = 600;
pub const MAX_SEGMENTS: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanTone {
    Running,
    Ok,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub start: f32,
    pub end: f32,
    pub tone: SpanTone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OrbitAgent {
    pub id: String,
    pub label: String,
    pub kind: Option<String>,
    pub status: Status,
    pub tool: Option<String>,
    pub depth: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AgentCounts {
    pub working: usize,
    pub waiting: usize,
    pub error: usize,
    pub done: usize,
}

impl AgentCounts {
    pub fn total(&self) -> usize {
        self.working + self.waiting + self.error + self.done
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OrbitSession {
    pub machine: String,
    pub machine_name: Option<String>,
    pub id: String,
    pub title: String,
    pub project: String,
    pub project_path: String,
    pub branch: Option<String>,
    pub status: Status,
    pub provider: Provider,
    pub model: Option<String>,
    pub waiting_for: Option<String>,
    pub idle_secs: Option<i64>,
    pub agents: Vec<OrbitAgent>,
    pub counts: AgentCounts,
    pub diff_files: u32,
    pub pinned: bool,
    pub tool: Option<String>,
    pub strip: Vec<Segment>,
    pub note: Option<String>,
    key: String,
}

impl OrbitSession {
    pub fn is_local(&self) -> bool {
        self.machine_name.is_none()
    }

    pub fn needs_owner(&self) -> bool {
        matches!(self.status, Status::Waiting | Status::Error)
    }
}

pub fn ts(s: &str) -> Option<Timestamp> {
    s.parse().ok()
}

pub fn span_tone(s: &ToolSpan) -> SpanTone {
    match (s.end.is_some(), s.outcome.as_deref()) {
        (false, _) => SpanTone::Running,
        (true, Some("error" | "interrupted")) => SpanTone::Failed,
        _ => SpanTone::Ok,
    }
}

pub fn segments<'a>(spans: impl Iterator<Item = &'a ToolSpan>, from: Timestamp, to: Timestamp, max: usize) -> Vec<Segment> {
    let total = (to.as_millisecond() - from.as_millisecond()).max(1) as f32;
    let mut out: Vec<Segment> = spans
        .filter_map(|s| {
            let start = ts(&s.start)?;
            let end = s.end.as_deref().and_then(ts).unwrap_or(to);
            if end < from || start > to {
                return None;
            }
            let f = |t: Timestamp| ((t.as_millisecond() - from.as_millisecond()) as f32 / total).clamp(0.0, 1.0);
            Some(Segment { start: f(start.max(from)), end: f(end.min(to)), tone: span_tone(s) })
        })
        .collect();
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    let skip = out.len().saturating_sub(max);
    out.split_off(skip)
}

fn depth_of(a: &Agent, by_id: &HashMap<&str, &Agent>) -> u8 {
    let mut d = 0u8;
    let mut cur = a.parent_id.as_deref();
    while let Some(pid) = cur {
        let Some(p) = by_id.get(pid) else { break };
        if p.role == "main" || d >= 4 {
            break;
        }
        d += 1;
        cur = p.parent_id.as_deref();
    }
    d
}

pub fn agents_of(state: &MonitorState, terminal_id: &str) -> (Vec<OrbitAgent>, AgentCounts) {
    let subs: Vec<&Agent> = state.agents.iter().filter(|a| a.terminal_id == terminal_id && a.role != "main").collect();
    let by_id: HashMap<&str, &Agent> = subs.iter().map(|a| (a.id.as_str(), *a)).collect();
    let mut counts = AgentCounts::default();
    let list = subs
        .iter()
        .map(|a| {
            let status = Status::of_agent(&a.status);
            match status {
                Status::Working => counts.working += 1,
                Status::Waiting => counts.waiting += 1,
                Status::Error => counts.error += 1,
                _ => counts.done += 1,
            }
            OrbitAgent {
                id: a.id.clone(),
                label: a.description.clone().or_else(|| a.name.clone()).or_else(|| a.kind.clone()).unwrap_or_else(|| a.id.clone()),
                kind: a.kind.clone(),
                status,
                tool: a.current_tool.clone(),
                depth: depth_of(a, &by_id),
            }
        })
        .collect();
    (list, counts)
}

fn secs_since(at: Option<&str>, now: Timestamp) -> Option<i64> {
    Some(now.as_second() - ts(at?)?.as_second())
}

pub fn build_sessions(machines: &[(&MachineInfo, &MonitorState)], pinned: &HashSet<String>, now: Timestamp) -> Vec<OrbitSession> {
    let from = now.checked_sub(jiff::SignedDuration::from_secs(STRIP_SECS)).unwrap_or(now);
    let mut out = Vec::new();
    for (info, state) in machines {
        let mut spans_by: HashMap<&str, Vec<&ToolSpan>> = HashMap::new();
        for s in &state.spans {
            spans_by.entry(s.terminal_id.as_str()).or_default().push(s);
        }
        for t in &state.terminals {
            let path = t.cwd.clone().unwrap_or_default();
            let project = if path.is_empty() { "~".to_owned() } else { project_name(&path) };
            let title = session_title(t);
            let (agents, counts) = agents_of(state, &t.id);
            let main = state.main_agent(&t.id);
            let spans = spans_by.get(t.id.as_str()).map(Vec::as_slice).unwrap_or_default();
            let tool = main.and_then(|a| a.current_tool.clone()).or_else(|| spans.iter().rev().find(|s| s.end.is_none()).map(|s| s.tool.clone()));
            let branch = t.git_branch.clone().filter(|b| !b.is_empty());
            let machine_name = (!info.is_local()).then(|| info.name.clone());
            let key = fold(&format!("{title} {project} {} {}", branch.as_deref().unwrap_or(""), machine_name.as_deref().unwrap_or("")));
            out.push(OrbitSession {
                machine: info.id.clone(),
                machine_name,
                id: t.id.clone(),
                title,
                project,
                project_path: path,
                branch,
                status: session_status(t),
                provider: Provider::of(t.provider.as_deref()),
                model: main.and_then(|a| a.model.as_deref()).map(short_model),
                waiting_for: t.waiting_for.clone(),
                idle_secs: secs_since(t.last_activity_at.as_deref().or(t.status_since.as_deref()).or(t.started_at.as_deref()), now),
                agents,
                counts,
                diff_files: t.diff.map_or(0, |d| d.files),
                pinned: pinned.contains(&super::marks::pin_key(&info.id, &t.id)),
                tool,
                strip: segments(spans.iter().copied(), from, now, MAX_SEGMENTS),
                note: t.note.clone().filter(|n| !n.is_empty()),
                key,
            });
        }
    }
    out
}

pub fn machines_of<'a>(local: &'a MachineInfo, state: &'a MonitorState, peers: &'a [PeerMachine]) -> Vec<(&'a MachineInfo, &'a MonitorState)> {
    std::iter::once((local, state)).chain(peers.iter().map(|p| (&p.info, &p.state))).collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StatusFilter {
    #[default]
    All,
    Needs,
    Running,
    Idle,
    Done,
}

impl StatusFilter {
    pub const ALL: [StatusFilter; 5] = [StatusFilter::All, StatusFilter::Needs, StatusFilter::Running, StatusFilter::Idle, StatusFilter::Done];

    pub fn accepts(self, s: Status) -> bool {
        match self {
            StatusFilter::All => true,
            StatusFilter::Needs => matches!(s, Status::Waiting | Status::Error),
            StatusFilter::Running => s == Status::Working,
            StatusFilter::Idle => matches!(s, Status::Idle | Status::Stale | Status::Unknown),
            StatusFilter::Done => s == Status::Done,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            StatusFilter::All => "orbit.filter.all",
            StatusFilter::Needs => "orbit.filter.needs",
            StatusFilter::Running => "orbit.filter.running",
            StatusFilter::Idle => "orbit.filter.idle",
            StatusFilter::Done => "orbit.filter.done",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrbitFilter {
    pub status: StatusFilter,
    pub provider: Option<Provider>,
    pub query: String,
}

impl OrbitFilter {
    pub fn accepts(&self, s: &OrbitSession) -> bool {
        self.status.accepts(s.status) && self.provider.is_none_or(|p| p == s.provider) && matches(&fold(self.query.trim()), &s.key)
    }
}

pub fn counts_by_filter(sessions: &[OrbitSession]) -> HashMap<StatusFilter, usize> {
    StatusFilter::ALL.iter().map(|f| (*f, sessions.iter().filter(|s| f.accepts(s.status)).count())).collect()
}

pub fn rank(s: Status) -> u8 {
    match s {
        Status::Waiting => 0,
        Status::Error => 1,
        Status::Working => 2,
        Status::Idle => 3,
        Status::Stale | Status::Unknown => 4,
        Status::Done => 5,
    }
}
