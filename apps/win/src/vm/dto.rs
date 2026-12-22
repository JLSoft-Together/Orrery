use super::dto_marks::{PortConflict, SnoozeEntry, SnoozesData};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const NOTIFY_UPDATE: &str = "notify.update";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Terminal {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claude_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex_session_id: Option<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claude_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<GitDiffStat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_process_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_hit: Option<super::dto_marks::LimitHit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denied_count: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub denied_tools: Vec<String>,
}

impl Terminal {
    pub fn pids(&self) -> Vec<u32> {
        [self.process_id, self.parent_process_id].into_iter().flatten().filter(|p| *p > 0).collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GitDiffStat {
    pub files: u32,
    pub insertions: u32,
    pub deletions: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Agent {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub terminal_id: String,
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_tool: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_tool_summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_tool_started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_pct: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ActivityData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Activity {
    pub id: String,
    pub at: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ActivityData>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LimitWindow {
    pub used_pct: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resets_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlanLimits {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub five_hour: Option<LimitWindow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seven_day: Option<LimitWindow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolSpan {
    pub id: String,
    pub terminal_id: String,
    pub agent_id: String,
    pub tool: String,
    pub start: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolSpansData {
    pub spans: Vec<ToolSpan>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UsageBucket {
    pub key: String,
    pub day: String,
    pub model: String,
    pub project: String,
    pub messages: u64,
    pub input: u64,
    pub output: u64,
    #[serde(rename = "cacheWrite5m")]
    pub cache_write_5m: u64,
    #[serde(rename = "cacheWrite1h")]
    pub cache_write_1h: u64,
    pub cache_read: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UsageScan {
    pub state: String,
    pub files_done: u64,
    pub files_total: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UsageSnapshot {
    pub buckets: Vec<UsageBucket>,
    pub scan: UsageScan,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UsageBuckets {
    pub buckets: Vec<UsageBucket>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ResourceTotals {
    pub ram_bytes: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Resources {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totals: Option<ResourceTotals>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<PortConflict>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Snapshot {
    pub terminals: Vec<Terminal>,
    pub agents: Vec<Agent>,
    pub activity: Vec<Activity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<PlanLimits>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex_limits: Option<PlanLimits>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<Resources>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<UsageSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snoozes: Option<BTreeMap<String, SnoozeEntry>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Snapshot(Box<Snapshot>),
    TerminalUpsert(Terminal),
    TerminalPatch(Map<String, Value>),
    TerminalRemoved(String),
    AgentUpsert(Agent),
    AgentPatch(Map<String, Value>),
    AgentRemoved(String),
    Activity(Activity),
    Limits(PlanLimits),
    CodexLimits(PlanLimits),
    Resources(Resources),
    ToolSpan(ToolSpan),
    ToolSpans(Vec<ToolSpan>),
    UsageReset(UsageSnapshot),
    UsageUpdated(Vec<UsageBucket>),
    UsageScan(UsageScan),
    Snoozes(BTreeMap<String, SnoozeEntry>),
    Jobs(Vec<core_vm::derive::recap::BackgroundJob>),
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    payload: Value,
}

#[derive(Deserialize)]
struct Frame {
    #[serde(default)]
    events: Vec<Value>,
}

fn id_of(v: &Value) -> Option<String> {
    v.get("id")?.as_str().map(str::to_owned)
}

fn object(v: Value) -> Option<Map<String, Value>> {
    match v {
        Value::Object(m) if m.get("id").is_some_and(Value::is_string) => Some(m),
        _ => None,
    }
}

pub fn parse_event(v: Value) -> Option<Event> {
    let env: Envelope = serde_json::from_value(v).ok()?;
    let p = env.payload;
    Some(match env.kind.as_str() {
        "snapshot" => Event::Snapshot(Box::new(serde_json::from_value(p).ok()?)),
        "terminal.created" => Event::TerminalUpsert(serde_json::from_value(p).ok()?),
        "terminal.updated" => Event::TerminalPatch(object(p)?),
        "terminal.removed" => Event::TerminalRemoved(id_of(&p)?),
        "agent.created" => Event::AgentUpsert(serde_json::from_value(p).ok()?),
        "agent.updated" => Event::AgentPatch(object(p)?),
        "agent.removed" => Event::AgentRemoved(id_of(&p)?),
        "activity" => Event::Activity(serde_json::from_value(p).ok()?),
        "limits.updated" => Event::Limits(serde_json::from_value(p).ok()?),
        "codexLimits.updated" => Event::CodexLimits(serde_json::from_value(p).ok()?),
        "resources" => Event::Resources(serde_json::from_value(p).ok()?),
        "tool.span" => Event::ToolSpan(serde_json::from_value(p).ok()?),
        "toolSpans.data" => Event::ToolSpans(serde_json::from_value::<ToolSpansData>(p).ok()?.spans),
        "jobs.updated" => Event::Jobs(serde_json::from_value(p.get("jobs")?.clone()).ok()?),
        "usage.reset" => Event::UsageReset(serde_json::from_value(p).ok()?),
        "usage.updated" => Event::UsageUpdated(serde_json::from_value::<UsageBuckets>(p).ok()?.buckets),
        "usage.scan" => Event::UsageScan(serde_json::from_value(p).ok()?),
        "snooze.updated" => Event::Snoozes(serde_json::from_value::<SnoozesData>(p).ok()?.snoozes),
        _ => return None,
    })
}

pub fn parse_frame(text: &str) -> Vec<Event> {
    let Ok(frame) = serde_json::from_str::<Frame>(text) else { return Vec::new() };
    frame.events.into_iter().filter_map(parse_event).collect()
}

pub fn apply_patch<T: Serialize + for<'de> Deserialize<'de>>(base: &T, patch: &Map<String, Value>) -> Option<T> {
    let Value::Object(mut obj) = serde_json::to_value(base).ok()? else { return None };
    for (k, v) in patch {
        if v.is_null() {
            obj.remove(k);
        } else {
            obj.insert(k.clone(), v.clone());
        }
    }
    serde_json::from_value(Value::Object(obj)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn frame_parses_known_and_skips_unknown() {
        let text = json!({"seq": 3, "events": [
            {"type": "terminal.created", "payload": {"id": "t1", "title": "x", "status": "working", "extra": 1}},
            {"type": "office.snapshot", "payload": {}},
            {"type": "agent.removed", "payload": {"id": "a1"}}
        ]})
        .to_string();
        let ev = parse_frame(&text);
        assert_eq!(ev.len(), 2);
        assert!(matches!(&ev[0], Event::TerminalUpsert(t) if t.id == "t1" && t.status == "working"));
        assert_eq!(ev[1], Event::AgentRemoved("a1".into()));
    }

    #[test]
    fn patch_sets_and_clears_fields() {
        let t = Terminal { id: "t".into(), title: "a".into(), waiting_for: Some("ok?".into()), ..Default::default() };
        let patch = json!({"id": "t", "title": "b", "waitingFor": null}).as_object().cloned().unwrap_or_default();
        let out = apply_patch(&t, &patch).unwrap_or_default();
        assert_eq!(out.title, "b");
        assert_eq!(out.waiting_for, None);
    }

    #[test]
    fn spans_and_usage_parse() {
        let text = json!({"seq": 1, "events": [
            {"type": "tool.span", "payload": {"id": "s1", "terminalId": "t", "agentId": "a", "tool": "Edit", "start": "2026-12-15T10:00:00Z", "path": "/r/a.rs", "access": "edit"}},
            {"type": "toolSpans.data", "payload": {"spans": [{"id": "s2", "terminalId": "t", "agentId": "a", "tool": "Read", "start": "x", "end": "y", "outcome": "ok"}]}},
            {"type": "usage.updated", "payload": {"buckets": [{"key": "k", "day": "2026-12-15", "model": "opus", "project": "/r", "messages": 2, "input": 10, "output": 5, "cacheWrite5m": 1, "cacheWrite1h": 2, "cacheRead": 3}]}},
            {"type": "usage.scan", "payload": {"state": "done", "filesDone": 4, "filesTotal": 4}},
            {"type": "limits.updated", "payload": {"fiveHour": {"usedPct": 12.5, "resetsAt": "2026-12-15T12:00:00Z"}, "updatedAt": "x"}}
        ]})
        .to_string();
        let ev = parse_frame(&text);
        assert_eq!(ev.len(), 5);
        assert!(matches!(&ev[0], Event::ToolSpan(s) if s.path.as_deref() == Some("/r/a.rs") && s.access.as_deref() == Some("edit")));
        assert!(matches!(&ev[1], Event::ToolSpans(v) if v.len() == 1 && v[0].outcome.as_deref() == Some("ok")));
        assert!(matches!(&ev[2], Event::UsageUpdated(b) if b[0].cache_write_1h == 2 && b[0].cache_read == 3));
        assert!(matches!(&ev[3], Event::UsageScan(s) if s.files_total == 4));
        assert!(matches!(&ev[4], Event::Limits(l) if l.five_hour.as_ref().and_then(|w| w.resets_at.as_deref()) == Some("2026-12-15T12:00:00Z")));
    }

    #[test]
    fn bad_json_is_ignored() {
        assert!(parse_frame("not json").is_empty());
        assert!(parse_frame("{\"events\": [{\"type\": \"terminal.updated\", \"payload\": 3}]}").is_empty());
    }
}
