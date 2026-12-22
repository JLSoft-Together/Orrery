use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::disk::AgentDataView;
use orrery_win::vm::channels::{ChannelError, ChannelHub, FakeChannels, install_bus, publish};
use orrery_win::vm::disk_agent::Op;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn state(busy: Option<&str>) -> Value {
    json!({ "places": [
        { "agent": "claude", "root": "/tmp/x3/.claude", "exists": true, "linkTarget": null, "move": null },
        { "agent": "codex", "root": "/tmp/x3/.codex", "exists": true, "linkTarget": "/tmp/x3/d/.codex", "move": { "agent": "codex", "source": "/tmp/x3/.codex", "target": "/tmp/x3/d/.codex", "backup": "/tmp/x3/.codex.orrery-moved-1", "at": 1.0, "phase": "linked", "originalDeleted": false } }
    ], "claudeApp": null, "busy": busy, "recovered": ["claude"] })
}

fn roots() -> Value {
    json!([
        { "agent": "claude", "root": "/tmp/x3/.claude", "exists": true, "files": 5, "bytes": 100, "groups": [
            { "id": "debugLogs", "kind": "cache", "cleanable": true, "idleOnly": false, "files": 3, "bytes": 60, "entries": [] },
            { "id": "transcripts", "kind": "history", "cleanable": false, "idleOnly": false, "files": 2, "bytes": 40, "entries": [] }] },
        { "agent": "codex", "root": "/tmp/x3/.codex", "exists": true, "files": 0, "bytes": 0, "groups": [] }
    ])
}

fn fake() -> FakeChannels {
    FakeChannels::default()
        .with("ccm:agentdata-state", state(None))
        .with("ccm:agentdata-scan", roots())
        .with("ccm:agentdata-clean", json!({ "ok": true, "files": 3, "bytes": 60, "skipped": 1 }))
        .with("ccm:agentdata-strip", json!({ "ok": false, "error": "cancelled" }))
        .with("ccm:agentdata-move", json!({ "ok": false, "error": "running", "procs": [{ "pid": 7, "name": "claude" }] }))
        .with("ccm:agentdata-undo", json!({ "ok": true, "files": 0, "skipped": 0, "path": "/tmp/x3/d/.codex" }))
        .with("ccm:agentdata-delete-original", json!({ "ok": false, "error": "cancelled" }))
        .with("ccm:agentdata-discard", json!({ "ok": true }))
        .with("ccm:agentdata-cancel", json!(true))
}

fn show(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (Entity<AgentDataView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
        install_bus(cx);
    });
    let (v, cx) = cx.add_window_view(|_, cx| AgentDataView::new(cx));
    cx.run_until_parked();
    (v, cx)
}

