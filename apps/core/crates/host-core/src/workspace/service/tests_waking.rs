use core_vm::workspace::PaneState;
use serde_json::{json, Value};

use super::fake::FakeIo;
use super::model::PANES_KEY;
use super::requests::PaneRequest;
use super::tests_panes::{call, mcp, svc, term, tg, world, ws_json, NOW};
use super::tests_phone::{menu_like, phone_rid};
use super::waking::{STEADY_MS, WAKE_MAX_MS};
use super::*;
use crate::workspace::{Caller, WorkspaceAction as W};

fn park(ws: &mut Value, key: &str) {
    let pane = ws["panes"].as_array_mut().unwrap().iter_mut().find(|p| p["key"] == key).unwrap();
    pane.as_object_mut().unwrap().remove("sessionId");
    pane["parked"] = json!(true);
}

fn asleep(keys: &[&str]) -> (Arc<FakeIo>, WorkspaceService) {
    let mut ws = ws_json();
    for k in keys {
        park(&mut ws, k);
    }
    let io = world().with_pref(PANES_KEY, &ws.to_string());
    for k in keys {
        lock(&io.links).remove(*k);
    }
    let (io, s) = svc(io);
    s.take_requests();
    (io, s)
}

fn at(io: &FakeIo, ms: u64) {
    *lock(&io.now) = NOW + ms;
}

fn starts(io: &FakeIo, key: &str, terminal: &str, status: &str, waiting: Option<&str>) {
    lock(&io.links).insert(key.into(), PaneLink { session_id: key.into(), terminal_id: Some(terminal.into()), running: true });
    lock(&io.terminals).insert(terminal.into(), term(status, 10, waiting));
}

fn settle(io: &FakeIo, s: &WorkspaceService, from: u64) {
    at(io, from);
    s.drive_waking();
    at(io, from + STEADY_MS);
    s.drive_waking();
}

fn phone_send(s: &WorkspaceService, key: &str, rid: &str) -> Value {
    phone_rid(s, W::WsSend, json!({ "t": "ws.send", "paneKey": key, "text": "hi" }), rid)
}

fn wakes(s: &WorkspaceService) -> Vec<PaneRequest> {
    s.take_requests().items
}

fn tg_send(s: &WorkspaceService) -> Value {
    tg(s, W::SessionSend, json!({ "project": "/w/app", "text": "go", "from": "me" }))
}

#[test]
fn a_phone_prompt_wakes_the_pane_and_is_typed_once_when_the_agent_is_ready() {
    let (io, s) = asleep(&["b"]);
    let out = phone_send(&s, "b", "w1");
    assert_eq!(out, json!({ "ok": true, "submitted": false, "queued": true }));
    assert_eq!(wakes(&s), vec![PaneRequest::Wake { key: "b".into() }]);
    assert_eq!(phone_send(&s, "b", "w1"), out);
    assert_eq!(phone_send(&s, "b", "w2")["error"], "busy");
    assert!(wakes(&s).is_empty());
    s.drive_waking();
    assert!(io.typed_text().is_empty());
    starts(&io, "b", "t2", "idle", None);
    at(&io, 2_000);
    assert!(s.drive_waking());
    s.tick();
    assert!(io.typed_text().is_empty());
    at(&io, 2_000 + STEADY_MS);
    assert!(!s.drive_waking());
    s.tick();
    at(&io, WAKE_MAX_MS * 2);
    s.drive_waking();
    assert_eq!(io.typed_text(), vec![("b".to_owned(), "hi\r".to_owned())]);
    assert!(lock(&io.toasts).is_empty());
    assert!(s.note_of("t2").unwrap().text.contains("Pixel"));
}

