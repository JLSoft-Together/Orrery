mod vm_common;

use std::sync::Arc;

use core_store::model::AgentStatus;
use core_vm::client::{Focus, Received};
use core_vm::entities::agents_by_terminal;
use core_vm::entities::subagents;
use serde_json::json;
use vm_common::*;

fn up(id: &str, title: &str) -> serde_json::Value {
    json!({ "type": "terminal.updated", "payload": { "id": id, "title": title } })
}

fn seeded(terminals: Vec<serde_json::Value>, agents: Vec<serde_json::Value>) -> Sim {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snap_with(terminals, agents)])));
    sim
}

#[test]
fn holds_incremental_events_until_the_frame_then_applies_them_in_one_go() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    assert!(sim.state().terminals.contains("t1"));
    sim.receive(msg(2, json!([up("t1", "one")])));
    sim.receive(msg(3, json!([up("t1", "two")])));
    assert_eq!(sim.title("t1").as_deref(), Some("t1"));
    sim.advance(60.0);
    assert_eq!(sim.title("t1").as_deref(), Some("two"));
}

#[test]
fn applies_a_pending_batch_by_timer_when_animation_frames_never_run() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    sim.receive(msg(2, json!([up("t1", "later")])));
    assert_eq!(sim.title("t1").as_deref(), Some("t1"));
    sim.advance(60.0);
    assert_eq!(sim.title("t1").as_deref(), Some("later"));
}

#[test]
fn keeps_event_order_for_removed_then_created_with_the_same_id_in_one_batch() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    sim.receive(msg(2, json!([{ "type": "terminal.removed", "payload": { "id": "t1" } }])));
    sim.receive(msg(3, json!([{ "type": "terminal.created", "payload": terminal("t1", json!({ "title": "reborn" })) }])));
    sim.receive(msg(4, json!([{ "type": "terminal.updated", "payload": { "id": "t1", "status": "idle" } }])));
    sim.advance(60.0);
    let t = sim.state().terminals.get("t1").cloned().unwrap();
    assert_eq!((t.title.as_str(), t.status.as_str()), ("reborn", "idle"));
}

#[test]
fn a_created_then_removed_pair_in_one_batch_leaves_nothing_behind() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    sim.receive(msg(2, json!([{ "type": "agent.created", "payload": agent("a1", "t1", json!({})) }])));
    sim.receive(msg(3, json!([{ "type": "agent.removed", "payload": { "id": "a1" } }])));
    sim.advance(60.0);
    assert!(sim.state().agents.get("a1").is_none());
}

#[test]
fn a_snapshot_flushes_the_queue_first_and_wins_over_later_events_only_by_order() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    sim.receive(msg(2, json!([{ "type": "terminal.created", "payload": terminal("t2", json!({})) }])));
    sim.receive(msg(3, json!([snap_with(vec![terminal("t9", json!({}))], vec![])])));
    assert_eq!(sim.terminal_ids(), vec!["t9"]);
    sim.receive(msg(4, json!([{ "type": "terminal.created", "payload": terminal("t3", json!({})) }])));
    sim.advance(60.0);
    assert_eq!(sim.terminal_ids(), vec!["t3", "t9"]);
}

#[test]
fn direct_replies_apply_after_the_events_queued_before_them() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    sim.receive(msg(2, json!([up("t1", "queued")])));
    sim.receive(direct(json!([up("t1", "direct")])));
    assert_eq!(sim.title("t1").as_deref(), Some("direct"));
    sim.advance(60.0);
    assert_eq!(sim.title("t1").as_deref(), Some("direct"));
}

#[test]
fn a_sequence_gap_still_triggers_a_resync_and_drops_the_message() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    let r = sim.receive(msg(5, json!([{ "type": "terminal.created", "payload": terminal("gap", json!({})) }])));
    assert_eq!(r, Received::Resync);
    sim.advance(60.0);
    assert!(!sim.state().terminals.contains("gap"));
    assert_eq!(sim.receive(msg(6, json!([up("t1", "x")]))), Received::Dropped);
}

#[test]
fn flush_applies_what_is_pending_right_away() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    sim.receive(msg(2, json!([up("t1", "now")])));
    sim.flush();
    assert_eq!(sim.title("t1").as_deref(), Some("now"));
    sim.advance(60.0);
    assert_eq!(sim.title("t1").as_deref(), Some("now"));
}

