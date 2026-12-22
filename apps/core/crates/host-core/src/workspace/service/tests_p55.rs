use serde_json::json;

use super::io::PaneLink;
use super::tests_panes::{mcp, svc, term, world};
use super::tests_phone::{menu_like, phone_rid, waiting_world};
use crate::workspace::WorkspaceAction;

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
