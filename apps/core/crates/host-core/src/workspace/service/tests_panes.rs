use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use super::acts::{chunks, key_of, keys_ready, unique_names, wrap_text, KeyPress};
use super::fake::FakeIo;
use super::io::TermInfo;
use super::model::PANES_KEY;
use super::*;
use crate::workspace::{Asked, Caller, WorkspaceAction, WorkspaceHost};

pub const NOW: u64 = 1_800_000_000_000;
pub const AID: &str = "11111111-2222-4333-8444-555555555555";

pub fn ws_json() -> Value {
    json!({
        "panes": [
            { "key": "a", "preset": "claude", "cwd": "/w/app", "sessionId": "pty-a", "agentSessionId": AID },
            { "key": "b", "preset": "codex", "cwd": "/w/app", "sessionId": "pty-b" },
            { "key": "c", "preset": "shell", "cwd": "/w/app", "sessionId": "pty-c" }
        ],
        "tabs": [{ "key": "tab1", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "a" }, "b": { "dir": "row", "ratio": 0.5, "a": { "pane": "b" }, "b": { "pane": "c" } } }, "focus": "a" }],
        "active": "a"
    })
}

pub fn term(status: &str, since_ago_ms: u64, waiting_for: Option<&str>) -> TermInfo {
    TermInfo {
        status: status.into(),
        status_since: Some(core_prefs::iso(NOW - since_ago_ms)),
        waiting_for: waiting_for.map(Into::into),
        ..TermInfo::default()
    }
}

pub fn world() -> FakeIo {
    FakeIo::new()
        .with_now(NOW)
        .with_pref(PANES_KEY, &ws_json().to_string())
        .with_link("a", "pty-a", Some("t1"))
        .with_link("b", "pty-b", Some("t2"))
        .with_link("c", "pty-c", None)
        .with_terminal("t1", None, term("idle", 60_000, None))
        .with_terminal("t2", None, TermInfo { alias: Some("reviewer".into()), ..term("idle", 60_000, None) })
}

pub fn svc(io: FakeIo) -> (Arc<FakeIo>, WorkspaceService) {
    let io = Arc::new(io);
    (io.clone(), WorkspaceService::new(io))
}

pub fn call(s: &WorkspaceService, action: WorkspaceAction, caller: &Caller, args: Value) -> Value {
    match s.ask(action, args, caller, Duration::ZERO) {
        Asked::Reply(v) => v,
        Asked::Offline => json!("offline"),
    }
}

pub fn tg(s: &WorkspaceService, action: WorkspaceAction, args: Value) -> Value {
    call(s, action, &Caller::Telegram, args)
}

pub fn mcp(s: &WorkspaceService, action: WorkspaceAction, from: &str, mut args: Value) -> Value {
    args["from"] = json!(from);
    call(s, action, &Caller::Mcp { pane: from.into() }, args)
}

#[test]
fn key_helpers_follow_the_page() {
    let press = |key: &str, option: Option<u32>| KeyPress { key: key.into(), option, ..KeyPress::default() };
    assert_eq!(key_of(&press("approve", None)).as_deref(), Some("1"));
    assert_eq!(key_of(&press("option", Some(3))).as_deref(), Some("3"));
    assert_eq!(key_of(&press("deny", None)).as_deref(), Some("\u{1b}"));
    assert_eq!(key_of(&press("zzz", None)), None);
    let waiting = term("waiting", 5_000, Some("permission prompt"));
    assert!(keys_ready(&press("approve", None), Some(&waiting), true, None));
    assert!(!keys_ready(&press("approve", None), Some(&waiting), false, None));
    assert!(!keys_ready(&press("option", Some(1)), Some(&waiting), true, None));
    assert!(keys_ready(&press("esc", None), Some(&waiting), false, None));
    assert!(!keys_ready(&press("stop", None), Some(&waiting), true, None));
    let since = core_prefs::parse_iso(waiting.status_since.as_deref().unwrap()).unwrap() as f64;
    assert!(keys_ready(&KeyPress { since: Some(since), ..press("approve", None) }, Some(&waiting), true, None));
    assert!(!keys_ready(&KeyPress { since: Some(since + 1.0), ..press("approve", None) }, Some(&waiting), true, None));
    assert!(!keys_ready(&KeyPress { tool: Some("Bash".into()), ..press("approve", None) }, Some(&waiting), true, Some("Edit")));
    assert!(!keys_ready(&press("stop", None), None, true, None));
}

