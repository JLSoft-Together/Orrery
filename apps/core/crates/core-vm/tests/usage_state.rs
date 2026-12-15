mod vm_common;

use core_vm::derive::usage::{UsageQuery, UsageView};
use serde_json::{json, Value};
use vm_common::*;

fn bucket(key: &str, day: &str, input: u64) -> Value {
    json!({ "key": key, "day": day, "model": "claude-opus-4", "project": "/w/a", "messages": 1, "input": input, "output": 1, "cacheWrite5m": 0, "cacheWrite1h": 0, "cacheRead": 0 })
}

fn record(id: &str) -> Value {
    json!({ "id": id, "title": id, "endedAt": "2026-12-15T10:00:00.000Z", "inputTokens": 1, "outputTokens": 1, "cacheReadTokens": 0, "subagents": 0 })
}

#[test]
fn usage_buckets_keep_insert_order_and_replace_in_place() {
    let mut sim = Sim::default();
    let usage = json!({ "buckets": [bucket("b1", "2026-12-14", 10), bucket("b2", "2026-12-15", 20)], "scan": { "state": "ready", "filesDone": 2, "filesTotal": 2 }, "roots": { "/w/a/src": "/w/a" } });
    sim.on_message(msg(1, json!([snapshot(json!({ "usage": usage }))])));
    assert!(sim.state().usage.received);
    assert_eq!(sim.state().usage.roots.get("/w/a/src").map(String::as_str), Some("/w/a"));
    sim.on_message(msg(2, json!([{ "type": "usage.updated", "payload": { "buckets": [bucket("b3", "2026-12-15", 5), bucket("b1", "2026-12-14", 99)] } }])));
    let keys: Vec<&str> = sim.state().usage.buckets.iter().map(|b| b.key.as_str()).collect();
    assert_eq!(keys, ["b1", "b2", "b3"]);
    assert_eq!(sim.state().usage.buckets[0].input, 99);
    sim.on_message(msg(3, json!([{ "type": "usage.roots", "payload": { "roots": { "/w/b/x": "/w/b" } } }])));
    assert_eq!(sim.state().usage.roots.len(), 2);
    sim.on_message(msg(4, json!([{ "type": "usage.scan", "payload": { "state": "scanning", "filesDone": 1, "filesTotal": 9 } }])));
    assert_eq!(sim.state().usage.scan.as_ref().map(|s| s.files_total), Some(9));
    let q = UsageQuery { today: "2026-12-15".into(), ..UsageQuery::default() };
    let view = UsageView::compute(&sim.state().usage.buckets, &sim.state().usage.roots, &q);
    assert_eq!(view.totals.input, 124);
    sim.on_message(msg(5, json!([{ "type": "usage.reset", "payload": { "buckets": [bucket("b9", "2026-12-15", 1)], "scan": { "state": "idle", "filesDone": 0, "filesTotal": 0 } } }])));
    assert_eq!(sim.state().usage.buckets.len(), 1);
    assert!(sim.state().usage.roots.is_empty());
}

#[test]
fn history_adds_only_after_load_and_a_snapshot_invalidates() {
    let mut sim = Sim::default();
    sim.on_message(msg(1, json!([snapshot(json!({}))])));
    sim.on_message(msg(2, json!([{ "type": "history.added", "payload": record("h0") }])));
    assert!(sim.state().history.sessions.is_empty());
    sim.on_message(msg(3, json!([{ "type": "history.data", "payload": { "sessions": [record("h1"), record("h2")] } }])));
    sim.on_message(msg(4, json!([{ "type": "history.added", "payload": record("h2") }])));
    let ids: Vec<&str> = sim.state().history.sessions.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["h2", "h1"]);
    sim.on_message(msg(5, json!([snapshot(json!({}))])));
    assert!(!sim.state().history.loaded);
}
