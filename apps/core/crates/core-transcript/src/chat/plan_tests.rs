use super::*;
use serde_json::{json, Value};

struct Fake;

impl Clean for Fake {
    fn line(&self, text: &str, max: usize) -> String {
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ").replace("sk-SECRET", "••••");
        flat.chars().take(max).collect()
    }
    fn block(&self, text: &str, max: usize) -> (String, bool) {
        let t = text.replace("sk-SECRET", "••••");
        let n = t.chars().count();
        (t.chars().take(max).collect(), n > max)
    }
}

const TS: &str = "2026-12-21T01:00:00.000Z";

struct Feed {
    b: Builder,
    off: u64,
}

impl Feed {
    fn new() -> Feed {
        Feed { b: Builder::new(Agent::Claude, "/work/api", true), off: 1 }
    }

    fn put(&mut self, v: Value) {
        self.b.feed(v.to_string().as_bytes(), self.off);
        self.off += 100;
    }

    fn prompt(&mut self, text: &str) {
        self.put(json!({ "type": "user", "timestamp": TS, "message": { "role": "user", "content": text } }));
    }

    fn call(&mut self, id: &str, name: &str, input: Value) {
        self.put(json!({ "type": "assistant", "timestamp": TS, "message": { "id": format!("m-{id}"), "model": "m", "content": [{ "type": "tool_use", "id": id, "name": name, "input": input }], "stop_reason": "tool_use" } }));
    }

    fn plan(&mut self, id: &str, input: Value) {
        self.call(id, "mcp__ccd_turn__update_plan", input);
    }

    fn result(&mut self, id: &str, launched: bool) {
        let mut rec = json!({ "type": "user", "timestamp": TS, "message": { "role": "user", "content": [{ "type": "tool_result", "tool_use_id": id, "content": "ok" }] } });
        if launched {
            rec["toolUseResult"] = json!({ "status": "async_launched" });
        }
        self.put(rec);
    }

    fn plans(&mut self) -> Vec<Value> {
        let items = self.b.items.clone();
        items.iter().filter(|i| i.kind() == "plan").map(|i| i.to_json(&Fake)).collect()
    }
}

fn statuses(p: &Value) -> Vec<String> {
    p["items"].as_array().unwrap().iter().map(|i| i["status"].as_str().unwrap().to_owned()).collect()
}

fn texts(p: &Value) -> Vec<String> {
    p["items"].as_array().unwrap().iter().map(|i| i["text"].as_str().unwrap().to_owned()).collect()
}

fn three(f: &mut Feed) {
    f.plan("p1", json!({ "intro": "go", "scope": "repo", "items": [{ "content": "Read code", "status": "in_progress" }, { "content": "Write fix", "status": "pending" }, { "content": "Run tests", "status": "pending" }] }));
}

#[test]
fn replace_advance_and_done_start_replay_in_order() {
    let mut f = Feed::new();
    f.prompt("fix it");
    three(&mut f);
    let p = &f.plans()[0];
    assert_eq!((p["k"].as_str(), p["source"].as_str(), p["done"].as_u64(), p["total"].as_u64()), (Some("plan"), Some("desktop"), Some(0), Some(3)));
    assert_eq!(statuses(p), ["active", "pending", "pending"]);
    f.plan("p2", json!({ "advance": true }));
    assert_eq!(statuses(&f.plans()[0]), ["done", "active", "pending"]);
    f.plan("p3", json!({ "done": [2], "start": 3 }));
    let p = &f.plans()[0];
    assert_eq!(statuses(p), ["done", "done", "active"]);
    assert_eq!((p["done"].as_u64(), p["total"].as_u64()), (Some(2), Some(3)));
    f.plan("p4", json!({ "advance": true }));
    assert_eq!(statuses(&f.plans()[0]), ["done", "done", "done"]);
    assert_eq!(f.plans().len(), 1);
}

#[test]
fn deltas_carry_over_to_later_turns_and_each_turn_owns_a_card() {
    let mut f = Feed::new();
    f.prompt("one");
    three(&mut f);
    f.prompt("two");
    f.plan("p2", json!({ "advance": true }));
    f.prompt("three");
    f.call("x", "Bash", json!({ "command": "ls" }));
    let plans = f.plans();
    assert_eq!(plans.len(), 2);
    assert_eq!(statuses(&plans[0]), ["active", "pending", "pending"]);
    assert_eq!(statuses(&plans[1]), ["done", "active", "pending"]);
    assert_ne!(plans[0]["id"], plans[1]["id"]);
}