#[test]
fn many_patches_for_one_agent_in_a_batch_write_one_new_object_with_the_final_fields() {
    let mut sim = seeded(vec![terminal("t1", json!({}))], vec![agent("a1", "t1", json!({}))]);
    let before = sim.state().agents.get("a1").cloned().unwrap();
    sim.receive(msg(2, json!([{ "type": "agent.updated", "payload": { "id": "a1", "currentTool": "Bash" } }])));
    sim.receive(msg(3, json!([{ "type": "agent.updated", "payload": { "id": "a1", "currentTool": "Read", "status": "idle" } }])));
    sim.receive(msg(4, json!([{ "type": "agent.updated", "payload": { "id": "a1", "status": "unknown" } }])));
    sim.advance(60.0);
    let after = sim.state().agents.get("a1").cloned().unwrap();
    assert!(!Arc::ptr_eq(&before, &after));
    assert_eq!((after.current_tool.as_deref(), after.status), (Some("Read"), AgentStatus::Unknown));
    assert_eq!(before.status, AgentStatus::Working);
    assert!(before.current_tool.is_none());
}

#[test]
fn a_patch_that_changes_nothing_keeps_the_same_object() {
    let mut sim = seeded(vec![terminal("t1", json!({}))], vec![agent("a1", "t1", json!({ "currentTool": "Bash" }))]);
    let before = sim.state().agents.get("a1").cloned().unwrap();
    sim.receive(msg(2, json!([{ "type": "agent.updated", "payload": { "id": "a1", "currentTool": "Bash", "status": "working" } }])));
    sim.advance(60.0);
    assert!(Arc::ptr_eq(&before, sim.state().agents.get("a1").unwrap()));
}

#[test]
fn mixes_created_updated_and_removed_ids_in_one_batch() {
    let mut sim = seeded(vec![terminal("t1", json!({}))], vec![agent("a1", "t1", json!({})), agent("a2", "t1", json!({}))]);
    sim.receive(msg(
        2,
        json!([
            { "type": "agent.removed", "payload": { "id": "a1" } },
            { "type": "agent.created", "payload": agent("a3", "t1", json!({})) },
            { "type": "agent.updated", "payload": { "id": "a3", "currentTool": "Edit" } },
            { "type": "agent.updated", "payload": { "id": "a2", "status": "completed" } },
            { "type": "agent.updated", "payload": { "id": "ghost", "status": "idle" } }
        ]),
    ));
    sim.advance(60.0);
    let ids: Vec<String> = sim.state().agents.keys().map(|k| k.to_string()).collect();
    assert_eq!(ids, vec!["a2", "a3"]);
    let a3 = sim.state().agents.get("a3").cloned().unwrap();
    assert_eq!((a3.current_tool.as_deref(), a3.status), (Some("Edit"), AgentStatus::Working));
    assert_eq!(sim.state().agents.get("a2").unwrap().status, AgentStatus::Completed);
}

#[test]
fn a_patch_after_a_removal_in_the_same_batch_is_dropped_a_recreate_after_it_wins() {
    let mut sim = seeded(vec![terminal("t1", json!({}))], vec![agent("a1", "t1", json!({ "currentTool": "Bash" }))]);
    sim.receive(msg(2, json!([{ "type": "agent.removed", "payload": { "id": "a1" } }, { "type": "agent.updated", "payload": { "id": "a1", "currentTool": "Read" } }])));
    sim.advance(60.0);
    assert!(sim.state().agents.get("a1").is_none());
    sim.receive(msg(3, json!([{ "type": "agent.created", "payload": agent("a1", "t1", json!({ "currentTool": "Bash" })) }])));
    sim.advance(60.0);
    sim.receive(msg(
        4,
        json!([{ "type": "agent.removed", "payload": { "id": "a1" } }, { "type": "agent.created", "payload": agent("a1", "t1", json!({ "status": "idle" })) }]),
    ));
    sim.advance(60.0);
    let a1 = sim.state().agents.get("a1").cloned().unwrap();
    assert_eq!(a1.status, AgentStatus::Idle);
    assert!(a1.current_tool.is_none());
}