fn sent(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn run(v: &Entity<AgentDataView>, cx: &mut VisualTestContext, op: Op, agent: &str) -> Option<String> {
    v.update(cx, |v, cx| v.act(op, agent, cx));
    cx.run_until_parked();
    v.read_with(cx, |v, _| v.note().map(|n| n.text.to_string()))
}

#[gpui::test]
fn only_actions_valid_for_the_state_reach_core_and_the_app_never_asks(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.read_with(cx, |v, _| {
        assert!(v.can(Op::Move, "claude") && v.can(Op::Strip, "claude"));
        assert!(!v.can(Op::Clean, "claude") && !v.can(Op::Undo, "claude") && !v.can(Op::Delete, "claude") && !v.can(Op::Discard, "claude"));
        assert!(v.can(Op::Undo, "codex") && v.can(Op::Delete, "codex"));
        assert!(!v.can(Op::Move, "codex") && !v.can(Op::Strip, "codex") && !v.can(Op::Clean, "codex"));
    });
    for (op, agent) in [(Op::Undo, "claude"), (Op::Move, "codex"), (Op::Discard, "codex"), (Op::Clean, "claude")] {
        run(&v, cx, op, agent);
    }
    for channel in ["ccm:agentdata-undo", "ccm:agentdata-move", "ccm:agentdata-discard", "ccm:agentdata-clean"] {
        assert_eq!(fake.called(channel), 0, "{channel}");
    }
    v.update(cx, |v, cx| {
        v.toggle("claude", "debugLogs", cx);
        v.set_age(7, cx);
        v.set_strip_days(90, cx);
    });
    assert!(run(&v, cx, Op::Clean, "claude").is_some_and(|n| n.contains("Deleted 3 files") && n.contains("1 skipped")));
    assert!(run(&v, cx, Op::Strip, "claude").is_some_and(|n| n.contains("Nothing changed")));
    assert!(run(&v, cx, Op::Move, "claude").is_some_and(|n| n.contains("claude (7)")));
    assert!(run(&v, cx, Op::Undo, "codex").is_some_and(|n| n.contains("Moved back")));
    assert!(run(&v, cx, Op::Delete, "codex").is_some_and(|n| n.contains("Nothing changed")));
    assert_eq!(sent(&fake, "ccm:agentdata-clean"), [vec![json!({ "agent": "claude", "groups": ["debugLogs"], "olderDays": 7 })]]);
    assert_eq!(sent(&fake, "ccm:agentdata-strip"), [vec![json!({ "minDays": 90 })]]);
    assert_eq!(sent(&fake, "ccm:agentdata-move"), [vec![json!({ "agent": "claude" })]]);
    assert_eq!(sent(&fake, "ccm:agentdata-undo"), [vec![json!({ "agent": "codex" })]]);
    assert_eq!(sent(&fake, "ccm:agentdata-delete-original"), [vec![json!({ "agent": "codex" })]]);
    assert!(!cx.has_pending_prompt());
}

#[gpui::test]
fn progress_shows_and_cancel_words_what_may_be_gone(cx: &mut TestAppContext) {
    let fake = Arc::new(fake().with("ccm:agentdata-delete-original", json!({ "ok": false, "error": "cancelled" })));
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| v.act(Op::Delete, "codex", cx));
    assert_eq!(v.read_with(cx, |v, _| v.running()), Some(Op::Delete));
    cx.update(|_, cx| {
        publish("ccm:agentdata-event", json!({ "op": "scan", "files": 1, "bytes": 1 }), cx);
    });
    assert!(v.read_with(cx, |v, _| v.progress().is_none()));
    cx.update(|_, cx| {
        publish("ccm:agentdata-event", json!({ "op": "delete", "files": 0, "bytes": 30, "totalBytes": 60, "phase": "delete" }), cx);
    });
    assert_eq!(v.read_with(cx, |v, _| v.progress().and_then(|p| p.fraction())), Some(0.5));
    v.update(cx, |v, cx| {
        v.act(Op::Move, "claude", cx);
        v.cancel(cx);
        v.cancel(cx);
    });
    cx.run_until_parked();
    assert_eq!((fake.called("ccm:agentdata-move"), fake.called("ccm:agentdata-cancel")), (0, 1));
    assert!(v.read_with(cx, |v, _| !v.busy() && v.progress().is_none() && v.note().is_some_and(|n| n.text.contains("may already be deleted"))));
}

#[gpui::test]
fn busy_core_blocks_writes_and_offers_cancel(cx: &mut TestAppContext) {
    let fake = Arc::new(fake().with("ccm:agentdata-state", state(Some("move"))).with("ccm:agentdata-scan", Value::Null));
    let (v, cx) = show(cx, fake.clone());
    assert!(v.read_with(cx, |v, _| v.busy() && !v.can(Op::Move, "claude") && v.roots().is_none() && v.note().is_some()));
    fake.set("ccm:agentdata-state", state(None));
    v.update(cx, |v, cx| v.cancel(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:agentdata-cancel"), 1);
    assert!(v.read_with(cx, |v, _| !v.busy() && v.can(Op::Move, "claude")));
}

#[gpui::test]
fn channel_errors_and_discard_of_an_interrupted_move(cx: &mut TestAppContext) {
    let mut interrupted = state(None);
    interrupted["places"][0]["move"] = json!({ "agent": "claude", "source": "/tmp/x3/.claude", "target": "/tmp/x3/d/.claude", "backup": "/tmp/x3/b", "at": 1.0, "phase": "interrupted", "originalDeleted": false });
    let fake = Arc::new(fake().with("ccm:agentdata-state", interrupted).failing("ccm:agentdata-scan", ChannelError::Failed("disk gone".into())).failing("ccm:agentdata-strip", ChannelError::Offline));
    let (v, cx) = show(cx, fake.clone());
    assert!(v.read_with(cx, |v, _| v.roots().is_none() && v.can(Op::Discard, "claude") && !v.can(Op::Move, "claude")));
    assert!(run(&v, cx, Op::Strip, "claude").is_some());
    assert!(run(&v, cx, Op::Discard, "claude").is_some_and(|n| n.contains("Partial copy deleted")));
    assert_eq!(sent(&fake, "ccm:agentdata-discard"), [vec![json!({ "agent": "claude" })]]);
}

#[gpui::test]
fn a_cancel_core_did_not_take_leaves_the_result_alone(cx: &mut TestAppContext) {
    let fake = Arc::new(fake().with("ccm:agentdata-cancel", json!(false)).with("ccm:agentdata-move", json!({ "ok": true, "files": 2, "bytes": 2, "path": "/tmp/x3/d/.claude" })));
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| {
        v.act(Op::Move, "claude", cx);
        v.cancel(cx);
    });
    cx.run_until_parked();
    assert!(v.read_with(cx, |v, _| v.note().is_some_and(|n| !n.error && !n.text.contains("cancelled"))));
}