#[test]
fn card_updates_in_place_and_bumps_rev_after_it_was_sent() {
    let mut f = Feed::new();
    f.prompt("go");
    three(&mut f);
    let first = f.b.take_dirty();
    let plan = first.iter().find(|i| i.kind() == "plan").unwrap();
    assert_eq!(plan.rev, 0);
    f.plan("p2", json!({ "advance": true }));
    f.call("w", "mcp__ccd_turn__wrap_up", json!({ "recap": "All done", "ask": "Merge?", "actions": [{ "label": "Merge" }] }));
    let next = f.b.take_dirty();
    let plans: Vec<&Item> = next.iter().filter(|i| i.kind() == "plan").collect();
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].id, plan.id);
    assert_eq!(plans[0].rev, 2);
    let v = plans[0].to_json(&Fake);
    assert_eq!(v["recap"], "All done");
    assert!(v.get("ask").is_none() && v.get("actions").is_none());
}

#[test]
fn recap_belongs_to_its_turn() {
    let mut f = Feed::new();
    f.prompt("one");
    three(&mut f);
    f.call("w", "mcp__ccd_turn__wrap_up", json!({ "recap": "First recap" }));
    f.prompt("two");
    f.plan("p2", json!({ "advance": true }));
    let plans = f.plans();
    assert_eq!(plans[0]["recap"], "First recap");
    assert!(plans[1].get("recap").is_none());
}

#[test]
fn text_is_masked_and_cut_and_extra_fields_dropped() {
    let mut f = Feed::new();
    f.prompt("go");
    let long = "x".repeat(400);
    f.plan("p1", json!({ "items": [{ "content": "Use key sk-SECRET now", "status": "pending", "description": "private", "metadata": { "a": 1 } }, { "content": long, "status": "completed" }] }));
    f.call("w", "mcp__ccd_turn__wrap_up", json!({ "recap": format!("token sk-SECRET {}", "y".repeat(500)) }));
    let p = &f.plans()[0];
    let raw = p.to_string();
    assert!(!raw.contains("sk-SECRET") && !raw.contains("private"));
    assert_eq!(texts(p)[0], "Use key •••• now");
    assert_eq!(texts(p)[1].chars().count(), 160);
    assert_eq!(p["recap"].as_str().unwrap().chars().count(), 300);
}

#[test]
fn more_than_thirty_steps_keep_true_counts() {
    let mut f = Feed::new();
    f.prompt("go");
    let items: Vec<Value> = (0..45).map(|n| json!({ "content": format!("step {n}"), "status": if n < 10 { "completed" } else { "pending" } })).collect();
    f.plan("p1", json!({ "items": items }));
    let p = &f.plans()[0];
    assert_eq!(p["items"].as_array().unwrap().len(), 30);
    assert_eq!((p["done"].as_u64(), p["total"].as_u64()), (Some(10), Some(45)));
}

#[test]
fn odd_input_is_tolerated() {
    let mut f = Feed::new();
    f.prompt("go");
    f.plan("p0", json!({ "advance": true }));
    f.plan("p1", json!({ "items": "nope" }));
    f.plan("p2", json!({ "items": [{ "content": "A", "status": "weird" }, { "status": "completed" }, { "content": "  ", "status": "completed" }, 5, { "content": "B" }] }));
    f.plan("p3", json!({ "done": [0, 99, "x", -1], "start": 77 }));
    f.call("u", "mcp__other__tool", json!({ "items": [{ "content": "Z" }] }));
    f.call("w", "mcp__ccd_turn__wrap_up", json!({}));
    let plans = f.plans();
    assert_eq!(plans.len(), 1);
    assert_eq!(texts(&plans[0]), ["A", "B"]);
    assert_eq!(statuses(&plans[0]), ["pending", "pending"]);
    assert!(plans[0].get("recap").is_none());
}

#[test]
fn no_card_without_steps() {
    let mut f = Feed::new();
    f.prompt("go");
    f.plan("p0", json!({ "advance": true }));
    f.call("w", "mcp__ccd_turn__wrap_up", json!({ "recap": "only recap" }));
    assert!(f.plans().is_empty());
}

#[test]
fn todo_write_replaces_the_whole_list() {
    let mut f = Feed::new();
    f.prompt("go");
    f.call("t1", "TodoWrite", json!({ "todos": [{ "content": "A", "status": "in_progress", "activeForm": "Doing A" }, { "content": "B", "status": "pending", "activeForm": "Doing B" }] }));
    f.call("t2", "TodoWrite", json!({ "todos": [{ "content": "A", "status": "completed", "activeForm": "Doing A" }, { "content": "B", "status": "in_progress", "activeForm": "Doing B" }, { "content": "C", "status": "pending", "activeForm": "Doing C" }] }));
    f.call("t3", "TodoWrite", json!({ "todos": "bad" }));
    let plans = f.plans();
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0]["source"], "todo");
    assert_eq!(texts(&plans[0]), ["A", "B", "C"]);
    assert_eq!(statuses(&plans[0]), ["done", "active", "pending"]);
    assert!(!plans[0].to_string().contains("Doing"));
}