#[test]
fn derived_lists_keep_tracking_after_objects_are_replaced() {
    let main = agent("t1:main", "t1", json!({ "role": "main", "parentId": null }));
    let mut sim = seeded(vec![terminal("t1", json!({}))], vec![main, agent("a1", "t1", json!({}))]);
    let statuses = |sim: &Sim| agents_by_terminal(&sim.state().agents)["t1"].iter().map(|a| a.status.as_str()).collect::<Vec<_>>();
    assert_eq!(statuses(&sim), vec!["working", "working"]);
    sim.receive(msg(2, json!([{ "type": "agent.updated", "payload": { "id": "a1", "status": "completed" } }])));
    sim.advance(60.0);
    assert_eq!(statuses(&sim), vec!["working", "completed"]);
    assert_eq!(subagents(&sim.state().agents).len(), 1);
}

#[test]
fn deselects_a_removed_agent_after_the_batch_but_not_one_a_later_snapshot_brings_back() {
    let mut sim = seeded(vec![terminal("t1", json!({}))], vec![agent("a1", "t1", json!({}))]);
    let select = |sim: &mut Sim, a: Option<&str>| sim.client.set_focus(Focus { terminal: None, agent: a.map(str::to_string) });
    select(&mut sim, Some("a1"));
    sim.receive(msg(2, json!([{ "type": "agent.removed", "payload": { "id": "a1" } }])));
    sim.advance(60.0);
    assert_eq!(sim.client.focus().agent, None);
    sim.receive(msg(3, json!([{ "type": "agent.created", "payload": agent("a1", "t1", json!({})) }])));
    sim.advance(60.0);
    select(&mut sim, Some("a1"));
    sim.on_message(msg(4, json!([{ "type": "agent.removed", "payload": { "id": "a1" } }, snap_with(vec![terminal("t1", json!({}))], vec![agent("a1", "t1", json!({}))])])));
    assert_eq!(sim.client.focus().agent.as_deref(), Some("a1"));
}

#[test]
fn tool_spans_of_one_batch_bump_the_version_once() {
    let mut sim = Sim::default();
    sim.receive(msg(1, json!([snapshot(json!({}))])));
    let v = sim.state().tool_spans.version();
    let span = |id: &str| json!({ "type": "tool.span", "payload": { "id": id, "terminalId": "t1", "agentId": "t1:main", "tool": "Bash", "start": "2026-10-09T10:00:00.000Z" } });
    sim.receive(msg(2, json!([span("s1"), span("s2"), span("s3")])));
    sim.advance(60.0);
    assert_eq!(sim.state().tool_spans.version(), v + 1);
    assert_eq!(sim.state().tool_spans.spans_for(Some("t1")).len(), 3);
}

fn adaptive(n: usize) -> (Sim, i64) {
    let list = (0..n).map(|i| terminal(&format!("t{i}"), json!({}))).collect();
    let sim = seeded(list, vec![]);
    (sim, 2)
}

fn tick(i: usize) -> serde_json::Value {
    up(&format!("t{}", (i % 30) + 1), &format!("x{i}"))
}

fn pump(sim: &mut Sim, seq: &mut i64, per_second: usize, seconds: usize, make: impl Fn(usize) -> serde_json::Value) {
    let step = 1000.0 / per_second as f64;
    for i in 0..per_second * seconds {
        sim.receive(msg(*seq, json!([make(i)])));
        *seq += 1;
        sim.advance(step);
    }
}

#[test]
fn low_load_keeps_one_apply_per_frame() {
    let (mut sim, mut seq) = adaptive(40);
    let base = sim.applies();
    pump(&mut sim, &mut seq, 5, 2, tick);
    sim.advance(60.0);
    assert_eq!(sim.applies() - base, 10);
}

#[test]
fn high_load_applies_at_most_about_5_batches_per_second_and_loses_nothing() {
    let (mut sim, mut seq) = adaptive(40);
    let base = sim.applies();
    pump(&mut sim, &mut seq, 200, 2, tick);
    sim.advance(300.0);
    let n = sim.applies() - base;
    assert!((5..=12).contains(&n), "{n}");
    for i in 370..400 {
        assert_eq!(sim.title(&format!("t{}", (i % 30) + 1)), Some(format!("x{i}")));
    }
}

#[test]
fn returns_to_frame_flushing_once_the_load_drops() {
    let (mut sim, mut seq) = adaptive(40);
    pump(&mut sim, &mut seq, 200, 2, tick);
    sim.advance(2000.0);
    let base = sim.applies();
    sim.receive(msg(seq, json!([tick(1)])));
    sim.advance(60.0);
    assert_eq!(sim.applies() - base, 1);
    assert_eq!(sim.title("t2").as_deref(), Some("x1"));
}

