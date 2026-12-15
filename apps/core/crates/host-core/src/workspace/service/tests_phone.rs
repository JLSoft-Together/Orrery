use std::time::{Duration, Instant};

use core_vm::derive::inbox_answer::MenuKind;
use core_vm::remote::menu::{remote_menu_of, MenuLike, TermMenu, TermMenuItem};
use serde_json::{json, Value};

use super::model::PANES_KEY;
use super::tests_panes::{call, mcp, svc, term, tg, world, NOW};
use super::*;
use crate::workspace::{Caller, WorkspaceAction};

static RIDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn phone(s: &WorkspaceService, action: WorkspaceAction, cmd: Value) -> Value {
    let rid = format!("auto-{}", RIDS.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
    call(s, action, &Caller::Phone, json!({ "device": "Pixel", "cmd": cmd, "rid": rid }))
}

fn phone_rid(s: &WorkspaceService, action: WorkspaceAction, cmd: Value, rid: &str) -> Value {
    call(s, action, &Caller::Phone, json!({ "device": "Pixel", "cmd": cmd, "rid": rid }))
}

fn menu_like() -> MenuLike {
    let item = |index: i64, label: &str, other: bool| TermMenuItem { index, label: label.into(), row: index, selected: index == 1, checked: None, is_other: other.then_some(true), is_submit: None };
    MenuLike { menu: TermMenu { kind: MenuKind::Ask, agent: "claude".into(), items: vec![item(1, "Yes", false), item(2, "No", false), item(3, "Other", true)], numbered: true, confident: true }, question: "Proceed?".into(), since: 5 }
}

fn waiting_world() -> world_t {
    world().with_terminal("t1", None, term("waiting", 10_000, Some("input needed")))
}

#[allow(non_camel_case_types)]
type world_t = super::fake::FakeIo;

#[test]
fn phone_open_close_rename_move_and_reopen() {
    let (io, s) = svc(world());
    let bad = phone(&s, WorkspaceAction::WsOpen, json!({ "t": "ws.open", "cwd": "/w/app", "preset": "nope" }));
    assert_eq!(bad, json!({ "ok": false, "error": "invalid" }));
    let out = phone(&s, WorkspaceAction::WsOpen, json!({ "t": "ws.open", "cwd": "/w/app", "preset": "shell" }));
    assert_eq!(out["ok"], true, "{out}");
    let key = out["paneKey"].as_str().unwrap().to_owned();
    assert_eq!(s.summary_json()["tabs"].as_array().unwrap().iter().map(|t| t["panes"].as_array().unwrap().len()).sum::<usize>(), 4);
    assert_eq!(phone(&s, WorkspaceAction::WsRename, json!({ "t": "ws.rename", "tabKey": "nope", "name": "x" }))["error"], "notFound");
    assert_eq!(phone(&s, WorkspaceAction::WsRename, json!({ "t": "ws.rename", "tabKey": "tab1", "name": "Main" })), json!({ "ok": true }));
    assert_eq!(phone(&s, WorkspaceAction::WsMove, json!({ "t": "ws.move", "paneKey": "c", "tabKey": "nope" }))["error"], "notFound");
    let closed = phone(&s, WorkspaceAction::WsClose, json!({ "t": "ws.close", "paneKey": key }));
    assert_eq!(closed, json!({ "ok": true }));
    let reopened = phone(&s, WorkspaceAction::WsReopen, json!({ "t": "ws.reopen" }));
    assert_eq!(reopened["ok"], true, "{reopened}");
    assert_eq!(reopened["paneKeys"].as_array().unwrap().len(), 1);
    assert_eq!(phone(&s, WorkspaceAction::WsClose, json!({ "t": "ws.close", "paneKey": "zzz" }))["error"], "notFound");
    assert!(io.prefs.lock().unwrap().get(PANES_KEY).unwrap().contains("Main"));
}

#[test]
fn phone_close_of_a_busy_pane_asks_to_confirm_first() {
    let (_, s) = svc(world());
    let ask = phone_rid(&s, WorkspaceAction::WsClose, json!({ "t": "ws.close", "paneKey": "a" }), "r-a");
    assert_eq!(ask["needsConfirm"]["ok"], "Close", "{ask}");
    assert!(ask["needsConfirm"]["detail"].as_str().unwrap().contains("still running"));
    let done = call(&s, WorkspaceAction::WsClose, &Caller::Phone, json!({ "device": "Pixel", "cmd": { "t": "ws.close", "paneKey": "a" }, "confirmed": true, "rid": "r-b" }));
    assert_eq!(done, json!({ "ok": true }));
    assert_eq!(phone(&s, WorkspaceAction::WsClose, json!({ "t": "ws.close", "paneKey": "a" }))["error"], "notFound");
}

#[test]
fn phone_commands_with_the_same_rid_run_once() {
    let (_, s) = svc(world());
    let cmd = json!({ "t": "ws.open", "cwd": "/w/app", "preset": "shell" });
    let one = phone_rid(&s, WorkspaceAction::WsOpen, cmd.clone(), "same");
    let two = phone_rid(&s, WorkspaceAction::WsOpen, cmd.clone(), "same");
    assert_eq!(one, two);
    let three = phone_rid(&s, WorkspaceAction::WsOpen, cmd, "other");
    assert_ne!(one["paneKey"], three["paneKey"]);
    assert_eq!(s.pane_count(), 5);
}

#[test]
fn phone_send_types_a_submitted_prompt_and_refuses_busy_or_unknown_panes() {
    let (io, s) = svc(world());
    assert_eq!(phone(&s, WorkspaceAction::WsSend, json!({ "t": "ws.send", "paneKey": "c", "text": "x" }))["error"], "notFound");
    assert_eq!(phone_rid(&s, WorkspaceAction::WsSend, json!({ "t": "ws.send", "paneKey": "a", "text": "\u{7}" }), "r2")["error"], "invalid");
    let out = phone_rid(&s, WorkspaceAction::WsSend, json!({ "t": "ws.send", "paneKey": "a", "text": "run tests" }), "r3");
    assert_eq!(out, json!({ "ok": true, "submitted": true }));
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "run tests\r".to_owned())]);
    for a in [WorkspaceAction::WsCompact, WorkspaceAction::WsHandoff, WorkspaceAction::WsMerge] {
        assert_eq!(phone(&s, a, json!({ "paneKey": "a" }))["error"], "internal");
    }
}

