use core_vm::workspace::{PaneKind, PaneState};
use serde_json::{json, Value};

use super::model::PANES_KEY;
use super::requests::{OpenRequest, PaneRequest, RequestQueue, REQUESTS_MAX};
use super::tests_panes::{call, mcp, svc, tg, world, ws_json, NOW};
use super::tests_phone::phone_rid;
use super::*;
use crate::workspace::{Caller, WorkspaceAction as W};

fn opened(s: &WorkspaceService) -> OpenRequest {
    let mut items = s.take_requests().items;
    assert_eq!(items.len(), 1, "{items:?}");
    match items.remove(0) {
        PaneRequest::Open(o) => o,
        other => panic!("{other:?}"),
    }
}

fn with_pane(pane: Value, seq: u64) -> String {
    let mut ws = ws_json();
    let key = pane["key"].clone();
    ws["panes"].as_array_mut().unwrap().push(pane);
    ws["tabs"].as_array_mut().unwrap().push(json!({ "key": "group2", "root": { "pane": key }, "focus": key }));
    ws["seq"] = json!(seq);
    ws.to_string()
}

fn without_new_panes(seq: u64) -> String {
    let mut ws = ws_json();
    ws["seq"] = json!(seq);
    ws.to_string()
}

fn link(io: &fake::FakeIo, key: &str, terminal: Option<&str>) {
    io.links.lock().unwrap().insert(key.into(), PaneLink { session_id: key.into(), terminal_id: terminal.map(str::to_owned), running: true });
}

fn parked(key: &str) -> String {
    let mut ws = ws_json();
    let pane = ws["panes"].as_array_mut().unwrap().iter_mut().find(|p| p["key"] == key).unwrap();
    pane.as_object_mut().unwrap().remove("sessionId");
    pane["parked"] = json!(true);
    ws.to_string()
}

fn state(s: &WorkspaceService, key: &str) -> Option<PaneState> {
    lock(&s.model).model().pane(key).map(|p| p.state)
}

#[test]
fn an_agent_open_carries_its_ticket_and_never_reveals() {
    let (io, s) = svc(world());
    let out = mcp(&s, W::SessionOpen, "pty-a", json!({ "preset": "claude", "cwd": "/w/app", "id": "ticket-1", "prompt": "hello" }));
    assert_eq!(out["ok"], true, "{out}");
    let o = opened(&s);
    assert_eq!(out["paneKey"], json!(o.key));
    assert_eq!((o.kind, o.preset.as_str(), o.cwd.as_deref(), o.ticket.as_deref(), o.reveal), (PaneKind::Term, "claude", Some("/w/app"), Some("ticket-1"), false));
    assert!(io.revealed.lock().unwrap().is_empty());
    assert!(s.take_requests().items.is_empty());
}

#[test]
fn phone_link_and_telegram_opens_reveal_only_through_core() {
    let (io, s) = svc(world());
    let out = phone_rid(&s, W::WsOpen, json!({ "t": "ws.open", "cwd": "/w/app", "preset": "shell" }), "q1");
    assert_eq!(out["ok"], true, "{out}");
    let o = opened(&s);
    assert_eq!((o.preset.as_str(), o.ticket, o.reveal), ("shell", None, false));
    let out = call(&s, W::SessionOpen, &Caller::Url, json!({ "preset": "claude", "cwd": "/w/app", "id": "forged" }));
    assert_eq!(out["ok"], true, "{out}");
    let o = opened(&s);
    assert_eq!((o.ticket.clone(), o.reveal), (None, true));
    assert_eq!(*io.revealed.lock().unwrap(), vec![o.key]);
    let out = tg(&s, W::SessionCreate, json!({ "project": "/w/app", "text": "go" }));
    assert_eq!(out["ok"], true, "{out}");
    assert!(opened(&s).reveal);
}

