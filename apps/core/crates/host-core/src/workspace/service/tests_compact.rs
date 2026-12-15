use core_vm::workspace::compact::{handoff_file, LocalStamp};
use serde_json::json;

use super::io::TermInfo;
use super::tests_panes::{call, svc, term, tg, world, NOW};
use super::*;
use crate::workspace::{Caller, WorkspaceAction};

fn file() -> String {
    handoff_file("/w/app", &LocalStamp::from_ms(NOW as i64, 0))
}

fn set_term(io: &super::fake::FakeIo, status: &str, compactions: u64) {
    let info = TermInfo { compactions, ..term(status, 60_000, None) };
    io.terminals.lock().unwrap().insert("t1".into(), info);
}

fn compact_tg(s: &WorkspaceService) -> serde_json::Value {
    tg(s, WorkspaceAction::SessionCompact, json!({ "project": "/w/app", "target": { "kind": "pane", "sessionId": "pty-a" } }))
}

fn compact_phone(s: &WorkspaceService, pane: &str, rid: &str) -> serde_json::Value {
    call(s, WorkspaceAction::WsCompact, &Caller::Phone, json!({ "device": "Pixel", "cmd": { "t": "ws.compact", "paneKey": pane }, "rid": rid }))
}

#[test]
fn a_busy_pane_receives_no_byte_from_compact() {
    for status in ["working", "waiting", "stale", "unknown"] {
        let (io, s) = svc(world());
        set_term(&io, status, 0);
        let out = compact_tg(&s);
        assert_eq!(out["ok"], false, "{status}: {out}");
        let phone = compact_phone(&s, "a", &format!("r-{status}"));
        assert_eq!(phone["ok"], false, "{status}: {phone}");
        s.tick();
        assert!(io.typed_text().is_empty(), "{status}: {:?}", io.typed_text());
        assert!(io.toasts.lock().unwrap().is_empty(), "{status}");
        let saved = io.prefs.lock().unwrap().get(super::model::PANES_KEY).cloned().unwrap();
        assert!(!saved.contains("\"compact\""), "{status}: {saved}");
    }
}

#[test]
fn only_claude_and_codex_term_panes_can_compact() {
    let (io, s) = svc(world());
    assert_eq!(compact_phone(&s, "c", "r1")["error"], "notFound");
    assert_eq!(compact_phone(&s, "nope", "r2")["error"], "notFound");
    assert!(io.typed_text().is_empty());
}

#[test]
fn an_idle_pane_gets_the_handoff_prompt_once() {
    let (io, s) = svc(world());
    let out = compact_tg(&s);
    assert_eq!((out["ok"].clone(), out["action"].clone()), (json!(true), json!("compact")), "{out}");
    let typed = io.typed_text();
    assert_eq!(typed.len(), 1, "{typed:?}");
    assert_eq!(typed[0].0, "a");
    assert!(typed[0].1.contains(&file()) && typed[0].1.starts_with("Prepare for /compact") && typed[0].1.ends_with('\r'), "{typed:?}");
    assert_eq!(io.toasts.lock().unwrap()[0].0, "Asked app to write a handoff");
    let again = compact_tg(&s);
    assert_eq!(again["error"], "busy", "{again}");
    assert_eq!(compact_phone(&s, "a", "r3")["error"], "busy");
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn the_flow_runs_handoff_then_compact_then_resume_and_never_types_while_busy() {
    let (io, s) = svc(world().with_desk("ccm:read-file", json!({ "kind": "text" })));
    assert_eq!(compact_tg(&s)["ok"], true);
    s.tick();
    assert_eq!(io.typed_text().len(), 1);

    set_term(&io, "working", 0);
    s.tick();
    assert_eq!(io.typed_text().len(), 1);
    assert!(io.calls_to("ccm:read-file").is_empty());

    set_term(&io, "idle", 0);
    s.tick();
    assert_eq!(io.calls_to("ccm:read-file"), vec![json!([file()])]);
    let typed = io.typed_text();
    assert_eq!(typed.len(), 2, "{typed:?}");
    assert_eq!(typed[1], ("a".to_owned(), "/compact\r".to_owned()));

    s.tick();
    assert_eq!(io.typed_text().len(), 2);

    set_term(&io, "idle", 1);
    s.tick();
    let typed = io.typed_text();
    assert_eq!(typed.len(), 3, "{typed:?}");
    assert_eq!(typed[2].1, format!("Read `{}` and continue.\r", file()));
    s.tick();
    assert_eq!(io.typed_text().len(), 3);
    let saved = io.prefs.lock().unwrap().get(super::model::PANES_KEY).cloned().unwrap();
    assert!(!saved.contains("\"compact\"") && !saved.contains("prefillAuto"), "{saved}");
}

#[test]
fn a_missing_handoff_file_types_nothing_and_says_so_once() {
    let (io, s) = svc(world().with_desk("ccm:read-file", json!({ "kind": "missing" })));
    assert_eq!(compact_tg(&s)["ok"], true);
    set_term(&io, "working", 0);
    s.tick();
    set_term(&io, "idle", 0);
    s.tick();
    assert_eq!(io.typed_text().len(), 1);
    let toasts = io.toasts.lock().unwrap().clone();
    assert!(toasts.iter().any(|t| t.0.contains("went idle without writing")), "{toasts:?}");
    set_term(&io, "working", 0);
    s.tick();
    set_term(&io, "idle", 0);
    s.tick();
    assert_eq!(io.toasts.lock().unwrap().iter().filter(|t| t.0.contains("went idle without writing")).count(), 1);
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn the_sweep_disarms_auto_after_ten_minutes_and_cancel_clears_the_flow() {
    let (io, s) = svc(world());
    assert_eq!(compact_tg(&s)["ok"], true);
    *io.now.lock().unwrap() = NOW + 11 * 60_000;
    s.tick();
    let toasts = io.toasts.lock().unwrap().clone();
    assert!(toasts.iter().any(|t| t.0.contains("took too long")), "{toasts:?}");
    assert!(s.compact_cancel("a"));
    assert!(!s.compact_cancel("a"));
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn the_auto_setting_off_types_compact_and_the_resume_line_without_enter() {
    let (io, s) = svc(world().with_pref(super::compact::AUTO_KEY, "0").with_desk("ccm:read-file", json!({ "kind": "text" })));
    assert_eq!(compact_tg(&s)["ok"], true);
    set_term(&io, "working", 0);
    s.tick();
    set_term(&io, "idle", 0);
    s.tick();
    set_term(&io, "idle", 1);
    s.tick();
    let typed = io.typed_text();
    assert_eq!(typed.len(), 3, "{typed:?}");
    assert!(typed[0].1.ends_with('\r'));
    assert_eq!(typed[1].1, "/compact");
    assert_eq!(typed[2].1, format!("Read `{}` and continue.", file()));
}
