use crate::vm::dto::Terminal;
use crate::vm::heatmap::{HeatGrid, heat_grid_from_timestamps};
use crate::vm::history_feed::HistoryFeed;
use crate::vm::state::MonitorState;
use crate::vm::status::Status;
use crate::vm::tree::{project_name, session_status, session_title};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use std::collections::BTreeMap;

pub const RECENT_MAX: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct SessionRow {
    pub id: String,
    pub title: String,
    pub project: String,
    pub status: Status,
    pub started: Option<i64>,
    pub minutes: Option<i64>,
    pub live: bool,
    pub folded: String,
    pub session_id: Option<String>,
    pub cwd: Option<String>,
    pub provider: Option<&'static str>,
    pub in_state: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolStat {
    pub tool: String,
    pub calls: usize,
    pub errors: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryData {
    pub sessions: Vec<SessionRow>,
    pub all: Vec<SessionRow>,
    pub core_heat: bool,
    pub core_tools: bool,
    pub heat: HeatGrid,
    pub tools: Vec<ToolStat>,
    pub total_sessions: usize,
    pub total_minutes: i64,
    pub total_calls: usize,
}

fn secs(s: Option<&str>) -> Option<i64> {
    s.and_then(|v| v.parse::<Timestamp>().ok()).map(|t| t.as_second())
}

pub fn derive(state: &MonitorState, now: i64, tz: &TimeZone) -> HistoryData {
    derive_with(state, &HistoryFeed::default(), now, tz)
}

pub fn derive_with(state: &MonitorState, feed: &HistoryFeed, now: i64, tz: &TimeZone) -> HistoryData {
    let sessions: Vec<SessionRow> = state
        .terminals
        .iter()
        .map(|t| {
            let started = secs(t.started_at.as_deref());
            let end = secs(t.ended_at.as_deref()).unwrap_or(now);
            let title = session_title(t);
            let project = t.cwd.as_deref().map(project_name).unwrap_or_default();
            SessionRow {
                id: t.id.clone(),
                folded: crate::vm::fold::fold(&format!("{title} {project}")),
                title,
                project,
                status: session_status(t),
                started,
                minutes: started.map(|s| (end - s).max(0) / 60),
                live: t.ended_at.is_none(),
                session_id: agent_session(t),
                cwd: t.cwd.clone(),
                provider: super::feed::provider_of(Some(t.provider.as_deref().unwrap_or("claude")), None),
                in_state: true,
            }
        })
        .collect();
    let mut stamps: Vec<i64> = state.spans.iter().filter_map(|s| secs(Some(&s.start))).collect();
    stamps.extend(state.terminals.iter().filter_map(|t| secs(t.started_at.as_deref())));
    let mut by_tool: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for s in state.spans.iter().filter(|s| !s.tool.is_empty()) {
        let e = by_tool.entry(s.tool.as_str()).or_default();
        e.0 += 1;
        if s.outcome.as_deref().is_some_and(|o| o == "error" || o == "denied") {
            e.1 += 1;
        }
    }
    let mut tools: Vec<ToolStat> = by_tool.into_iter().map(|(t, (c, e))| ToolStat { tool: t.to_owned(), calls: c, errors: Some(e) }).collect();
    tools.sort_by(|a, b| b.calls.cmp(&a.calls).then_with(|| a.tool.cmp(&b.tool)));
    let total_calls = tools.iter().map(|t| t.calls).sum();
    let mut data = HistoryData { all: sessions, heat: heat_grid_from_timestamps(&stamps, tz), tools, total_calls, ..HistoryData::default() };
    super::feed::merge(&mut data, feed);
    data.all.sort_by(|a, b| b.started.cmp(&a.started).then_with(|| a.id.cmp(&b.id)));
    data.total_minutes = data.all.iter().filter_map(|s| s.minutes).sum();
    data.total_sessions = data.all.len();
    data.sessions = data.all.iter().take(RECENT_MAX).cloned().collect();
    data
}

fn agent_session(t: &Terminal) -> Option<String> {
    let id = match t.provider.as_deref().unwrap_or("claude") {
        "claude" => t.claude_session_id.as_ref(),
        "codex" => t.codex_session_id.as_ref(),
        _ => None,
    };
    id.filter(|s| !s.is_empty()).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::{Terminal, ToolSpan};

    #[test]
    fn derives_sessions_tools_and_heat_from_state_only() {
        let mut s = MonitorState::default();
        s.terminals.push(Terminal {
            id: "a".into(),
            status: "working".into(),
            cwd: Some("/w/orrery".into()),
            started_at: Some("2026-12-14T09:00:00Z".into()),
            ..Default::default()
        });
        s.terminals.push(Terminal {
            id: "b".into(),
            status: "ended".into(),
            started_at: Some("2026-12-15T09:00:00Z".into()),
            ended_at: Some("2026-12-15T09:30:00Z".into()),
            ..Default::default()
        });
        for (i, (tool, out)) in [("Edit", None), ("Edit", Some("error")), ("Read", None)].into_iter().enumerate() {
            s.spans.push_back(ToolSpan {
                id: i.to_string(),
                terminal_id: "a".into(),
                tool: tool.into(),
                start: "2026-12-15T10:00:00Z".into(),
                outcome: out.map(str::to_owned),
                ..Default::default()
            });
        }
        let now = "2026-12-15T10:00:00Z".parse::<Timestamp>().unwrap().as_second();
        let d = derive(&s, now, &TimeZone::UTC);
        assert_eq!(d.sessions.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        assert_eq!(d.sessions[0].minutes, Some(30));
        assert!(!d.sessions[0].live && d.sessions[1].live);
        assert_eq!(d.sessions[1].project, "orrery");
        assert_eq!(d.tools[0], ToolStat { tool: "Edit".into(), calls: 2, errors: Some(1) });
        assert_eq!((d.total_sessions, d.total_calls, d.heat.total), (2, 3, 5));
    }
}