#[test]
fn text_is_chunked_wrapped_and_names_are_made_unique() {
    assert_eq!(wrap_text("hi", true), b"hi\r");
    assert_eq!(wrap_text("a\nb", false), b"\x1b[200~a\nb\x1b[201~");
    let big = "é".repeat(5_000);
    let parts = chunks(big.as_bytes());
    assert!(parts.iter().all(|c| c.len() <= 3800 && std::str::from_utf8(c).is_ok()));
    assert_eq!(parts.concat(), big.as_bytes());
    let mut list = vec![json!({ "name": "x" }), json!({ "name": "y" }), json!({ "name": "x" })];
    unique_names(&mut list);
    assert_eq!((list[0]["name"].as_str(), list[1]["name"].as_str(), list[2]["name"].as_str()), (Some("x #1"), Some("y"), Some("x #2")));
}

#[test]
fn telegram_status_lists_agent_panes_and_never_types() {
    let (io, s) = svc(world());
    let out = tg(&s, WorkspaceAction::SessionStatus, json!({ "project": "/w/app" }));
    assert_eq!(out["ok"], true, "{out}");
    let panes = out["panes"].as_array().unwrap();
    assert_eq!(panes.len(), 2, "{out}");
    assert_eq!((panes[0]["status"].as_str(), panes[0]["terminalId"].as_str()), (Some("idle"), Some("t1")));
    assert_eq!(panes[1]["name"], "reviewer");
    assert!(io.typed_text().is_empty());
}

#[test]
fn telegram_send_types_text_and_enter_into_the_single_target() {
    let (io, s) = svc(world());
    let many = tg(&s, WorkspaceAction::SessionSend, json!({ "project": "/w/app", "text": "go", "from": "me" }));
    assert_eq!((many["ok"].clone(), many["error"].clone()), (json!(false), json!("many")), "{many}");
    assert_eq!(many["panes"].as_array().unwrap().len(), 2);
    assert!(io.typed_text().is_empty());
    let out = tg(&s, WorkspaceAction::SessionSend, json!({ "project": "/w/app", "text": "go", "from": "me", "target": { "kind": "terminal", "terminalId": "t2" } }));
    assert_eq!((out["ok"].clone(), out["name"].clone(), out["terminalId"].clone()), (json!(true), json!("reviewer"), json!("t2")), "{out}");
    assert_eq!(io.typed_text(), vec![("b".to_owned(), "go\r".to_owned())]);
    assert_eq!(io.toasts.lock().unwrap().len(), 1);
    let gone = tg(&s, WorkspaceAction::SessionSend, json!({ "project": "/w/app", "text": "go", "from": "me", "target": { "kind": "terminal", "terminalId": "nope" } }));
    assert_eq!(gone["error"], "gone");
}

#[test]
fn telegram_send_all_skips_nothing_idle_and_reports_busy_when_typing_fails() {
    let (io, s) = svc(world());
    let out = tg(&s, WorkspaceAction::SessionSendAll, json!({ "project": "/w/app", "text": "sync", "from": "me" }));
    assert_eq!(out["names"].as_array().unwrap().len(), 2, "{out}");
    assert_eq!(io.typed_text().len(), 2);
    let none = tg(&s, WorkspaceAction::SessionSendAll, json!({ "project": "/other", "text": "x", "from": "me" }));
    assert_eq!(none["error"], "none");
    let (_, s2) = svc(world().failing_type());
    let bad = tg(&s2, WorkspaceAction::SessionSendAll, json!({ "project": "/w/app", "text": "x", "from": "me" }));
    assert_eq!(bad["ok"], false);
}

#[test]
fn telegram_keys_need_the_prompt_the_button_was_shown_for() {
    let io = world().with_terminal("t1", None, term("waiting", 5_000, Some("permission prompt")));
    let (io, s) = svc(io);
    let since = core_prefs::parse_iso(&core_prefs::iso(NOW - 5_000)).unwrap();
    let target = json!({ "kind": "terminal", "terminalId": "t1" });
    let stale = tg(&s, WorkspaceAction::SessionKeys, json!({ "project": "/w/app", "key": "approve", "target": target, "since": since + 1 }));
    assert_eq!(stale["error"], "state", "{stale}");
    assert!(io.typed_text().is_empty());
    let ok = tg(&s, WorkspaceAction::SessionKeys, json!({ "project": "/w/app", "key": "approve", "target": target, "since": since }));
    assert_eq!((ok["ok"].clone(), ok["key"].clone()), (json!(true), json!("approve")), "{ok}");
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "1".to_owned())]);
    let idle = tg(&s, WorkspaceAction::SessionKeys, json!({ "project": "/w/app", "key": "approve", "target": { "kind": "terminal", "terminalId": "t2" } }));
    assert_eq!(idle["error"], "state");
}

