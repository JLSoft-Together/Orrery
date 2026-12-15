use serde_json::{json, Value};

use super::handoff_merge::{is_handoff_name, merge_command, parse_handoff_list, shell_quote, wp_root, WP_SCRIPT};
use super::model::PANES_KEY;
use super::tests_panes::{call, svc, world};
use super::*;
use crate::workspace::{Caller, WorkspaceAction};

fn phone(s: &WorkspaceService, action: WorkspaceAction, cmd: Value, rid: &str) -> Value {
    call(s, action, &Caller::Phone, json!({ "device": "Pixel", "cmd": cmd, "rid": rid }))
}

fn listed() -> Value {
    json!([{ "name": "HANDOFF-x.md", "modifiedAt": 5, "bytes": 10 }, { "name": "notes.md", "modifiedAt": 9, "bytes": 1 }])
}

#[test]
fn handoff_names_and_lists_follow_the_page() {
    assert!(is_handoff_name("HANDOFF-2026-12-16.md"));
    assert!(!is_handoff_name("notes.md") && !is_handoff_name("HANDOFF/../x.md") && !is_handoff_name("HANDOFF..md"));
    let many: Vec<Value> = (1..=8).map(|i| json!({ "name": format!("HANDOFF-{i}.md"), "modifiedAt": i })).collect();
    let got = parse_handoff_list(&Value::Array(many));
    assert_eq!(got.iter().map(|h| h.name.as_str()).collect::<Vec<_>>(), vec!["HANDOFF-8.md", "HANDOFF-7.md", "HANDOFF-6.md", "HANDOFF-5.md", "HANDOFF-4.md"]);
    assert!(parse_handoff_list(&json!({ "a": 1 })).is_empty());
    assert!(parse_handoff_list(&json!([{ "name": "HANDOFF-a.md", "modifiedAt": 0 }])).is_empty());
}

#[test]
fn merge_commands_and_wp_roots_follow_the_page() {
    assert_eq!(merge_command("7a", "/w/app/").as_deref(), Some(format!("node {WP_SCRIPT} merge 7a --repo /w/app").as_str()));
    assert_eq!(merge_command("7a", "C:\\work\\my app").as_deref(), Some(format!("node {WP_SCRIPT} merge 7a --repo \"C:/work/my app\"").as_str()));
    assert_eq!(merge_command("7 a", "/w/app"), None);
    assert_eq!(merge_command("", "/w/app"), None);
    assert_eq!(merge_command("7", "/w/$app"), None);
    assert_eq!(shell_quote("a`b"), None);
    assert_eq!(wp_root(Some("/w/app.wp/7a-slug"), None, None), Some(Some("/w/app".to_owned())));
    assert_eq!(wp_root(Some("C:\\w\\app.wp\\7a-slug\\"), None, None), Some(Some("C:\\w\\app".to_owned())));
    assert_eq!(wp_root(Some("/w/app"), Some("wp/7a-slug"), Some("/w/app")), Some(Some("/w/app".to_owned())));
    assert_eq!(wp_root(Some("/w/app"), Some("main"), Some("/w/app")), None);
}

#[test]
fn phone_handoff_types_the_read_line_without_enter_and_refuses_the_rest() {
    let (io, s) = svc(world().with_desk("ccm:handoff-list", listed()));
    let ok = phone(&s, WorkspaceAction::WsHandoff, json!({ "t": "ws.handoff", "paneKey": "a", "name": "HANDOFF-x.md" }), "h1");
    assert_eq!(ok, json!({ "ok": true, "prefilled": true }));
    assert_eq!(io.typed_text(), vec![("a".to_owned(), "Read .planning/HANDOFF-x.md and continue the work from where it stops.".to_owned())]);
    assert_eq!(io.calls_to("ccm:handoff-list"), vec![json!(["/w/app"])]);
    for (pane, name, rid, want) in [("a", "HANDOFF-none.md", "h2", "notFound"), ("a", "notes.md", "h3", "notFound"), ("c", "HANDOFF-x.md", "h4", "notFound"), ("zz", "HANDOFF-x.md", "h5", "notFound")] {
        let out = phone(&s, WorkspaceAction::WsHandoff, json!({ "t": "ws.handoff", "paneKey": pane, "name": name }), rid);
        assert_eq!(out["error"], want, "{pane} {name}");
    }
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn phone_handoff_is_busy_while_a_compact_flow_owns_the_pane() {
    let (io, s) = svc(world().with_desk("ccm:handoff-list", listed()));
    let started = call(&s, WorkspaceAction::SessionCompact, &Caller::Telegram, json!({ "project": "/w/app", "target": { "kind": "pane", "sessionId": "pty-a" } }));
    assert_eq!(started["ok"], true, "{started}");
    let typed = io.typed_text().len();
    let out = phone(&s, WorkspaceAction::WsHandoff, json!({ "t": "ws.handoff", "paneKey": "a", "name": "HANDOFF-x.md" }), "h6");
    assert_eq!(out["error"], "busy", "{out}");
    assert_eq!(io.typed_text().len(), typed);
}

#[test]
fn phone_merge_opens_a_shell_and_types_the_command_without_enter() {
    let (io, s) = svc(world());
    let bad = phone(&s, WorkspaceAction::WsMerge, json!({ "t": "ws.merge", "paneKey": "a", "n": "7 a" }), "m1");
    assert_eq!(bad["error"], "invalid");
    assert_eq!(phone(&s, WorkspaceAction::WsMerge, json!({ "t": "ws.merge", "paneKey": "nope", "n": "7a" }), "m2")["error"], "notFound");
    assert_eq!(s.pane_count(), 3);
    let ok = phone(&s, WorkspaceAction::WsMerge, json!({ "t": "ws.merge", "paneKey": "a", "n": "7a" }), "m3");
    assert_eq!(ok, json!({ "ok": true, "prefilled": true }));
    assert_eq!(s.pane_count(), 4);
    assert!(io.typed_text().is_empty());
    let saved: Value = serde_json::from_str(&io.prefs.lock().unwrap().get(PANES_KEY).cloned().unwrap()).unwrap();
    let key = saved["tabs"].as_array().unwrap().iter().filter_map(|t| t["focus"].as_str()).find(|k| !["a", "b", "c"].contains(k)).unwrap().to_owned();
    assert!(!saved.to_string().contains("pendingCommand"), "{saved}");
    io.links.lock().unwrap().insert(key.clone(), super::io::PaneLink { session_id: "pty-new".into(), terminal_id: None, running: true });
    s.tick();
    assert_eq!(io.typed_text(), vec![(key, format!("node {WP_SCRIPT} merge 7a --repo /w/app"))]);
    s.tick();
    assert_eq!(io.typed_text().len(), 1);
    assert_eq!(io.noted.lock().unwrap().len(), 0);
}