#[test]
fn phone_link_and_telegram_opens_leave_the_group_to_the_shell() {
    let mut ws = ws_json();
    ws["tabs"].as_array_mut().unwrap().push(json!({ "key": "tab2", "root": { "pane": "d" }, "focus": "d" }));
    ws["panes"].as_array_mut().unwrap().push(json!({ "key": "d", "preset": "shell", "cwd": "/w/other" }));
    ws["active"] = json!("d");
    let fresh = || svc(world().with_pref(PANES_KEY, &ws.to_string())).1;
    let s = fresh();
    phone_rid(&s, W::WsOpen, json!({ "t": "ws.open", "cwd": "/w/app", "preset": "shell" }), "g1");
    assert_eq!(opened(&s).tab, None);
    let s = fresh();
    call(&s, W::SessionOpen, &Caller::Url, json!({ "preset": "claude", "cwd": "/w/app" }));
    assert_eq!(opened(&s).tab, None);
    let s = fresh();
    tg(&s, W::SessionCreate, json!({ "project": "/w/app", "text": "go" }));
    assert_eq!(opened(&s).tab, None);
}

#[test]
fn closes_renames_and_shows_become_requests() {
    let (io, s) = svc(world());
    phone_rid(&s, W::WsClose, json!({ "t": "ws.close", "paneKey": "c" }), "q2");
    assert_eq!(s.take_requests().items, vec![PaneRequest::Close { key: "c".into(), confirm: false }]);
    phone_rid(&s, W::WsRename, json!({ "t": "ws.rename", "tabKey": "tab1", "name": "Main" }), "q3");
    assert_eq!(s.take_requests().items, vec![PaneRequest::Rename { key: "a".into(), name: "Main".into() }]);
    let out = tg(&s, W::SessionFocus, json!({ "project": "/w/app", "target": { "kind": "pane", "sessionId": "pty-b" } }));
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(s.take_requests().items, vec![PaneRequest::Show { key: "b".into(), path: None, line: None, focus: true }]);
    assert_eq!(*io.revealed.lock().unwrap(), vec!["b".to_owned()]);
}

#[test]
fn a_shown_file_opens_once_then_moves_to_the_new_line_without_focus() {
    let (_, s) = svc(world());
    let out = mcp(&s, W::WorkspaceShow, "pty-a", json!({ "path": "/w/app/x.rs", "line": 3, "cwd": "/w/app" }));
    assert_eq!(out["ok"], true, "{out}");
    let o = opened(&s);
    assert_eq!((o.kind, o.path.as_deref(), o.line, o.reveal), (PaneKind::File, Some("/w/app/x.rs"), Some(3), false));
    let again = mcp(&s, W::WorkspaceShow, "pty-a", json!({ "path": "/w/app/x.rs", "line": 9, "cwd": "/w/app" }));
    assert_eq!(again["reused"], true, "{again}");
    assert_eq!(s.take_requests().items, vec![PaneRequest::Show { key: o.key, path: Some("/w/app/x.rs".into()), line: Some(9), focus: false }]);
}

#[test]
fn an_agent_closing_a_busy_pane_asks_the_owner_and_does_not_block_the_next_close() {
    let mut ws = ws_json();
    ws["panes"][1]["openedBy"] = json!("a");
    ws["panes"][2]["openedBy"] = json!("a");
    let (_, s) = svc(world().with_pref(PANES_KEY, &ws.to_string()));
    let out = mcp(&s, W::SessionClose, "pty-a", json!({ "session": "pty-b" }));
    assert_eq!(out["confirm"], true, "{out}");
    assert_eq!(s.take_requests().items, vec![PaneRequest::Close { key: "b".into(), confirm: true }]);
    let next = mcp(&s, W::SessionClose, "pty-a", json!({ "session": "pty-c" }));
    assert_eq!(next["ok"], true, "{next}");
    assert_eq!(s.take_requests().items, vec![PaneRequest::Close { key: "c".into(), confirm: false }]);
}

#[test]
fn writes_from_the_shell_never_make_a_request() {
    let io = world();
    io.links.lock().unwrap().remove("a");
    let (_, s) = svc(io);
    s.pane_count();
    assert!(s.save_panes(&without_new_panes(0)));
    assert!(s.save_panes(&json!({ "panes": [], "tabs": [] }).to_string()));
    assert!(s.save_panes(&parked("a")));
    assert_eq!(s.wake(&["a".to_owned()]), vec!["a".to_owned()]);
    s.tick();
    assert!(s.take_requests().items.is_empty());
}

