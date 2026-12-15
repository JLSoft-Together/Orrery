mod vm_common;

use core_store::extra::PlanLimits;
use core_store::{ActivityEvent, MonitorSnapshot, ServerMessage};
use core_vm::entities::{agents_by_terminal, dir_key, parse_ms, Activity, Extras, Favorites, ACTIVITY_LIMIT, TOOL_ACTIVITY_LIMIT};
use serde_json::{json, Value};
use vm_common::*;

#[test]
fn hydrates_from_snapshot_and_applies_patches_with_null_clearing_fields() {
    let mut sim = Sim::default();
    let main = agent("t1:main", "t1", json!({ "role": "main", "parentId": null }));
    sim.on_message(msg(5, json!([snapshot(json!({ "agents": [main, agent("a1", "t1", json!({}))] }))])));
    assert_eq!(sim.state().terminals.len(), 1);
    assert_eq!(agents_by_terminal(&sim.state().agents)["t1"][0].role.as_str(), "main");
    sim.on_message(msg(6, json!([{ "type": "terminal.updated", "payload": { "id": "t1", "title": "Android Ads", "status": "waiting", "waitingFor": "permission prompt" } }])));
    let t = sim.state().terminals.get("t1").cloned().unwrap();
    assert_eq!((t.title.as_str(), t.status.as_str(), t.waiting_for.as_deref()), ("Android Ads", "waiting", Some("permission prompt")));
    sim.on_message(msg(7, json!([{ "type": "terminal.updated", "payload": { "id": "t1", "status": "idle", "waitingFor": null } }])));
    assert!(sim.state().terminals.get("t1").unwrap().waiting_for.is_none());
    let bad = json!({ "seq": 8, "events": [{ "type": "agent.updated", "payload": { "id": "a1", "status": "teleporting" } }] });
    assert!(serde_json::from_value::<ServerMessage>(bad).is_err());
}

#[test]
fn keeps_codex_limits_apart_from_claude_plan_limits() {
    let mut sim = Sim::default();
    let codex = json!({ "fiveHour": { "usedPct": 12 }, "updatedAt": "2026-10-11T10:00:00.000Z", "plan": "plus" });
    sim.on_message(msg(1, json!([snapshot(json!({ "codexLimits": codex }))])));
    assert_eq!(sim.state().extras.codex_limits.as_ref().and_then(|l| l.plan.as_deref()), Some("plus"));
    assert!(sim.state().extras.limits.is_none());
    let mut next = codex.clone();
    next["fiveHour"] = json!({ "usedPct": 40 });
    sim.on_message(msg(2, json!([{ "type": "codexLimits.updated", "payload": next }])));
    let pct = sim.state().extras.codex_limits.as_ref().and_then(|l| l.five_hour.as_ref()).map(|w| serde_json::to_value(w).unwrap()["usedPct"].clone());
    assert_eq!(pct, Some(json!(40)));
    assert!(sim.state().extras.limits.is_none());
}

#[test]
fn shows_sessions_loading_from_the_snapshot_until_the_collector_reports_the_first_pass_done() {
    let mut sim = Sim::default();
    sim.on_message(msg(1, json!([snapshot(json!({ "terminals": [], "loading": true }))])));
    assert!(sim.state().sessions_loading);
    sim.on_message(msg(2, json!([{ "type": "terminal.created", "payload": terminal("t9", json!({})) }])));
    assert!(sim.state().terminals.contains("t9"));
    sim.on_message(msg(3, json!([{ "type": "sessions.loading", "payload": { "loading": false } }])));
    assert!(!sim.state().sessions_loading);
    sim.on_message(msg(4, json!([snapshot(json!({}))])));
    assert!(!sim.state().sessions_loading);
}

#[test]
fn ignores_events_after_a_seq_gap_until_a_new_snapshot_arrives() {
    let mut sim = Sim::default();
    sim.on_message(msg(1, json!([snapshot(json!({}))])));
    sim.on_message(msg(3, json!([{ "type": "terminal.removed", "payload": { "id": "t1" } }])));
    assert!(sim.state().terminals.contains("t1"));
    sim.on_message(msg(4, json!([snap_with(vec![terminal("t2", json!({}))], vec![])])));
    assert_eq!(sim.terminal_ids(), vec!["t2"]);
    sim.on_message(msg(5, json!([{ "type": "terminal.created", "payload": terminal("t3", json!({})) }])));
    assert!(sim.state().terminals.contains("t3"));
}

#[test]
fn ignores_malformed_and_unknown_messages() {
    assert!(serde_json::from_str::<ServerMessage>("not json").is_err());
    assert!(serde_json::from_value::<ServerMessage>(json!({ "hello": 1 })).is_err());
    assert!(serde_json::from_value::<ServerMessage>(json!({ "seq": 2, "events": [{ "type": "future.event", "payload": {} }] })).is_err());
    let mut sim = Sim::default();
    sim.on_message(msg(1, json!([snapshot(json!({}))])));
    assert_eq!(sim.state().terminals.len(), 1);
}