#[test]
fn opening_a_parked_pane_on_the_phone_asks_the_app_to_start_it_once() {
    let (io, s) = asleep(&["b"]);
    assert!(s.wake_asked("b"));
    assert_eq!(wakes(&s), vec![PaneRequest::Wake { key: "b".into() }]);
    assert!(!s.wake_asked("b"));
    assert!(!s.wake_asked("nope"));
    assert!(wakes(&s).is_empty());
    assert!(io.typed_text().is_empty());
}

#[test]
fn an_agent_message_wakes_the_pane_but_is_never_submitted() {
    let (io, s) = asleep(&["b"]);
    let list = mcp(&s, W::SessionList, "pty-a", json!({}));
    let row = list["sessions"].as_array().unwrap().iter().find(|r| r["sessionId"] == "b").cloned().unwrap();
    assert_eq!((row["status"].as_str(), row["agent"].as_str()), (Some("parked"), Some("codex")));
    let sent = mcp(&s, W::SessionSendTo, "pty-a", json!({ "session": "b", "text": "review" }));
    assert_eq!((sent["ok"].clone(), sent["waking"].clone()), (json!(true), json!(WAKE_MAX_MS / 1000)), "{sent}");
    assert_eq!(mcp(&s, W::SessionSendTo, "pty-a", json!({ "session": "b", "text": "again" }))["error"], "busy");
    starts(&io, "b", "t2", "idle", None);
    settle(&io, &s, 3_000);
    assert_eq!(io.typed_text(), vec![("b".to_owned(), "review".to_owned())]);
}

#[test]
fn an_agent_cannot_wake_a_pane_of_another_project_or_a_shell() {
    let mut ws = ws_json();
    park(&mut ws, "b");
    park(&mut ws, "c");
    ws["panes"][1]["cwd"] = json!("/other");
    ws["tabs"] = json!([
        { "key": "tab1", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "a" }, "b": { "pane": "c" } }, "focus": "a" },
        { "key": "tab2", "root": { "pane": "b" }, "focus": "b" }
    ]);
    let io = world().with_pref(PANES_KEY, &ws.to_string());
    lock(&io.links).retain(|k, _| k == "a");
    let (_, s) = svc(io);
    s.take_requests();
    for key in ["b", "c", "zz"] {
        assert_eq!(mcp(&s, W::SessionSendTo, "pty-a", json!({ "session": key, "text": "x" }))["error"], "target", "{key}");
    }
    assert_eq!(phone_send(&s, "c", "w3")["error"], "notFound");
    assert!(wakes(&s).is_empty());
}

#[test]
fn telegram_prefers_a_running_pane_and_wakes_only_a_single_sleeping_one() {
    let (io, s) = asleep(&["b"]);
    assert_eq!(tg_send(&s)["queued"], false);
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "go\r".to_owned())]);
    assert!(wakes(&s).is_empty());
    let (_, both) = asleep(&["a", "b"]);
    let many = tg_send(&both);
    assert_eq!((many["error"].as_str(), many["panes"].as_array().unwrap().len()), (Some("many"), 2), "{many}");
    assert!(wakes(&both).is_empty());
    let old = tg(&both, W::SessionSend, json!({ "project": "/w/app", "text": "go", "from": "me", "target": { "kind": "terminal", "terminalId": "t1" } }));
    assert_eq!(old["error"], "gone");
    let picked = tg(&both, W::SessionSend, json!({ "project": "/w/app", "text": "go", "from": "me", "target": { "kind": "pane", "sessionId": "b" } }));
    assert_eq!(picked["queued"], true, "{picked}");
    assert_eq!(wakes(&both), vec![PaneRequest::Wake { key: "b".into() }]);
}

fn only_b_asleep() -> (Arc<FakeIo>, WorkspaceService, String) {
    let (io, s) = asleep(&["a", "b"]);
    call(&s, W::WsClose, &Caller::Phone, json!({ "device": "P", "cmd": { "t": "ws.close", "paneKey": "a" }, "confirmed": true, "rid": "c" }));
    s.take_requests();
    let out = tg_send(&s);
    let id = out["waking"].as_str().unwrap_or_else(|| panic!("{out}")).to_owned();
    (io, s, id)
}

