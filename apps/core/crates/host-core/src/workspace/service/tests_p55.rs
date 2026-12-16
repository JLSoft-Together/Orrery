use serde_json::json;

use super::fake::FakeIo;
use super::io::PaneLink;
use super::model::PANES_KEY;
use super::tests_panes::{mcp, svc, term, world, ws_json, NOW};
use super::tests_phone::{menu_like, phone_rid, waiting_world};
use crate::workspace::WorkspaceAction;

fn with_deepseek(linked: bool) -> FakeIo {
    let mut ws = ws_json();
    ws["panes"].as_array_mut().unwrap().push(json!({ "key": "d", "preset": "deepseek", "cwd": "/w/app", "sessionId": "pty-d", "openedBy": "a" }));
    ws["tabs"][0]["root"] = json!({ "dir": "row", "ratio": 0.5, "a": ws["tabs"][0]["root"].clone(), "b": { "pane": "d" } });
    let mut io = FakeIo::new()
        .with_now(NOW)
        .with_pref(PANES_KEY, &ws.to_string())
        .with_link("b", "pty-b", Some("t2"))
        .with_link("c", "pty-c", None)
        .with_link("d", "pty-d", Some("t3"))
        .with_terminal("t2", None, term("idle", 60_000, None))
        .with_terminal("t3", None, term("idle", 60_000, None));
    if linked {
        io = io.with_link("a", "pty-a", Some("t1")).with_terminal("t1", None, term("idle", 60_000, None));
    } else {
        io = io.with_link("a", "pty-a", None);
    }
    io
}

#[test]
fn hand_back_types_nothing_unless_the_deepseek_pane_calls_it() {
    let (io, s) = svc(with_deepseek(true));
    s.tick();
    s.tick();
    assert!(io.typed_text().is_empty());
    let wrong = mcp(&s, WorkspaceAction::SessionHandBack, "pty-b", json!({ "summary": "s", "report": "r.md" }));
    assert_eq!(wrong, json!({ "ok": false, "error": "caller" }));
    let ghost = mcp(&s, WorkspaceAction::SessionHandBack, "pty-zzz", json!({ "summary": "s", "report": "r.md" }));
    assert_eq!(ghost["error"], "caller");
    s.tick();
    assert!(io.typed_text().is_empty());
    let out = mcp(&s, WorkspaceAction::SessionHandBack, "pty-d", json!({ "summary": "done", "report": "r.md" }));
    assert_eq!(out["ok"], true, "{out}");
    let typed = io.typed_text();
    assert_eq!(typed.len(), 1, "{typed:?}");
    assert_eq!(typed[0].0, "a");
    assert!(typed[0].1.contains("Hand-back from the DeepSeek session: done"), "{typed:?}");
    assert!(typed[0].1.ends_with('\r'));
    s.tick();
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn hand_back_waits_for_the_origin_terminal_and_types_once() {
    let (io, s) = svc(with_deepseek(false));
    let out = mcp(&s, WorkspaceAction::SessionHandBack, "pty-d", json!({ "summary": "done", "report": "r.md" }));
    assert_eq!(out["ok"], true, "{out}");
    s.tick();
    s.tick();
    assert!(io.typed_text().is_empty());
    io.links.lock().unwrap().insert("a".into(), PaneLink { session_id: "pty-a".into(), terminal_id: Some("t1".into()), running: true });
    io.terminals.lock().unwrap().insert("t1".into(), term("idle", 1_000, None));
    s.tick();
    assert_eq!(io.typed_text().len(), 1);
    s.tick();
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn open_session_without_a_prompt_never_types() {
    let (io, s) = svc(world());
    let out = mcp(&s, WorkspaceAction::SessionOpen, "pty-a", json!({ "preset": "codex", "cwd": "/w/app" }));
    assert_eq!(out["ok"], true, "{out}");
    let key = out["paneKey"].as_str().unwrap().to_owned();
    io.links.lock().unwrap().insert(key, PaneLink { session_id: "pty-new".into(), terminal_id: Some("t9".into()), running: true });
    io.terminals.lock().unwrap().insert("t9".into(), term("idle", 1_000, None));
    for _ in 0..3 {
        s.tick();
    }
    assert!(io.typed_text().is_empty());
}

#[test]
fn open_session_with_a_prompt_but_no_submit_leaves_the_line_unsent() {
    let (io, s) = svc(world());
    let out = mcp(&s, WorkspaceAction::SessionOpen, "pty-a", json!({ "preset": "codex", "cwd": "/w/app", "prompt": "draft" }));
    assert_eq!(out["ok"], true, "{out}");
    let key = out["paneKey"].as_str().unwrap().to_owned();
    s.tick();
    assert!(io.typed_text().is_empty());
    io.links.lock().unwrap().insert(key.clone(), PaneLink { session_id: "pty-new".into(), terminal_id: Some("t9".into()), running: true });
    io.terminals.lock().unwrap().insert("t9".into(), term("idle", 1_000, None));
    s.tick();
    let typed = io.typed_text();
    assert_eq!(typed.len(), 1, "{typed:?}");
    assert_eq!(typed[0].0, key);
    assert!(!typed[0].1.ends_with('\r') && !typed[0].1.contains('\n'), "{typed:?}");
}

#[test]
fn a_waiting_menu_is_never_answered_without_an_owner_click() {
    let like = menu_like();
    let (io, s) = svc(waiting_world().with_menu("b", like));
    for _ in 0..4 {
        s.tick();
    }
    assert!(s.summary_json()["tabs"].is_array());
    assert!(io.answered.lock().unwrap().is_empty());
    assert!(io.typed_text().is_empty());
    let stale = phone_rid(&s, WorkspaceAction::WsMenu, json!({ "t": "ws.menu", "paneKey": "b", "sig": "stale-sig", "index": 1 }), "m1");
    assert_ne!(stale["ok"], true, "{stale}");
    assert!(io.answered.lock().unwrap().is_empty());
    assert!(io.typed_text().is_empty());
}