fn activity(id: &str, kind: &str, at: &str) -> ActivityEvent {
    serde_json::from_value(json!({ "id": id, "at": at, "kind": kind })).unwrap()
}

#[test]
fn caps_activity_and_dedupes_by_id() {
    let mut store = Activity::default();
    let many: Vec<ActivityEvent> = (0..ACTIVITY_LIMIT + 50).map(|i| activity(&format!("e{i}"), "agent.started", "2026-10-07T10:00:00.000Z")).collect();
    store.push(&many.iter().collect::<Vec<_>>());
    store.push(&[many.last().unwrap()]);
    assert_eq!(store.items().len(), ACTIVITY_LIMIT);
    assert_eq!(store.items()[0].id, format!("e{}", ACTIVITY_LIMIT + 49));
}

#[test]
fn keeps_tool_events_from_evicting_other_activity() {
    let mut store = Activity::default();
    store.push(&[&activity("wait", "terminal.status", "2026-10-07T10:00:00.000Z")]);
    let tools: Vec<ActivityEvent> = (0..TOOL_ACTIVITY_LIMIT + 20).map(|i| activity(&format!("t{i}"), "tool.started", "2026-10-07T10:00:01.000Z")).collect();
    store.push(&tools.iter().collect::<Vec<_>>());
    assert_eq!(store.items().len(), TOOL_ACTIVITY_LIMIT + 1);
    assert_eq!(store.items().last().unwrap().id, "wait");
}

fn span(id: &str, terminal_id: &str, over: Value) -> Value {
    let mut s = json!({ "id": id, "terminalId": terminal_id, "agentId": format!("{terminal_id}:main"), "tool": "Bash", "start": "2026-10-09T10:00:00.000Z" });
    merge(&mut s, over);
    s
}

struct Spans {
    sim: Sim,
    seq: i64,
}

impl Spans {
    fn new() -> Spans {
        Spans { sim: Sim::default(), seq: 0 }
    }

    fn live(&mut self, event: Value) {
        self.sim.on_message(msg(self.seq, json!([event])));
        self.seq += 1;
    }

    fn direct(&mut self, event: Value) {
        self.sim.on_message(direct(json!([event])));
    }

    fn ids(&self, terminal: Option<&str>) -> Vec<String> {
        let mut v: Vec<String> = self.sim.state().tool_spans.spans_for(terminal).iter().map(|s| s.id.clone()).collect();
        v.sort();
        v
    }
}

#[test]
fn upserts_tool_span_events_by_id() {
    let mut s = Spans::new();
    s.live(json!({ "type": "tool.span", "payload": span("a", "t1", json!({})) }));
    s.live(json!({ "type": "tool.span", "payload": span("a", "t1", json!({ "end": "2026-10-09T10:00:05.000Z", "outcome": "ok" })) }));
    let spans = s.sim.state().tool_spans.spans_for(Some("t1"));
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].end.as_deref(), Some("2026-10-09T10:00:05.000Z"));
}

#[test]
fn keeps_a_closed_span_over_an_older_open_copy() {
    let mut s = Spans::new();
    let closed = span("a", "t1", json!({ "end": "2026-10-09T10:00:05.000Z", "outcome": "ok" }));
    s.live(json!({ "type": "tool.span", "payload": closed }));
    s.direct(json!({ "type": "toolSpans.data", "payload": { "terminalId": "t1", "spans": [span("a", "t1", json!({}))] } }));
    let spans = s.sim.state().tool_spans.spans_for(Some("t1"));
    assert_eq!(spans.iter().map(|x| serde_json::to_value(x.as_ref()).unwrap()).collect::<Vec<_>>(), vec![closed]);
}

#[test]
fn tool_spans_data_replaces_only_its_scope_and_since_range() {
    let mut s = Spans::new();
    s.live(json!({ "type": "tool.span", "payload": span("other", "t2", json!({})) }));
    s.live(json!({ "type": "tool.span", "payload": span("old", "t1", json!({ "end": "2026-10-09T09:00:05.000Z" })) }));
    s.live(json!({ "type": "tool.span", "payload": span("stale", "t1", json!({ "end": "2026-10-09T10:00:05.000Z" })) }));
    s.direct(json!({ "type": "toolSpans.data", "payload": { "terminalId": "t1", "since": "2026-10-09T09:30:00.000Z", "spans": [span("fresh", "t1", json!({}))] } }));
    assert_eq!(s.ids(Some("t2")), vec!["other"]);
    assert_eq!(s.ids(Some("t1")), vec!["fresh", "old"]);
    assert_eq!(s.ids(None), vec!["fresh", "old", "other"]);
}