#[test]
fn hysteresis_a_rate_between_the_exit_and_enter_thresholds_stays_heavy() {
    let (mut sim, mut seq) = adaptive(40);
    pump(&mut sim, &mut seq, 200, 1, tick);
    sim.advance(300.0);
    let base = sim.applies();
    pump(&mut sim, &mut seq, 12, 3, tick);
    sim.advance(300.0);
    assert!(sim.applies() - base <= 15, "{}", sim.applies() - base);
    assert!(sim.client.policy().is_heavy());
}

#[test]
fn a_snapshot_during_heavy_load_flushes_at_once_and_in_order() {
    let (mut sim, mut seq) = adaptive(40);
    pump(&mut sim, &mut seq, 200, 1, tick);
    sim.receive(msg(seq, json!([{ "type": "terminal.created", "payload": terminal("before", json!({})) }])));
    sim.receive(msg(seq + 1, json!([snap_with(vec![terminal("snap", json!({}))], vec![])])));
    assert_eq!(sim.terminal_ids(), vec!["snap"]);
    sim.receive(msg(seq + 2, json!([{ "type": "terminal.created", "payload": terminal("after", json!({})) }])));
    sim.advance(300.0);
    assert_eq!(sim.terminal_ids(), vec!["after", "snap"]);
}

#[test]
fn an_attention_status_flushes_within_a_frame_even_under_heavy_load() {
    let (mut sim, mut seq) = adaptive(40);
    pump(&mut sim, &mut seq, 200, 1, tick);
    let base = sim.applies();
    sim.receive(msg(seq, json!([up("t35", "quiet")])));
    sim.advance(10.0);
    assert_ne!(sim.title("t35").as_deref(), Some("quiet"));
    sim.receive(msg(seq + 1, json!([{ "type": "terminal.updated", "payload": { "id": "t36", "status": "waiting" } }])));
    sim.advance(60.0);
    assert_eq!(sim.state().terminals.get("t36").unwrap().status.as_str(), "waiting");
    assert_eq!(sim.title("t35").as_deref(), Some("quiet"));
    assert_eq!(sim.applies() - base, 1);
}

#[test]
fn events_of_the_selected_agent_and_focused_terminal_flush_within_a_frame_under_heavy_load() {
    let (mut sim, mut seq) = adaptive(40);
    sim.receive(msg(seq, json!([{ "type": "agent.created", "payload": agent("a1", "t3", json!({})) }])));
    seq += 1;
    sim.advance(300.0);
    sim.client.set_focus(Focus { terminal: None, agent: Some("a1".into()) });
    pump(&mut sim, &mut seq, 200, 1, tick);
    sim.receive(msg(seq, json!([{ "type": "agent.updated", "payload": { "id": "a1", "currentTool": "Bash" } }])));
    seq += 1;
    sim.advance(60.0);
    assert_eq!(sim.state().agents.get("a1").unwrap().current_tool.as_deref(), Some("Bash"));
    sim.client.set_focus(Focus { terminal: Some("t39".into()), agent: None });
    pump(&mut sim, &mut seq, 200, 1, tick);
    sim.receive(msg(seq, json!([up("t39", "focused")])));
    sim.advance(60.0);
    assert_eq!(sim.title("t39").as_deref(), Some("focused"));
}

#[test]
fn a_hidden_window_batches_with_the_long_interval_and_still_applies_everything() {
    let (mut sim, seq) = adaptive(40);
    let wall = sim.wall();
    sim.client.set_visible(false, wall);
    sim.receive(msg(seq, json!([up("t1", "bg")])));
    sim.advance(500.0);
    assert_ne!(sim.title("t1").as_deref(), Some("bg"));
    sim.advance(600.0);
    assert_eq!(sim.title("t1").as_deref(), Some("bg"));
}

#[test]
fn flush_applies_a_pending_slow_batch_and_leaves_no_timer_behind() {
    let (mut sim, mut seq) = adaptive(40);
    pump(&mut sim, &mut seq, 200, 1, tick);
    sim.receive(msg(seq, json!([up("t2", "pending")])));
    sim.flush();
    assert_eq!(sim.title("t2").as_deref(), Some("pending"));
    let base = sim.applies();
    assert_eq!(sim.client.due(), None);
    sim.advance(500.0);
    assert_eq!(sim.applies() - base, 0);
}
