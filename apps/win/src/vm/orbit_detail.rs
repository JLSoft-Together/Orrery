use super::dto::{Activity, ToolSpan};
use super::orbit::{Segment, agents_of, segments, ts};
use super::state::MonitorState;
use super::status::Status;
use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use std::collections::HashMap;

pub const DETAIL_SECS: i64 = 1800;
pub const MAX_FILES: usize = 60;
pub const MAX_ACTIVITY_ROWS: usize = 40;
pub const MAX_TIMELINE_ROWS: usize = 12;
pub const MAIN_LANE: &str = "main";

#[derive(Clone, Debug, PartialEq)]
pub struct AgentLane {
    pub id: String,
    pub label: Option<String>,
    pub status: Status,
    pub depth: u8,
    pub segments: Vec<Segment>,
    pub calls: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileTouch {
    pub path: String,
    pub edits: usize,
    pub reads: usize,
    pub last_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityTone {
    Tool,
    Agent,
    Status,
    Failure,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityItem {
    pub at: String,
    pub kind: String,
    pub tone: ActivityTone,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionDetail {
    pub window_secs: i64,
    pub lanes: Vec<AgentLane>,
    pub files: Vec<FileTouch>,
    pub file_total: usize,
    pub activity: Vec<ActivityItem>,
    pub span_count: usize,
}

pub fn clock(at: &str, tz: &TimeZone) -> String {
    ts(at).map(|t| t.to_zoned(tz.clone()).strftime("%H:%M:%S").to_string()).unwrap_or_default()
}

fn tone_of(kind: &str) -> ActivityTone {
    match kind {
        "tool.started" => ActivityTone::Tool,
        k if k.ends_with(".failed") || k.ends_with("Failed") => ActivityTone::Failure,
        k if k.starts_with("agent.") => ActivityTone::Agent,
        "terminal.status" | "terminal.mode" | "terminal.compacted" => ActivityTone::Status,
        _ => ActivityTone::Other,
    }
}

fn text_of(a: &Activity) -> String {
    let Some(d) = &a.data else { return String::new() };
    let parts = [d.tool.as_deref(), d.agent_type.as_deref(), d.title.as_deref(), d.description.as_deref(), d.to.as_deref(), d.waiting_for.as_deref(), d.error.as_deref()];
    let mut out: Vec<&str> = Vec::new();
    for p in parts.into_iter().flatten().filter(|p| !p.is_empty()) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out.join("  ")
}

pub fn activity(state: &MonitorState, terminal_id: &str, tz: &TimeZone) -> Vec<ActivityItem> {
    let mut list: Vec<&Activity> = state.activity_for(terminal_id).collect();
    list.reverse();
    list.into_iter().take(MAX_ACTIVITY_ROWS).map(|a| ActivityItem { at: clock(&a.at, tz), kind: a.kind.clone(), tone: tone_of(&a.kind), text: text_of(a) }).collect()
}

pub fn files_touched(spans: &[&ToolSpan]) -> (Vec<FileTouch>, usize) {
    let mut by: HashMap<&str, FileTouch> = HashMap::new();
    for s in spans {
        let Some(path) = s.path.as_deref() else { continue };
        let e = by.entry(path).or_insert_with(|| FileTouch { path: path.to_owned(), edits: 0, reads: 0, last_ms: 0 });
        if s.access.as_deref() == Some("edit") {
            e.edits += 1;
        } else {
            e.reads += 1;
        }
        e.last_ms = e.last_ms.max(ts(&s.start).map_or(0, |t| t.as_millisecond()));
    }
    let total = by.len();
    let mut v: Vec<FileTouch> = by.into_values().collect();
    v.sort_by(|a, b| (b.edits > 0).cmp(&(a.edits > 0)).then(b.last_ms.cmp(&a.last_ms)).then_with(|| a.path.cmp(&b.path)));
    v.truncate(MAX_FILES);
    (v, total)
}

fn lane_spans<'a>(recent: &[&'a ToolSpan], id: &str, main: Option<&str>) -> Vec<&'a ToolSpan> {
    recent.iter().copied().filter(|s| s.agent_id == id || (id == MAIN_LANE && (main == Some(s.agent_id.as_str()) || s.agent_id.is_empty()))).collect()
}

pub fn detail(state: &MonitorState, terminal_id: &str, now: Timestamp, tz: &TimeZone) -> SessionDetail {
    let floor = now.checked_sub(SignedDuration::from_secs(DETAIL_SECS)).unwrap_or(now);
    let spans: Vec<&ToolSpan> = state.spans_for(terminal_id).collect();
    let recent: Vec<&ToolSpan> = spans.iter().copied().filter(|s| ts(&s.start).is_some_and(|t| t >= floor) || s.end.is_none()).collect();
    let from = recent.iter().filter_map(|s| ts(&s.start)).min().map_or(floor, |t| t.max(floor));
    let (agents, _) = agents_of(state, terminal_id);
    let main_id = state.main_agent(terminal_id).map(|a| a.id.clone());
    let main_status = state.terminal(terminal_id).map_or(Status::Unknown, super::tree::session_status);
    let main = lane_spans(&recent, MAIN_LANE, main_id.as_deref());
    let mut lanes =
        vec![AgentLane { id: MAIN_LANE.into(), label: None, status: main_status, depth: 0, segments: segments(main.iter().copied(), from, now, 64), calls: main.len() }];
    for a in agents.iter().take(MAX_TIMELINE_ROWS) {
        let own = lane_spans(&recent, &a.id, None);
        lanes.push(AgentLane {
            id: a.id.clone(),
            label: Some(a.label.clone()),
            status: a.status,
            depth: a.depth + 1,
            calls: own.len(),
            segments: segments(own.iter().copied(), from, now, 64),
        });
    }
    let (files, file_total) = files_touched(&spans);
    SessionDetail { window_secs: (now.as_second() - from.as_second()).max(1), lanes, files, file_total, activity: activity(state, terminal_id, tz), span_count: spans.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::Event;
    use crate::vm::fixture::snapshot;
    use crate::vm::fixture_orbit::spans;

    #[test]
    fn detail_has_lanes_files_and_activity() {
        let now = Timestamp::now();
        let mut state = MonitorState::from_snapshot(snapshot(now));
        state.apply(Event::ToolSpans(spans(now)));
        let d = detail(&state, "t-rail", now, &TimeZone::UTC);
        assert_eq!(d.lanes[0].id, MAIN_LANE);
        assert!(d.lanes.len() >= 3);
        assert!(d.lanes.iter().any(|l| !l.segments.is_empty() && l.id != MAIN_LANE));
        assert!(d.files.first().is_some_and(|f| f.edits > 0));
        assert!(d.file_total >= d.files.len());
        assert!(!d.activity.is_empty());
        assert_eq!(d.activity[0].tone, ActivityTone::Status);
        assert!(d.window_secs <= DETAIL_SECS);
        assert_eq!(clock("2026-12-15T10:02:03Z", &TimeZone::UTC), "10:02:03");
        assert_eq!(clock("bad", &TimeZone::UTC), "");
    }

    #[test]
    fn files_sort_edits_first_and_cap() {
        let s =
            |id: &str, p: &str, access: &str, start: &str| ToolSpan { id: id.into(), path: Some(p.into()), access: Some(access.into()), start: start.into(), ..Default::default() };
        let list = [s("1", "/a", "read", "2026-12-15T10:00:00Z"), s("2", "/b", "edit", "2026-12-15T09:00:00Z"), s("3", "/a", "read", "2026-12-15T10:01:00Z")];
        let refs: Vec<&ToolSpan> = list.iter().collect();
        let (v, total) = files_touched(&refs);
        assert_eq!(total, 2);
        assert_eq!(v[0].path, "/b");
        assert_eq!(v[1].reads, 2);
    }
}