#[test]
fn telegram_gets_the_real_result_after_the_pane_is_awake() {
    let (io, s, id) = only_b_asleep();
    assert!(lock(&io.toasts).is_empty());
    assert_eq!(s.wake_result(&id, Duration::from_millis(1)), None);
    starts(&io, "b", "t2", "idle", None);
    settle(&io, &s, 3_000);
    assert_eq!(io.typed_text(), vec![("b".to_owned(), "go\r".to_owned())]);
    let got = s.wake_result(&id, Duration::ZERO).unwrap();
    assert_eq!((got["ok"].clone(), got["queued"].clone(), got["terminalId"].clone()), (json!(true), json!(false), json!("t2")));
    assert_eq!(lock(&io.toasts).len(), 1);
    assert!(s.note_of("t2").is_some());
    assert_eq!(s.wake_result("wake-99", Duration::ZERO), None);
}

#[test]
fn an_agent_that_never_gets_ready_is_reported_and_never_typed_into_later() {
    let (io, s, id) = only_b_asleep();
    at(&io, WAKE_MAX_MS - 1);
    assert!(s.drive_waking());
    at(&io, WAKE_MAX_MS);
    assert!(!s.drive_waking());
    assert_eq!(s.wake_result(&id, Duration::ZERO).unwrap(), json!({ "ok": false, "error": "asleep" }));
    assert_eq!(lock(&io.toasts).len(), 1);
    starts(&io, "b", "t2", "idle", None);
    settle(&io, &s, WAKE_MAX_MS + 5_000);
    s.tick();
    assert!(io.typed_text().is_empty());
}

#[test]
fn nothing_is_typed_while_the_agent_asks_and_the_owner_can_still_answer() {
    let (io, s) = asleep(&["b"]);
    phone_send(&s, "b", "w4");
    starts(&io, "b", "t2", "waiting", Some("permission prompt"));
    settle(&io, &s, 2_000);
    settle(&io, &s, 5_000);
    assert!(io.typed_text().is_empty());
    let key = tg(&s, W::SessionKeys, json!({ "project": "/w/app", "key": "esc", "target": { "kind": "terminal", "terminalId": "t2" } }));
    assert_eq!(key["ok"], true, "{key}");
    assert_eq!(io.typed_text(), vec![("b".to_owned(), "\u{1b}".to_owned())]);
    starts(&io, "b", "t2", "idle", None);
    lock(&io.menus).insert("b".into(), menu_like());
    settle(&io, &s, 8_000);
    assert_eq!(io.typed_text().len(), 1);
    lock(&io.menus).clear();
    settle(&io, &s, 11_000);
    assert_eq!(io.typed_text().last().unwrap(), &("b".to_owned(), "hi\r".to_owned()));
}