#[test]
fn telegram_close_focus_tail_compact_and_answer() {
    let (io, s) = svc(world().with_tail("a", "last lines"));
    let target = json!({ "kind": "pane", "sessionId": "pty-a" });
    let tail = tg(&s, WorkspaceAction::SessionTail, json!({ "project": "/w/app", "lines": 10, "target": target }));
    assert_eq!(tail["text"], "last lines");
    let no_tail = tg(&s, WorkspaceAction::SessionTail, json!({ "project": "/w/app", "lines": 10, "target": { "kind": "pane", "sessionId": "pty-b" } }));
    assert_eq!(no_tail["error"], "gone");
    let focus = tg(&s, WorkspaceAction::SessionFocus, json!({ "project": "/w/app", "target": { "kind": "pane", "sessionId": "pty-b" } }));
    assert_eq!(focus["ok"], true, "{focus}");
    assert_eq!(*io.revealed.lock().unwrap(), vec!["b".to_owned()]);
    assert_eq!(tg(&s, WorkspaceAction::SessionCompact, json!({ "project": "/w/app", "target": target }))["error"], "unavailable");
    let ans = tg(&s, WorkspaceAction::SessionAnswer, json!({ "project": "/w/app", "text": "yes", "from": "bot", "target": { "kind": "pane", "sessionId": "pty-a" } }));
    assert_eq!((ans["ok"].clone(), ans["submitted"].clone()), (json!(true), json!(true)), "{ans}");
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "yes\r".to_owned())]);
    let shell = tg(&s, WorkspaceAction::SessionAnswer, json!({ "project": "/w/app", "text": "yes", "from": "bot", "target": { "kind": "pane", "sessionId": "pty-c" } }));
    assert_eq!(shell["error"], "gone");
    let closed = tg(&s, WorkspaceAction::SessionCloseOwner, json!({ "project": "/w/app", "target": target }));
    assert_eq!(closed["ok"], true, "{closed}");
    let saved = io.prefs.lock().unwrap().get(PANES_KEY).cloned().unwrap();
    assert!(!saved.contains("\"pty-a\""), "{saved}");
    let stale = tg(&s, WorkspaceAction::SessionCloseOwner, json!({ "project": "/w/app", "target": { "kind": "pane", "sessionId": "pty-b" }, "since": 5 }));
    assert_eq!(stale["error"], "state");
}

#[test]
fn telegram_create_resume_and_resume_list() {
    let ended = |id: &str, at: &str, cwd: &str| json!({ "id": format!("t-{id}"), "status": "idle", "endedAt": at, "claudeSessionId": id, "cwd": cwd, "alias": "" });
    let list = vec![
        ended("aaaaaaaa-1111-4111-8111-aaaaaaaaaaaa", "2026-12-15T10:00:00.000Z", "/w/app/sub"),
        ended("bbbbbbbb-1111-4111-8111-bbbbbbbbbbbb", "2026-12-15T11:00:00.000Z", "/w/app"),
        ended("cccccccc-1111-4111-8111-cccccccccccc", "2026-12-15T12:00:00.000Z", "/elsewhere"),
        ended("dddddddd-1111-4111-8111-dddddddddddd", "2026-12-15T09:00:00.000Z", "/w/app/nested/x"),
    ];
    let (io, s) = svc(world().with_terminals_json(list));
    let out = tg(&s, WorkspaceAction::SessionResumeList, json!({ "project": "/w/app", "nested": ["/w/app/nested"] }));
    let items = out["items"].as_array().unwrap();
    assert_eq!(items.iter().map(|i| i["id"].as_str().unwrap()).collect::<Vec<_>>(), vec!["bbbbbbbb-1111-4111-8111-bbbbbbbbbbbb", "aaaaaaaa-1111-4111-8111-aaaaaaaaaaaa"], "{out}");
    let made = tg(&s, WorkspaceAction::SessionCreate, json!({ "project": "/w/app", "text": "hello", "from": "me" }));
    assert_eq!((made["ok"].clone(), made["name"].clone()), (json!(true), json!("app")), "{made}");
    let id = "bbbbbbbb-1111-4111-8111-bbbbbbbbbbbb";
    let resumed = tg(&s, WorkspaceAction::SessionResume, json!({ "project": "/w/app", "sessionId": id, "cwd": "/w/app" }));
    assert_eq!(resumed["ok"], true, "{resumed}");
    let outside = tg(&s, WorkspaceAction::SessionResume, json!({ "project": "/w/app", "sessionId": id, "cwd": "/elsewhere" }));
    assert_eq!(outside["error"], "gone");
    assert!(io.typed_text().is_empty());
}