#[test]
fn the_queue_is_bounded_and_drops_the_oldest() {
    let mut q = RequestQueue::default();
    for i in 0..REQUESTS_MAX + 5 {
        q.push(PaneRequest::Wake { key: format!("p{i}") });
    }
    q.push(PaneRequest::Wake { key: format!("p{}", REQUESTS_MAX + 4) });
    let got = q.take();
    assert_eq!((got.items.len(), got.seq), (REQUESTS_MAX, (REQUESTS_MAX + 5) as u64));
    assert_eq!(got.items[0], PaneRequest::Wake { key: "p5".into() });
    assert!(q.take().items.is_empty());
}

#[test]
fn a_prompt_survives_the_mirror_and_is_typed_once_into_that_pane() {
    let (io, s) = svc(world());
    let out = mcp(&s, W::SessionOpen, "pty-a", json!({ "preset": "claude", "cwd": "/w/app", "id": "tk", "prompt": "hello", "submit": true }));
    let key = out["paneKey"].as_str().unwrap().to_owned();
    assert!(s.save_panes(&without_new_panes(0)));
    assert!(state(&s, &key).is_some());
    let seq = s.take_requests().seq;
    assert!(s.save_panes(&with_pane(json!({ "key": key, "preset": "claude", "cwd": "/w/app" }), seq)));
    assert!(state(&s, &key).is_some());
    s.tick();
    assert!(io.typed_text().is_empty());
    link(&io, "pty-new", None);
    assert!(s.save_panes(&with_pane(json!({ "key": "pty-new", "origin": key, "preset": "claude", "cwd": "/w/app", "sessionId": "pty-new" }), seq)));
    assert_eq!((state(&s, &key), state(&s, "pty-new")), (None, Some(PaneState::Running)));
    s.tick();
    assert!(io.typed_text().is_empty());
    link(&io, "pty-new", Some("t9"));
    s.tick();
    s.tick();
    assert!(s.save_panes(&with_pane(json!({ "key": "pty-new", "origin": key, "preset": "claude", "cwd": "/w/app", "sessionId": "pty-new" }), seq)));
    s.tick();
    assert_eq!(io.typed_text(), vec![("pty-new".to_owned(), "hello\r".to_owned())]);
    let closed = phone_rid(&s, W::WsRename, json!({ "t": "ws.rename", "tabKey": "group2", "name": "N" }), "q4");
    assert_eq!(closed["ok"], true, "{closed}");
    let sent = mcp(&s, W::SessionSendTo, "pty-a", json!({ "session": "pty-new", "text": "more" }));
    assert_eq!(sent["ok"], true, "{sent}");
    assert_eq!(io.typed_text().last().unwrap(), &("pty-new".to_owned(), "more".to_owned()));
}

#[test]
fn a_link_prompt_is_typed_without_enter() {
    let (io, s) = svc(world());
    let out = call(&s, W::SessionOpen, &Caller::Url, json!({ "preset": "claude", "cwd": "/w/app", "prompt": "from a link", "submit": true }));
    let key = out["paneKey"].as_str().unwrap().to_owned();
    let seq = s.take_requests().seq;
    link(&io, "pty-l", Some("t8"));
    assert!(s.save_panes(&with_pane(json!({ "key": "pty-l", "origin": key, "preset": "claude", "cwd": "/w/app", "sessionId": "pty-l" }), seq)));
    s.tick();
    assert_eq!(io.typed_text(), vec![("pty-l".to_owned(), "from a link".to_owned())]);
}

#[test]
fn a_pane_the_owner_closed_before_it_started_loses_its_prompt() {
    let (io, s) = svc(world());
    let out = mcp(&s, W::SessionOpen, "pty-a", json!({ "preset": "claude", "cwd": "/w/app", "id": "tk", "prompt": "hello" }));
    let key = out["paneKey"].as_str().unwrap().to_owned();
    let seq = s.take_requests().seq;
    assert!(s.save_panes(&without_new_panes(seq)));
    assert_eq!(state(&s, &key), None);
    link(&io, &key, Some("t7"));
    s.tick();
    assert!(io.typed_text().is_empty());
}