#[test]
fn a_menu_that_shows_up_late_restarts_the_quiet_time() {
    let (io, s) = asleep(&["b"]);
    phone_send(&s, "b", "w5");
    starts(&io, "b", "t2", "idle", None);
    at(&io, 1_000);
    s.drive_waking();
    lock(&io.menus).insert("b".into(), menu_like());
    at(&io, 1_000 + STEADY_MS);
    s.drive_waking();
    lock(&io.menus).clear();
    at(&io, 1_500 + STEADY_MS);
    s.drive_waking();
    assert!(io.typed_text().is_empty());
    at(&io, 1_500 + STEADY_MS * 2);
    s.drive_waking();
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn a_waiting_message_follows_the_pane_to_its_new_key_and_survives_the_mirror() {
    let (io, s) = asleep(&["b"]);
    phone_send(&s, "b", "w6");
    let seq = s.take_requests().seq;
    let mut ws = ws_json();
    ws["seq"] = json!(seq);
    ws["panes"][1] = json!({ "key": "pty-9", "origin": "b", "preset": "codex", "cwd": "/w/app", "sessionId": "pty-9" });
    ws["tabs"][0]["root"]["b"]["a"] = json!({ "pane": "pty-9" });
    starts(&io, "pty-9", "t9", "idle", None);
    assert!(s.save_panes(&ws.to_string()));
    assert!(s.save_panes(&ws.to_string()));
    assert!(io.typed_text().is_empty());
    let list = mcp(&s, W::SessionList, "pty-a", json!({}));
    let row = list["sessions"].as_array().unwrap().iter().find(|r| r["sessionId"] == "pty-9").cloned().unwrap();
    assert_eq!(row["formerIds"], json!(["b"]));
    settle(&io, &s, 2_000);
    assert!(s.save_panes(&ws.to_string()));
    s.tick();
    assert_eq!(io.typed_text(), vec![("pty-9".to_owned(), "hi\r".to_owned())]);
    let more = mcp(&s, W::SessionSendTo, "pty-a", json!({ "session": "b", "text": "more" }));
    assert_eq!(more["ok"], true, "{more}");
    assert_eq!(io.typed_text().last().unwrap(), &("pty-9".to_owned(), "more".to_owned()));
}

#[test]
fn closing_or_stopping_the_pane_drops_the_message_and_says_so() {
    let (io, s) = asleep(&["b"]);
    phone_send(&s, "b", "w7");
    starts(&io, "b", "t2", "idle", None);
    lock(&io.links).get_mut("b").unwrap().running = true;
    s.drive_waking();
    lock(&io.links).get_mut("b").unwrap().running = false;
    assert!(!s.drive_waking());
    assert_eq!(lock(&io.toasts).len(), 1);
    assert!(io.typed_text().is_empty());
    let (io, s) = asleep(&["b"]);
    phone_send(&s, "b", "w8");
    call(&s, W::WsClose, &Caller::Phone, json!({ "device": "P", "cmd": { "t": "ws.close", "paneKey": "b" }, "confirmed": true, "rid": "c2" }));
    assert!(!s.drive_waking());
    assert_eq!(lock(&io.toasts).len(), 1);
}

#[test]
fn a_shell_that_never_takes_requests_keeps_refusing() {
    let mut ws = ws_json();
    park(&mut ws, "b");
    let io = world().with_pref(PANES_KEY, &ws.to_string());
    lock(&io.links).remove("b");
    let (_, s) = svc(io);
    assert_eq!(phone_send(&s, "b", "w9")["error"], "notFound");
    assert_eq!(mcp(&s, W::SessionSendTo, "pty-a", json!({ "session": "b", "text": "x" }))["error"], "target");
    assert_eq!(mcp(&s, W::SessionList, "pty-a", json!({}))["sessions"].as_array().unwrap().len(), 2);
    assert_eq!(lock(&s.model).model().pane("b").unwrap().state, PaneState::Parked);
}

#[test]
fn other_phone_and_telegram_commands_still_refuse_a_sleeping_pane() {
    let (io, s) = asleep(&["b"]);
    for (action, cmd) in [
        (W::WsReply, json!({ "t": "ws.reply", "paneKey": "b", "text": "x" })),
        (W::WsKeys, json!({ "t": "ws.keys", "paneKey": "b", "keys": "approve" })),
        (W::WsCompact, json!({ "t": "ws.compact", "paneKey": "b" })),
    ] {
        assert_eq!(phone_rid(&s, action, cmd, action.as_str())["error"], "notFound", "{}", action.as_str());
    }
    let answer = tg(&s, W::SessionAnswer, json!({ "project": "/w/app", "text": "yes", "from": "bot", "target": { "kind": "pane", "sessionId": "b" } }));
    assert_eq!(answer["error"], "gone");
    assert!(wakes(&s).is_empty() && io.typed_text().is_empty());
}