#[test]
fn phone_keys_use_the_since_stamp_and_reject_bad_keys() {
    let (io, s) = svc(waiting_world().with_terminal("t1", None, term("waiting", 10_000, Some("permission prompt"))));
    let since = (NOW - 10_000) as f64;
    assert_eq!(phone_rid(&s, WorkspaceAction::WsKeys, json!({ "t": "ws.keys", "paneKey": "a", "keys": "zz", "since": since }), "k1")["error"], "invalid");
    assert_eq!(phone_rid(&s, WorkspaceAction::WsKeys, json!({ "t": "ws.keys", "paneKey": "a", "keys": "approve", "since": since + 1.0 }), "k2")["error"], "busy");
    assert!(io.typed_text().is_empty());
    assert_eq!(phone_rid(&s, WorkspaceAction::WsKeys, json!({ "t": "ws.keys", "paneKey": "a", "keys": "approve", "since": since }), "k3"), json!({ "ok": true }));
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "1".to_owned())]);
}

#[test]
fn phone_menu_answers_only_the_menu_that_is_on_screen() {
    let like = menu_like();
    let sig = remote_menu_of(Some(&like)).unwrap().sig;
    let (io, s) = svc(world().with_menu("a", like));
    let at = |sig: &str, index: i64, rid: &str| phone_rid(&s, WorkspaceAction::WsMenu, json!({ "t": "ws.menu", "paneKey": "a", "sig": sig, "index": index }), rid);
    assert_eq!(at("old", 1, "m1")["error"], "stale");
    assert_eq!(at(&sig, 9, "m2")["error"], "notFound");
    assert_eq!(at(&sig, 3, "m3")["error"], "invalid");
    assert_eq!(phone_rid(&s, WorkspaceAction::WsMenu, json!({ "t": "ws.menu", "paneKey": "b", "sig": sig, "index": 1 }), "m4")["error"], "notFound");
    assert!(io.answered.lock().unwrap().is_empty());
    assert_eq!(at(&sig, 2, "m5"), json!({ "ok": true }));
    assert_eq!(*io.answered.lock().unwrap(), vec![("a".to_owned(), sig, 2)]);
}

#[test]
fn phone_reply_needs_a_stable_free_text_question() {
    let (io, s) = svc(waiting_world());
    let reply = |rid: &str| phone_rid(&s, WorkspaceAction::WsReply, json!({ "t": "ws.reply", "paneKey": "a", "text": "blue" }), rid);
    assert_eq!(reply("p1"), json!({ "ok": true, "submitted": true }));
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "blue\r".to_owned())]);
    let (_, idle) = svc(world());
    assert_eq!(phone_rid(&idle, WorkspaceAction::WsReply, json!({ "t": "ws.reply", "paneKey": "a", "text": "x" }), "p2")["error"], "notWaiting");
    let perm = svc(world().with_terminal("t1", None, term("waiting", 10_000, Some("permission prompt")))).1;
    assert_eq!(phone_rid(&perm, WorkspaceAction::WsReply, json!({ "t": "ws.reply", "paneKey": "a", "text": "x" }), "p3")["error"], "useMenu");
    let fresh = svc(world().with_terminal("t1", None, term("waiting", 200, Some("input needed")))).1;
    assert_eq!(phone_rid(&fresh, WorkspaceAction::WsReply, json!({ "t": "ws.reply", "paneKey": "a", "text": "x" }), "p4")["error"], "busy");
    let with_menu = svc(waiting_world().with_menu("a", menu_like())).1;
    assert_eq!(phone_rid(&with_menu, WorkspaceAction::WsReply, json!({ "t": "ws.reply", "paneKey": "a", "text": "x" }), "p5")["error"], "useMenu");
}