#[test]
fn drops_spans_of_a_removed_terminal() {
    let mut s = Spans::new();
    s.live(json!({ "type": "tool.span", "payload": span("a", "t1", json!({})) }));
    s.live(json!({ "type": "terminal.removed", "payload": { "id": "t1" } }));
    assert!(s.ids(Some("t1")).is_empty());
}

#[test]
fn prunes_closed_spans_older_than_2h() {
    let mut s = Spans::new();
    s.live(json!({ "type": "tool.span", "payload": span("gone", "t1", json!({ "end": "2026-10-09T09:59:00.000Z" })) }));
    s.live(json!({ "type": "tool.span", "payload": span("kept", "t1", json!({ "end": "2026-10-09T10:30:00.000Z" })) }));
    s.live(json!({ "type": "tool.span", "payload": span("open", "t1", json!({})) }));
    let mut state = s.sim.state().clone();
    let before = state.tool_spans.version();
    assert!(state.tool_spans.prune(parse_ms("2026-10-09T12:00:00.000Z")));
    let mut ids: Vec<String> = state.tool_spans.spans_for(Some("t1")).iter().map(|x| x.id.clone()).collect();
    ids.sort();
    assert_eq!(ids, vec!["kept", "open"]);
    assert!(state.tool_spans.version() > before);
}

fn limits() -> Value {
    json!({
        "updatedAt": "2026-12-01T10:00:00.000Z",
        "fiveHour": { "usedPct": 10 },
        "byHome": {
            "aaaaaaaaaaaa": { "updatedAt": "2026-12-01T10:00:00.000Z", "fiveHour": { "usedPct": 10 } },
            "bbbbbbbbbbbb": { "updatedAt": "2026-12-01T09:00:00.000Z", "fiveHour": { "usedPct": 80 } }
        }
    })
}

fn snapshot_with(over: Value) -> MonitorSnapshot {
    serde_json::from_value(snapshot(over)["payload"].clone()).unwrap()
}

#[test]
fn keeps_by_home_from_the_snapshot_and_from_live_updates() {
    let mut store = Extras::default();
    store.hydrate(&snapshot_with(json!({ "limits": limits() })));
    let homes: Vec<String> = store.limits.as_ref().and_then(|l| l.by_home.as_ref()).map(|h| h.keys().cloned().collect()).unwrap_or_default();
    assert_eq!(homes, vec!["aaaaaaaaaaaa", "bbbbbbbbbbbb"]);
    store.limits = Some(serde_json::from_value::<PlanLimits>(json!({ "updatedAt": "x", "fiveHour": { "usedPct": 1 } })).unwrap());
    assert!(store.limits.as_ref().unwrap().by_home.is_none());
    store.limits = Some(serde_json::from_value(limits()).unwrap());
    let b = serde_json::to_value(store.limits.as_ref().unwrap()).unwrap();
    assert_eq!(b["byHome"]["bbbbbbbbbbbb"]["fiveHour"]["usedPct"], json!(80));
}

#[test]
fn still_reads_a_snapshot_without_by_home() {
    let mut store = Extras::default();
    store.hydrate(&snapshot_with(json!({ "limits": { "updatedAt": "x", "sevenDay": { "usedPct": 3 } } })));
    let v = serde_json::to_value(store.limits.as_ref().unwrap()).unwrap();
    assert_eq!(v["sevenDay"]["usedPct"], json!(3));
    assert!(store.limits.as_ref().unwrap().by_home.is_none());
}

#[test]
fn favorites_move_has_and_reject_like_the_store() {
    let mut fav = Favorites::default();
    let f = |dir: &str| serde_json::from_value(json!({ "dir": dir, "label": dir, "addedAt": "2026-10-07T10:00:00.000Z" })).unwrap();
    fav.replace_all(&[f("C:/A/"), f("D:\\b"), f("e")]);
    assert!(fav.has(Some("c:\\a")));
    assert!(!fav.has(Some("")) && !fav.has(None));
    fav.move_item(0, 9);
    assert_eq!(fav.list.iter().map(|x| x.dir.as_str()).collect::<Vec<_>>(), vec!["D:\\b", "e", "C:/A/"]);
    fav.move_item(7, 0);
    assert_eq!(fav.list.len(), 3);
    fav.reject("x", core_store::event::FavoriteRejectReason::Exists);
    fav.reject("y", core_store::event::FavoriteRejectReason::Limit);
    assert_eq!(fav.rejected.as_ref().map(|r| (r.dir.as_str(), r.n)), Some(("y", 2)));
    assert_eq!(dir_key("C:/Work//"), "c:\\work");
}
