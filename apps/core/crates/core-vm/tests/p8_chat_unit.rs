use core_vm::chat::commit::{CommitQueue, COMMIT_BATCH};
use core_vm::chat::model::{parse_chat_items, ChatBody};
use core_vm::chat::target::{can_search_turn, export_outcome, last_reply, parse_export_reply, same_target, ChatTarget, ExportHow, ExportOutcome, TurnSearch, TurnStep};
use serde_json::{json, Value};

fn target(session: &str) -> ChatTarget {
    ChatTarget { key: "p1".into(), agent: "claude".into(), session: session.into(), cwd: "/w".into() }
}

fn me(seq: u64, at: u64) -> Value {
    json!({ "id": format!("u:{seq}"), "seq": seq, "rev": 0, "k": "me", "text": "q", "at": at })
}

fn page(items: Vec<Value>, older: Option<u64>) -> Value {
    json!({ "ok": true, "gen": "g", "agent": "claude", "items": items, "older": older })
}

#[test]
fn turn_search_pages_back_until_a_prompt_at_or_before_the_time() {
    let mut s = TurnSearch::new(600.0, 8);
    assert_eq!(s.before(), None);
    assert_eq!(s.step(&page(vec![me(300, 900)], Some(300))), TurnStep::Older(300));
    assert_eq!(s.before(), Some(300));
    assert_eq!(s.step(&page(vec![me(100, 100), me(200, 500)], None)), TurnStep::Found(200));
}

#[test]
fn turn_search_stops_on_a_bad_reply_a_repeated_cursor_and_the_page_cap() {
    let mut s = TurnSearch::new(100.0, 8);
    assert_eq!(s.step(&json!({ "ok": false, "code": "empty" })), TurnStep::Stop);
    let mut s = TurnSearch::new(100.0, 8);
    assert_eq!(s.step(&page(vec![me(10, 900)], None)), TurnStep::Stop);
    let mut s = TurnSearch::new(100.0, 8);
    assert_eq!(s.step(&page(vec![], Some(50))), TurnStep::Older(50));
    assert_eq!(s.step(&page(vec![], Some(50))), TurnStep::Stop);
    let mut s = TurnSearch::new(100.0, 3);
    assert_eq!(s.step(&page(vec![], Some(1000))), TurnStep::Older(1000));
    assert_eq!(s.step(&page(vec![], Some(999))), TurnStep::Older(999));
    assert_eq!(s.step(&page(vec![], Some(998))), TurnStep::Stop);
    assert_eq!(s.step(&page(vec![], Some(997))), TurnStep::Stop);
}

#[test]
fn turn_search_needs_a_session_and_a_finite_time() {
    assert!(can_search_turn(&target("s"), 5.0));
    assert!(!can_search_turn(&target(""), 5.0));
    assert!(!can_search_turn(&target("s"), f64::NAN));
}

#[test]
fn last_reply_takes_the_newest_non_blank_assistant_text() {
    let items = parse_chat_items(&json!([
        { "id": "a", "seq": 1, "k": "ai", "text": "old" },
        { "id": "b", "seq": 3, "k": "ai", "text": "Fixed it." },
        { "id": "c", "seq": 4, "k": "tools", "sum": {}, "items": [] },
        { "id": "d", "seq": 5, "k": "ai", "text": " \n\u{a0}" },
        { "id": "e", "seq": 2, "k": "me", "text": "hi" }
    ]));
    assert_eq!(last_reply(&items).as_deref(), Some("Fixed it."));
    assert_eq!(last_reply(&parse_chat_items(&json!([{ "id": "m", "seq": 1, "k": "me", "text": "hi" }]))), None);
    assert!(matches!(items[2].body, ChatBody::Tools { .. }));
}

#[test]
fn export_reply_and_outcome() {
    let reply = json!({ "ok": true, "text": "# Session\n", "cut": false, "name": "claude-api.md" });
    let got = parse_export_reply(&reply);
    assert_eq!(got.as_ref().map(|g| g.name.as_str()), Some("claude-api.md"));
    assert_eq!(parse_export_reply(&json!({ "ok": true, "text": "x" })).map(|g| g.name), Some("session.md".into()));
    assert!(parse_export_reply(&json!({ "ok": false })).is_none());
    assert!(parse_export_reply(&json!({ "ok": true, "text": 5 })).is_none());
    assert_eq!(export_outcome(ExportHow::Copy, Some(&reply)), ExportOutcome::Copied);
    assert_eq!(export_outcome(ExportHow::Save, Some(&json!({ "ok": true, "saved": false }))), ExportOutcome::Cancelled);
    assert_eq!(export_outcome(ExportHow::Save, Some(&json!({ "ok": true, "saved": true }))), ExportOutcome::Saved);
    assert_eq!(export_outcome(ExportHow::Telegram, Some(&json!({ "ok": true, "sent": true }))), ExportOutcome::Sent);
    assert_eq!(export_outcome(ExportHow::Telegram, Some(&json!({ "ok": false, "code": "no-topic" }))), ExportOutcome::Failed);
    assert_eq!(export_outcome(ExportHow::Copy, None), ExportOutcome::Failed);
}

#[test]
fn same_target_needs_both_and_every_field_equal() {
    let a = target("s");
    assert!(same_target(Some(&a), Some(&a.clone())));
    assert!(!same_target(Some(&a), Some(&target("x"))));
    assert!(!same_target(None, Some(&a)));
    assert!(!same_target(None, None));
}

#[test]
fn commit_queue_asks_once_per_commit_and_batches_by_sixty() {
    let mut q = CommitQueue::default();
    let many: Vec<(String, f64)> = (0..COMMIT_BATCH + 5).map(|i| (format!("{}{i:07}", if i == 0 { "A" } else { "b" }), 100.0 + i as f64)).collect();
    assert!(q.want(&many));
    assert!(q.want(&many[..3]));
    assert_eq!(q.pending(), COMMIT_BATCH + 5);
    let first = q.next_batch();
    assert_eq!(first.len(), COMMIT_BATCH);
    assert_eq!(first[0].0, "a0000000");
    assert_eq!(q.next_batch().len(), 5);
    assert!(!q.want(&many[..1]));
    q.reset();
    assert!(q.want(&many[..1]));
    assert_eq!(q.next_batch().len(), 1);
}