#[test]
fn phone_snooze_holds_a_waiting_pane_and_can_be_undone() {
    let (io, s) = svc(waiting_world().with_inbox("a", json!({ "reason": "question" })));
    let snooze = |minutes: Value, rid: &str| phone_rid(&s, WorkspaceAction::WsSnooze, json!({ "t": "ws.snooze", "paneKey": "a", "minutes": minutes }), rid);
    let held = snooze(json!(15), "s1");
    assert_eq!(held["ok"], true, "{held}");
    assert_eq!(held["until"].as_f64().unwrap(), NOW as f64 + 900_000.0);
    assert!(s.summary_json()["tabs"][0]["panes"][0]["snoozed"].as_bool().unwrap());
    assert_eq!(snooze(Value::Null, "s2"), json!({ "ok": true, "minutes": null }));
    assert!(s.summary_json()["tabs"][0]["panes"][0].get("snoozed").is_none());
    assert!(io.prefs.lock().unwrap().contains_key("ccm.railSnooze"));
    let (_, none) = svc(world());
    assert_eq!(phone_rid(&none, WorkspaceAction::WsSnooze, json!({ "t": "ws.snooze", "paneKey": "a", "minutes": 15 }), "s3")["error"], "notWaiting");
}

#[test]
fn phone_typed_and_logged_only_touch_flags_and_notes() {
    let (io, s) = svc(world());
    assert_eq!(call(&s, WorkspaceAction::RemoteTyped, &Caller::Phone, json!({ "sessionId": "pty-c" })), json!({ "ok": true }));
    assert_eq!(call(&s, WorkspaceAction::RemoteTyped, &Caller::Phone, json!({ "sessionId": "nope" }))["error"], "notFound");
    assert_eq!(call(&s, WorkspaceAction::RemoteLogged, &Caller::Phone, json!({ "device": "Pixel", "alias": "api" })), json!({ "ok": true }));
    assert!(io.typed_text().is_empty());
}

#[test]
fn the_summary_follows_the_model_and_publishes_when_it_changes() {
    let (io, s) = svc(waiting_world());
    let first = call(&s, WorkspaceAction::RemoteSummaryGet, &Caller::Phone, json!({}));
    let tab = &first["tabs"][0];
    assert_eq!(tab["panes"].as_array().unwrap().len(), 3, "{first}");
    assert_eq!((tab["panes"][0]["rail"].as_str(), tab["panes"][0]["question"].as_str()), (Some("asked"), Some("input needed")), "{first}");
    assert_eq!(tab["panes"][1]["title"], "reviewer");
    assert!(io.published.lock().unwrap().is_empty());
    let again = call(&s, WorkspaceAction::RemoteSummaryGet, &Caller::Phone, json!({}));
    assert_eq!(first["rev"], again["rev"]);
    phone(&s, WorkspaceAction::WsRename, json!({ "t": "ws.rename", "tabKey": "tab1", "name": "Big" }));
    let published = io.published.lock().unwrap().clone();
    assert_eq!(published.len(), 1);
    assert_eq!(published[0]["tabs"][0]["name"], "Big");
    assert!(published[0]["rev"].as_u64().unwrap() > first["rev"].as_u64().unwrap());
    let contract = published[0]["tabs"][0]["panes"][0]["sessionId"].as_str();
    assert_eq!(contract, Some("pty-a"));
}