#[test]
fn running_subagents_are_counted_until_they_finish() {
    let mut f = Feed::new();
    f.prompt("go");
    three(&mut f);
    f.call("a1", "Agent", json!({ "description": "d", "prompt": "secret prompt", "run_in_background": true }));
    f.result("a1", true);
    f.call("a2", "Agent", json!({ "description": "d2", "prompt": "p" }));
    assert_eq!(f.plans()[0]["subagents_running"], 2);
    f.result("a2", false);
    assert_eq!(f.plans()[0]["subagents_running"], 1);
    f.put(json!({ "type": "queue-operation", "operation": "enqueue", "content": "<task-notification><task-id>x</task-id><tool-use-id>a1</tool-use-id><status>completed</status><summary>secret</summary></task-notification>" }));
    let p = &f.plans()[0];
    assert_eq!(p["subagents_running"], 0);
    assert!(!p.to_string().contains("secret"));
}

#[test]
fn sidechain_plan_calls_are_ignored() {
    let mut f = Feed::new();
    f.prompt("go");
    f.put(json!({ "type": "assistant", "isSidechain": true, "timestamp": TS, "message": { "id": "s", "model": "m", "content": [{ "type": "tool_use", "id": "z", "name": "TodoWrite", "input": { "todos": [{ "content": "A", "status": "pending" }] } }] } }));
    assert!(f.plans().is_empty());
}

#[test]
fn an_empty_list_hides_an_existing_card_but_never_creates_one() {
    let mut f = Feed::new();
    f.prompt("go");
    f.plan("p0", json!({ "items": [] }));
    f.call("t0", "TodoWrite", json!({ "todos": [] }));
    assert!(f.plans().is_empty());
    three(&mut f);
    let first = f.b.take_dirty();
    assert!(first.iter().any(|i| i.kind() == "plan"));
    f.plan("p2", json!({ "items": [] }));
    let plans = f.plans();
    assert_eq!(plans.len(), 1);
    assert_eq!((plans[0]["total"].as_u64(), plans[0]["done"].as_u64()), (Some(0), Some(0)));
    assert!(plans[0]["items"].as_array().unwrap().is_empty());
    let next = f.b.take_dirty();
    let card = next.iter().find(|i| i.kind() == "plan").unwrap();
    assert_eq!(card.rev, 1);
    f.call("t1", "TodoWrite", json!({ "todos": [{ "content": "A", "status": "pending" }] }));
    f.call("t2", "TodoWrite", json!({ "todos": [] }));
    assert_eq!(f.plans()[0]["total"], 0);
    assert_eq!(f.plans()[0]["source"], "todo");
}

#[test]
fn advance_does_not_wrap_to_an_earlier_pending_step_and_start_keeps_one_active() {
    let mut f = Feed::new();
    f.prompt("go");
    f.plan("p1", json!({ "items": [{ "content": "A", "status": "pending" }, { "content": "B", "status": "in_progress" }] }));
    f.plan("p2", json!({ "advance": true }));
    assert_eq!(statuses(&f.plans()[0]), ["pending", "done"]);
    let mut g = Feed::new();
    g.prompt("go");
    three(&mut g);
    g.plan("p2", json!({ "start": 3 }));
    assert_eq!(statuses(&g.plans()[0]), ["pending", "pending", "active"]);
    g.plan("p3", json!({ "start": 2 }));
    assert_eq!(statuses(&g.plans()[0]), ["pending", "active", "pending"]);
}

#[test]
fn a_new_session_or_compact_clears_stuck_subagents() {
    let mut f = Feed::new();
    f.prompt("go");
    three(&mut f);
    f.put(json!({ "type": "assistant", "sessionId": "s1", "timestamp": TS, "message": { "id": "m-a1", "model": "m", "content": [{ "type": "tool_use", "id": "a1", "name": "Agent", "input": {} }] } }));
    assert_eq!(f.plans()[0]["subagents_running"], 1);
    f.put(json!({ "type": "system", "subtype": "compact_boundary", "timestamp": TS }));
    assert_eq!(f.plans()[0]["subagents_running"], 0);
    f.put(json!({ "type": "assistant", "sessionId": "s1", "timestamp": TS, "message": { "id": "m-a2", "model": "m", "content": [{ "type": "tool_use", "id": "a2", "name": "Agent", "input": {} }] } }));
    assert_eq!(f.plans()[0]["subagents_running"], 1);
    f.put(json!({ "type": "assistant", "sessionId": "s2", "timestamp": TS, "message": { "id": "m-x", "model": "m", "content": [{ "type": "text", "text": "hi" }] } }));
    assert_eq!(f.plans()[0]["subagents_running"], 0);
}
