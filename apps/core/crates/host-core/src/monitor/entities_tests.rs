use std::sync::{Arc, Mutex};

use core_store::MonitorEvent;
use serde_json::{json, Value};

use super::pump_tests::{terminal, wait_until, Fake};
use super::{EntityParts, HostZone, Pump, PumpConfig, VmFrame, VmInputs, VmSink};
use crate::sync::lock;
use crate::term_hub::TermBoard;

#[derive(Default)]
struct Frames(Mutex<Vec<VmFrame>>);

impl VmSink for Frames {
    fn on_vm_frame(&self, frame: VmFrame) {
        lock(&self.0).push(frame);
    }
}

impl Frames {
    fn parts(&self) -> Vec<EntityParts> {
        lock(&self.0).iter().filter_map(VmFrame::entities).collect()
    }
}

fn event(v: Value) -> MonitorEvent {
    serde_json::from_value(v).unwrap()
}

fn rig() -> (Arc<Fake>, Arc<Frames>, Pump) {
    let fake = Arc::new(Fake::default());
    *lock(&fake.terminals) = vec![terminal("t1", "waiting"), terminal("t2", "idle")];
    *lock(&fake.seq) = 1;
    let inputs = Arc::new(VmInputs::new(Arc::new(TermBoard::default()), HostZone::fixed(0), 60_000));
    let rec = Arc::new(Frames::default());
    let pump = Pump::with_source(fake.clone(), rec.clone(), PumpConfig { inputs, ..PumpConfig::default() });
    wait_until("first frame", || pump.snapshot().rev.0 >= 1);
    (fake, rec, pump)
}

fn span(id: &str, terminal: &str, end: Option<&str>) -> Value {
    let mut s = json!({ "id": id, "terminalId": terminal, "agentId": "a", "tool": "Edit", "start": "2026-12-16T10:00:00.000Z", "path": "/w/a.rs", "access": "write" });
    if let Some(e) = end {
        s["end"] = json!(e);
    }
    s
}

#[test]
fn the_first_frame_carries_every_entity_kind() {
    let (_fake, rec, _pump) = rig();
    let first = rec.parts().into_iter().next().expect("entities in the full frame");
    assert!(first.full);
    assert_eq!(first.terminals.len(), 2);
    assert!(first.terminals.iter().any(|t| t.contains("\"id\":\"t1\"")));
    assert!(first.agents.is_empty() && first.activity.is_empty() && first.spans.is_empty());
    assert_eq!(first.limits.as_deref(), Some("null"));
    assert_eq!(first.favorites.as_deref(), Some("[]"));
    assert_eq!(first.snoozes.as_deref(), Some("{}"));
    assert_eq!(first.usage.as_deref(), Some("null"));
}

#[test]
fn deltas_carry_only_what_changed() {
    let (fake, rec, pump) = rig();
    let n = rec.parts().len();
    fake.emit(vec![
        event(json!({ "type": "terminal.updated", "payload": { "id": "t2", "status": "working" } })),
        event(json!({ "type": "activity", "payload": { "id": "e1", "terminalId": "t1", "kind": "terminal.status", "at": "2026-12-16T10:00:00.000Z" } })),
        event(json!({ "type": "activity", "payload": { "id": "e2", "terminalId": "t1", "kind": "terminal.status", "at": "2026-12-16T10:00:01.000Z" } })),
        event(json!({ "type": "tool.span", "payload": span("s1", "t1", None) })),
        event(json!({ "type": "limits.updated", "payload": { "updatedAt": "2026-12-16T10:00:00.000Z", "fiveHour": { "usedPct": 40 } } })),
        event(json!({ "type": "favorites.updated", "payload": { "favorites": [{ "dir": "/w", "label": "w", "addedAt": "2026-12-16T10:00:00.000Z" }] } })),
        event(json!({ "type": "snooze.updated", "payload": { "snoozes": { "t1": { "until": 1_900_000_000_000_i64 } } } })),
    ]);
    wait_until("delta frame", || rec.parts().len() > n);
    let all = rec.parts();
    let merged: Vec<&EntityParts> = all[n..].iter().collect();
    let d = merged.last().unwrap();
    assert!(!d.full);
    assert_eq!(merged.iter().map(|p| p.terminals.len()).sum::<usize>(), 1);
    assert!(merged.iter().flat_map(|p| p.terminals.iter()).all(|t| t.contains("\"id\":\"t2\"") && t.contains("working")));
    let activity: Vec<&String> = merged.iter().flat_map(|p| p.activity.iter()).collect();
    assert_eq!(activity.len(), 2);
    assert!(activity[0].contains("\"e1\"") && activity[1].contains("\"e2\""), "activity goes oldest first");
    let spans: Vec<Value> = merged.iter().flat_map(|p| p.spans.iter()).map(|s| serde_json::from_str(s).unwrap()).collect();
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0]["terminalId"], "t1");
    assert_eq!(spans[0]["spans"][0]["path"], "/w/a.rs");
    assert!(merged.iter().any(|p| p.limits.as_deref().is_some_and(|l| l.contains("usedPct"))));
    assert!(merged.iter().any(|p| p.favorites.as_deref().is_some_and(|f| f.contains("\"/w\""))));
    assert!(merged.iter().any(|p| p.snoozes.as_deref().is_some_and(|s| s.contains("\"t1\""))));
    assert!(merged.iter().all(|p| p.usage.is_none()));
    let n = rec.parts().len();
    fake.emit(vec![event(json!({ "type": "terminal.removed", "payload": { "id": "t1" } }))]);
    wait_until("removal frame", || rec.parts().len() > n);
    let last = rec.parts().pop().unwrap();
    assert_eq!(last.spans_removed, vec!["t1".to_string()]);
    assert!(last.terminals.is_empty() && last.activity.is_empty());
    let frame = lock(&rec.0).last().cloned().unwrap();
    assert_eq!(frame.frame.changes.terminals.removed.len(), 1);
    assert!(frame.snapshot.rev <= pump.snapshot().rev);
    assert!(!frame.snapshot.state.terminals.contains("t1"));
}