#[test]
fn mcp_list_send_to_and_close_stay_inside_the_callers_project() {
    let (io, s) = svc(world());
    let list = mcp(&s, WorkspaceAction::SessionList, "pty-a", json!({}));
    let sessions = list["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 3, "{list}");
    assert_eq!((sessions[0]["self"].clone(), sessions[0]["agentSessionId"].clone()), (json!(true), json!(AID)));
    assert_eq!(sessions[1]["name"], "reviewer");
    let parsed = core_desk::mcp::parse_page::parse_mcp_page_result(&list, "list_sessions");
    assert_eq!(parsed["sessions"].as_array().unwrap().len(), 3, "{parsed}");
    assert_eq!(mcp(&s, WorkspaceAction::SessionList, "nobody", json!({}))["error"], "caller");
    let sent = mcp(&s, WorkspaceAction::SessionSendTo, "pty-a", json!({ "session": "pty-b", "text": "review this" }));
    assert_eq!((sent["ok"].clone(), sent["name"].clone()), (json!(true), json!("reviewer")), "{sent}");
    assert_eq!(io.typed_text(), vec![("b".to_owned(), "review this".to_owned())]);
    assert_eq!(mcp(&s, WorkspaceAction::SessionSendTo, "pty-a", json!({ "session": "pty-a", "text": "x" }))["error"], "target");
    assert_eq!(mcp(&s, WorkspaceAction::SessionSendTo, "pty-a", json!({ "session": "pty-c", "text": "x" }))["error"], "target");
    assert_eq!(mcp(&s, WorkspaceAction::SessionClose, "pty-a", json!({ "session": "pty-b" }))["error"], "target");
}

#[test]
fn mcp_open_session_docks_next_to_the_caller_and_submits_only_when_asked() {
    let (io, s) = svc(world());
    let out = mcp(&s, WorkspaceAction::SessionOpen, "pty-a", json!({ "preset": "codex", "cwd": "/w/app", "prompt": "do it", "submit": true, "id": "tkt" }));
    assert_eq!(out["ok"], true, "{out}");
    let key = out["paneKey"].as_str().unwrap().to_owned();
    assert!(io.typed_text().is_empty());
    s.tick();
    assert!(io.typed_text().is_empty());
    io.links.lock().unwrap().insert(key.clone(), super::io::PaneLink { session_id: "pty-new".into(), terminal_id: Some("t9".into()), running: true });
    io.terminals.lock().unwrap().insert("t9".into(), term("idle", 1_000, None));
    s.tick();
    assert_eq!(io.typed_text(), vec![(key.clone(), "do it\r".to_owned())]);
    s.tick();
    assert_eq!(io.typed_text().len(), 1);
    let bad = mcp(&s, WorkspaceAction::SessionOpen, "pty-a", json!({ "preset": "nope", "cwd": "/w/app" }));
    assert_eq!(bad, json!({ "ok": false, "error": "preset" }));
    let open = mcp(&s, WorkspaceAction::SessionList, "pty-a", json!({}));
    assert!(open["sessions"].as_array().unwrap().len() >= 3);
    let saved = io.prefs.lock().unwrap().get(PANES_KEY).cloned().unwrap();
    assert!(saved.contains(&key), "{saved}");
    assert!(!io.changes.lock().unwrap().is_empty());
}

#[test]
fn mcp_workspace_show_checks_the_path_against_the_caller() {
    let (_, s) = svc(world());
    let out = mcp(&s, WorkspaceAction::WorkspaceShow, "pty-a", json!({ "path": "/w/app/lib/a.dart", "line": 3 }));
    assert_eq!((out["ok"].clone(), out["reused"].clone()), (json!(true), json!(false)), "{out}");
    let again = mcp(&s, WorkspaceAction::WorkspaceShow, "pty-a", json!({ "path": "/w/app/lib/a.dart", "line": 9 }));
    assert_eq!(again["reused"], true, "{again}");
    assert_eq!(mcp(&s, WorkspaceAction::WorkspaceShow, "pty-a", json!({ "path": "/other/x" }))["error"], "caller");
    assert_eq!(mcp(&s, WorkspaceAction::WorkspaceShow, "pty-a", json!({}))["error"], "caller");
}