#[test]
fn a_pane_core_closed_does_not_come_back_from_a_late_mirror() {
    let (_, s) = svc(world());
    phone_rid(&s, W::WsClose, json!({ "t": "ws.close", "paneKey": "c" }), "q5");
    assert!(s.save_panes(&without_new_panes(0)));
    assert_eq!(state(&s, "c"), None);
    let mut late = ws_json();
    late["seq"] = json!(0);
    late["panes"][2] = json!({ "key": "pty-c2", "origin": "c", "preset": "shell", "cwd": "/w/app", "sessionId": "pty-c2" });
    late["tabs"][0]["root"]["b"]["b"] = json!({ "pane": "pty-c2" });
    assert!(s.save_panes(&late.to_string()));
    assert_eq!(state(&s, "pty-c2"), None);
}

#[test]
fn the_phone_can_keep_using_the_first_key_of_a_pane() {
    let (io, s) = svc(world());
    let out = phone_rid(&s, W::WsOpen, json!({ "t": "ws.open", "cwd": "/w/app", "preset": "claude" }), "q6");
    let key = out["paneKey"].as_str().unwrap().to_owned();
    let seq = s.take_requests().seq;
    link(&io, "pty-p", Some("t6"));
    assert!(s.save_panes(&with_pane(json!({ "key": "pty-p", "origin": key, "preset": "claude", "cwd": "/w/app", "sessionId": "pty-p" }), seq)));
    let sent = phone_rid(&s, W::WsSend, json!({ "t": "ws.send", "paneKey": key, "text": "hi" }), "q7");
    assert_eq!(sent["ok"], true, "{sent}");
    assert_eq!(io.typed_text(), vec![("pty-p".to_owned(), "hi\r".to_owned())]);
}

#[test]
fn a_parked_pane_with_waiting_text_is_woken_once_and_typed_after_it_starts() {
    let io = world().with_now(NOW).with_pref(PANES_KEY, &parked("a"));
    io.links.lock().unwrap().remove("a");
    let (io, s) = svc(io);
    s.pane_count();
    assert_eq!(state(&s, "a"), Some(PaneState::Parked));
    lock(&s.model).model_mut().pane_mut("a").unwrap().prefill = Some("wake up".into());
    s.tick();
    assert_eq!(s.take_requests().items, vec![PaneRequest::Wake { key: "a".into() }]);
    assert_eq!(state(&s, "a"), Some(PaneState::Starting));
    assert!(s.save_panes(&parked("a")));
    assert_eq!(state(&s, "a"), Some(PaneState::Starting));
    s.tick();
    assert!(s.take_requests().items.is_empty());
    link(&io, "a", Some("t1"));
    s.tick();
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "wake up".to_owned())]);
    assert!(io.revealed.lock().unwrap().is_empty());
}

#[test]
fn sources_that_refuse_a_parked_pane_still_refuse_it() {
    let io = world().with_pref(PANES_KEY, &parked("b"));
    io.links.lock().unwrap().remove("b");
    let (io, s) = svc(io);
    assert_eq!(phone_rid(&s, W::WsSend, json!({ "t": "ws.send", "paneKey": "b", "text": "x" }), "q8")["error"], "notFound");
    assert_eq!(mcp(&s, W::SessionSendTo, "pty-a", json!({ "session": "pty-b", "text": "x" }))["error"], "target");
    assert_eq!(tg(&s, W::SessionSend, json!({ "project": "/w/app", "text": "x", "from": "me", "target": { "kind": "terminal", "terminalId": "t2" } }))["ok"], false);
    s.tick();
    assert_eq!(state(&s, "b"), Some(PaneState::Parked));
    assert!(s.take_requests().items.is_empty());
    assert!(io.typed_text().is_empty());
}

#[test]
fn a_writer_that_skips_save_panes_still_decides_which_panes_exist() {
    let (io, s) = svc(world());
    let out = mcp(&s, W::SessionOpen, "pty-a", json!({ "preset": "claude", "cwd": "/w/app", "id": "tk" }));
    let key = out["paneKey"].as_str().unwrap().to_owned();
    io.prefs.lock().unwrap().insert("ccm.workspace.recent".into(), "[\"/w/x\"]".into());
    s.pane_count();
    assert!(state(&s, &key).is_some());
    io.prefs.lock().unwrap().insert(PANES_KEY.into(), with_pane(json!({ "key": "z", "preset": "shell", "cwd": "/w/app", "sessionId": "pty-z" }), 0));
    s.pane_count();
    assert_eq!(state(&s, &key), None);
}