#[test]
fn span_data_marks_every_touched_terminal() {
    let (fake, rec, _pump) = rig();
    fake.emit(vec![event(json!({ "type": "tool.span", "payload": span("s1", "t1", Some("2026-12-16T10:00:02.000Z")) }))]);
    wait_until("span", || rec.parts().iter().any(|p| !p.spans.is_empty()));
    let n = rec.parts().len();
    fake.emit(vec![event(json!({ "type": "toolSpans.data", "payload": { "spans": [span("s2", "t2", None)] } }))]);
    wait_until("span data", || rec.parts().len() > n);
    let last = rec.parts().pop().unwrap();
    let mut ids: Vec<String> = last.spans.iter().map(|s| serde_json::from_str::<Value>(s).unwrap()["terminalId"].as_str().unwrap().to_string()).collect();
    ids.sort();
    assert_eq!(ids, vec!["t1".to_string(), "t2".to_string()]);
}

#[test]
fn a_frame_without_data_has_no_entities() {
    let frame = VmFrame {
        frame: core_vm::frame::Frame {
            rev: core_vm::frame::Rev(0),
            base_rev: core_vm::frame::Rev(0),
            full: true,
            changes: core_vm::frame::Changes::default(),
            terminal_order: None,
            order_changed: false,
            header: None,
            urgent: false,
        },
        rail: None,
        tree: None,
        status_bar: None,
        inbox: None,
        usage: None,
        snapshot: Arc::default(),
    };
    assert!(frame.entities().is_none());
}

#[test]
fn history_events_reach_the_entity_parts() {
    let (fake, rec, _pump) = rig();
    assert!(rec.parts().iter().all(|p| p.history.is_none()));
    let n = rec.parts().len();
    let record = json!({ "id": "r1", "title": "One", "endedAt": "2026-12-16T10:00:00.000Z", "inputTokens": 1, "outputTokens": 2, "cacheReadTokens": 3, "subagents": 0 });
    fake.emit(vec![
        event(json!({ "type": "history.data", "payload": { "sessions": [record] } })),
        event(json!({ "type": "heatmap.data", "payload": { "days": [{ "day": "2026-12-16", "hours": [0, 1, 2] }] } })),
        event(json!({
            "type": "toolstats.data",
            "payload": { "days": 7, "project": null, "projects": [], "tools": [{ "name": "Edit", "n": 3, "errors": 1 }], "skills": [], "agents": [], "mcp": [], "used30": { "skills": [], "mcp": [] } }
        })),
    ]);
    wait_until("history frame", || rec.parts()[n..].iter().any(|p| p.history.as_ref().is_some_and(|h| h.tool_stats.is_some())));
    let h = rec.parts().into_iter().rev().find_map(|p| p.history).unwrap();
    let sessions = h.sessions.expect("sessions loaded");
    assert_eq!(sessions.len(), 1);
    assert!(sessions[0].contains("\"id\":\"r1\""));
    assert!(h.heatmap.as_deref().is_some_and(|t| t.contains("2026-12-16")));
    assert!(h.tool_stats.as_deref().is_some_and(|t| t.contains("\"Edit\"")));
    assert!(h.timeline.is_none());
}

#[test]
fn prompt_search_events_reach_the_entity_parts() {
    let (fake, rec, _pump) = rig();
    fake.emit(vec![
        event(json!({ "type": "history.data", "payload": { "sessions": [json!({ "id": "r1", "title": "One", "endedAt": "2026-12-16T10:00:00.000Z", "inputTokens": 1, "outputTokens": 2, "cacheReadTokens": 3, "subagents": 0 })] } })),
        event(json!({ "type": "heatmap.data", "payload": { "days": [{ "day": "2026-12-16", "hours": [0, 1, 2] }] } })),
    ]);
    wait_until("history frame", || rec.parts().iter().any(|p| p.history.as_ref().is_some_and(|h| h.heatmap.is_some())));
    let n = rec.parts().len();
    let hit = json!({ "sessionId": "11111111-2222-3333-4444-555555555555", "cwd": "/tmp/p", "cwdExists": true, "lastAt": "2026-12-16T10:00:00.000Z", "matches": 2, "snippets": ["fix the bug"] });
    fake.emit(vec![
        event(json!({ "type": "promptSearch.progress", "payload": { "searchId": "s1", "filesDone": 2, "filesTotal": 5, "hits": [hit] } })),
        event(json!({ "type": "promptSearch.done", "payload": { "searchId": "s1", "state": "done", "filesDone": 5, "filesTotal": 5, "sessions": 1 } })),
    ]);
    wait_until("prompt search frame", || rec.parts()[n..].iter().any(|p| p.history.as_ref().is_some_and(|h| h.prompt_search.as_deref().is_some_and(|t| t.contains("\"state\":\"done\"")))));
    let h = rec.parts().into_iter().rev().find_map(|p| p.history).unwrap();
    assert!(h.sessions.is_none() && h.heatmap.is_none() && h.timeline.is_none() && h.tool_stats.is_none());
    assert!(rec.parts()[n..].iter().filter_map(|p| p.history.as_ref()).all(|h| h.sessions.is_none() && h.heatmap.is_none()));
    let text = h.prompt_search.expect("prompt search part");
    assert!(text.contains("\"searchId\":\"s1\""));
    assert!(text.contains("fix the bug"));
    assert!(text.contains("\"filesTotal\":5"));
}