#[test]
fn the_checklist_run_reports_running_then_the_shell_result() {
    let desk = json!({ "ok": true, "check": { "script": "npm test", "state": "idle" }, "head": "abc123" });
    let (io, s) = svc(world().with_desk("ccm:checklist", desk.clone()).with_exit("*", 0));
    let out = call(&s, WorkspaceAction::ChecklistRun, &Caller::Phone, json!({ "dir": "/w/app", "wt": "/w/app" }));
    assert_eq!(out, json!({ "ok": true, "started": true }), "{out}");
    let end = Instant::now() + Duration::from_secs(3);
    while io.calls_to("ccm:checklist").len() < 3 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
    }
    let ops: Vec<String> = io.calls_to("ccm:checklist").iter().map(|c| format!("{}:{}", c[0]["op"].as_str().unwrap(), c[0]["state"].as_str().unwrap_or(""))).collect();
    assert_eq!(ops, vec!["list:", "setCheck:running", "setCheck:pass"]);
    assert!(io.prefs.lock().unwrap().get(PANES_KEY).unwrap().contains("npm test") || s.pane_count() == 4);
    let (_, off) = svc(world().with_desk("ccm:checklist", desk.clone()).with_pref("ccm.shellIntegration", "0"));
    assert_eq!(call(&off, WorkspaceAction::ChecklistRun, &Caller::Phone, json!({ "dir": "/w/app", "wt": "/w/app" }))["error"], "integration");
    let (_, empty) = svc(world().with_desk("ccm:checklist", json!({ "ok": true, "check": { "script": " " }, "head": "h" })));
    assert_eq!(call(&empty, WorkspaceAction::ChecklistRun, &Caller::Phone, json!({ "dir": "/w/app", "wt": "/w/app" }))["error"], "script");
    let (_, down) = svc(world());
    assert_eq!(call(&down, WorkspaceAction::ChecklistRun, &Caller::Phone, json!({ "dir": "/w/app", "wt": "/w/app" }))["error"], "unavailable");
}

#[test]
fn the_agent_status_watch_follows_running_agent_panes() {
    let (io, s) = svc(world());
    s.tick();
    let mut watched = io.watched.lock().unwrap().clone();
    watched.sort();
    assert_eq!(watched, vec![("a".to_owned(), Some("/w/app".to_owned())), ("b".to_owned(), Some("/w/app".to_owned()))]);
    s.tick();
    assert_eq!(io.watched.lock().unwrap().len(), 2);
    let ev = |key: &str, phase: &str| json!({ "key": key, "status": { "phase": phase, "progress": 0.4, "note": "n", "updatedAt": 1.0 } });
    assert!(s.on_status_event(&ev("a", "plan")));
    assert!(!s.on_status_event(&ev("a", "plan")));
    assert!(!s.on_status_event(&ev("zzz", "plan")));
    assert!(!s.on_status_event(&ev("c", "plan")));
    assert_eq!(s.status_of("a").unwrap().phase, "plan");
    assert!(s.on_status_event(&json!({ "key": "a", "status": null })));
    assert!(s.status_of("a").is_none());
    tg(&s, WorkspaceAction::SessionCloseOwner, json!({ "project": "/w/app", "target": { "kind": "terminal", "terminalId": "t2" } }));
    s.tick();
    assert!(io.watched.lock().unwrap().contains(&("b".to_owned(), None)));
}

#[test]
fn only_the_core_principle_exceptions_type_into_a_pane() {
    let like = menu_like();
    let sig = remote_menu_of(Some(&like)).unwrap().sig;
    let (io, s) = svc(waiting_world().with_menu("b", like).with_tail("a", "t"));
    let reads = [
        (WorkspaceAction::SessionList, json!({ "from": "pty-a" })),
        (WorkspaceAction::SessionStatus, json!({ "project": "/w/app" })),
        (WorkspaceAction::RemoteSummaryGet, json!({})),
        (WorkspaceAction::SessionResumeList, json!({ "project": "/w/app" })),
        (WorkspaceAction::SessionTail, json!({ "project": "/w/app", "lines": 5, "target": { "kind": "terminal", "terminalId": "t1" } })),
        (WorkspaceAction::SessionFocus, json!({ "project": "/w/app", "target": { "kind": "terminal", "terminalId": "t1" } })),
    ];
    for (a, args) in reads {
        call(&s, a, &Caller::Mcp { pane: "pty-a".into() }, args);
    }
    s.tick();
    assert!(io.typed_text().is_empty());
    assert!(io.answered.lock().unwrap().is_empty());
    mcp(&s, WorkspaceAction::SessionSendTo, "pty-a", json!({ "session": "pty-b", "text": "peer" }));
    tg(&s, WorkspaceAction::SessionSend, json!({ "project": "/w/app", "text": "tg", "from": "me", "target": { "kind": "terminal", "terminalId": "t2" } }));
    tg(&s, WorkspaceAction::SessionAnswer, json!({ "project": "/w/app", "text": "btn", "from": "bot", "target": { "kind": "pane", "sessionId": "pty-b" } }));
    phone_rid(&s, WorkspaceAction::WsMenu, json!({ "t": "ws.menu", "paneKey": "b", "sig": sig, "index": 1 }), "e1");
    phone_rid(&s, WorkspaceAction::WsSend, json!({ "t": "ws.send", "paneKey": "b", "text": "phone" }), "e2");
    let typed = io.typed_text();
    assert_eq!(typed, vec![("b".to_owned(), "peer".to_owned()), ("b".to_owned(), "tg\r".to_owned()), ("b".to_owned(), "btn\r".to_owned()), ("b".to_owned(), "phone\r".to_owned())]);
    assert_eq!(io.answered.lock().unwrap().len(), 1);
}
