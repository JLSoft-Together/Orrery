use std::sync::{Arc, Mutex};

use serde_json::json;
use term_core::client::ClientEvent;

use super::io::PaneLink;
use super::pane_life::{open_failure_event, pty_event_of, LifeCtx, LifeEffect, McpFacts, PaneTap, PtyEvent};
use super::tests_panes::{svc, term, world};
use crate::sync::lock;
use crate::term_hub::{LifeTap, TermOpen};

fn ready(id: &str, replay: bool) -> ClientEvent {
    ClientEvent::Ready { id: id.into(), preset: "shell".into(), pid: 7, cwd: "/w/app".into(), replay, si: None, account_missing: false }
}

fn state_of(s: &super::WorkspaceService, key: &str) -> Option<String> {
    let v = serde_json::to_value(lock(&s.model).model().pane(key)?.state).ok()?;
    v.as_str().map(str::to_owned)
}

#[test]
fn client_events_map_to_pty_events() {
    assert_eq!(pty_event_of(&ready("p1", true)), Some(PtyEvent::Ready { id: "p1".into(), pid: 7, cwd: "/w/app".into(), replay: true }));
    assert_eq!(pty_event_of(&ClientEvent::Pid(9)), Some(PtyEvent::Pid(9)));
    assert_eq!(pty_event_of(&ClientEvent::Resized { cols: 80, rows: 24 }), Some(PtyEvent::Resized));
    assert_eq!(pty_event_of(&ClientEvent::Branch(Some("main".into()))), Some(PtyEvent::Branch(Some("main".into()))));
    assert_eq!(pty_event_of(&ClientEvent::Cwd(None)), Some(PtyEvent::Cwd(None)));
    assert_eq!(pty_event_of(&ClientEvent::Exit { code: 3 }), Some(PtyEvent::Exit { code: 3 }));
    assert_eq!(pty_event_of(&ClientEvent::Gone), Some(PtyEvent::Gone));
    assert_eq!(pty_event_of(&ClientEvent::Error { message: "cwd".into() }), Some(PtyEvent::Error { message: "cwd".into() }));
    assert_eq!(pty_event_of(&ClientEvent::Disconnected { code: Some(4001) }), Some(PtyEvent::Closed));
    assert_eq!(pty_event_of(&ClientEvent::Reattaching { attempt: 1 }), None);
    assert_eq!(pty_event_of(&ClientEvent::Owners(json!({}))), None);
    assert_eq!(pty_event_of(&ClientEvent::Worktree(json!({}))), None);
    assert_eq!(open_failure_event(&TermOpen::Agent { preset: "deepseek".into(), cwd: None, model: None, permission: None, effort: None, resume: None }), PtyEvent::PresetOff);
    assert_eq!(open_failure_event(&TermOpen::Attach { id: String::new(), view: false }), PtyEvent::OpenFailed);
}

#[test]
fn lifecycle_events_patch_the_pane_and_never_write_bytes() {
    let (io, s) = svc(world().with_link("c", "pty-c", None));
    let ctx = LifeCtx { visible: true, focused: true, ..LifeCtx::default() };
    let ev = pty_event_of(&ready("pty-c2", false)).unwrap();
    let out = s.on_pty_event("c", ev, ctx);
    assert!(out.contains(&LifeEffect::ReleaseTicket { ok: true }));
    assert!(out.contains(&LifeEffect::Connected(true)));
    assert!(out.contains(&LifeEffect::FocusTerm));
    assert_eq!(state_of(&s, "c").as_deref(), Some("running"));
    for ev in [ClientEvent::Pid(11), ClientEvent::Branch(Some("dev".into())), ClientEvent::Cwd(Some("/w/app/lib".into())), ClientEvent::Resized { cols: 100, rows: 30 }] {
        s.on_client_event("c", &ev, ctx);
    }
    s.on_client_event("c", &ClientEvent::Exit { code: 2 }, ctx);
    assert_eq!(state_of(&s, "c").as_deref(), Some("exited"));
    s.on_client_event("c", &ClientEvent::Gone, ctx);
    assert_eq!(state_of(&s, "c").as_deref(), Some("gone"));
    s.on_client_event("c", &ClientEvent::Error { message: "boom".into() }, ctx);
    assert_eq!(state_of(&s, "c").as_deref(), Some("error"));
    s.on_client_event("c", &ClientEvent::Disconnected { code: None }, ctx);
    s.tick();
    assert!(io.typed_text().is_empty());
    assert!(io.answered.lock().unwrap().is_empty());
}

#[test]
fn only_a_prefill_the_owner_flows_set_is_typed_and_never_on_replay() {
    let (io, s) = svc(world());
    io.links.lock().unwrap().insert("c".into(), PaneLink { session_id: "pty-c".into(), terminal_id: Some("t5".into()), running: true });
    io.terminals.lock().unwrap().insert("t5".into(), term("idle", 1_000, None));
    let replayed = s.on_pty_event("c", pty_event_of(&ready("pty-c", true)).unwrap(), LifeCtx::default());
    assert!(!replayed.contains(&LifeEffect::ArmPrefill));
    assert!(io.typed_text().is_empty());
    {
        let mut m = lock(&s.model);
        m.model_mut().pane_mut("c").unwrap().prefill = Some("draft".into());
    }
    let armed = LifeCtx { prefill_armed: true, ..LifeCtx::default() };
    let again = s.on_pty_event("c", pty_event_of(&ready("pty-c", true)).unwrap(), armed);
    assert!(!again.contains(&LifeEffect::ArmPrefill));
    assert!(io.typed_text().is_empty());
    let fresh = s.on_pty_event("c", pty_event_of(&ready("pty-c", false)).unwrap(), LifeCtx::default());
    assert!(fresh.contains(&LifeEffect::ArmPrefill));
    assert_eq!(io.typed_text().len(), 1, "{:?}", io.typed_text());
    assert_eq!(io.typed_text()[0].0, "c");
    s.on_pty_event("c", pty_event_of(&ready("pty-c", false)).unwrap(), LifeCtx::default());
    assert_eq!(io.typed_text().len(), 1);
}

#[test]
fn pane_tap_forwards_effects_and_skips_data_events() {
    let (io, s) = svc(world());
    let s = Arc::new(s);
    let seen: Arc<Mutex<Vec<Vec<LifeEffect>>>> = Arc::default();
    let sink = seen.clone();
    let tap = PaneTap::new(s.clone(), "c", Arc::new(LifeCtx::default), Arc::new(move |fx| sink.lock().unwrap().push(fx)));
    tap.on_client(&ClientEvent::Reattaching { attempt: 1 });
    assert!(seen.lock().unwrap().is_empty());
    tap.on_client(&ready("pty-c", false));
    assert_eq!(seen.lock().unwrap().len(), 1);
    assert!(seen.lock().unwrap()[0].contains(&LifeEffect::Connected(true)));
    tap.open_failed(&TermOpen::Agent { preset: "deepseek".into(), cwd: None, model: None, permission: None, effort: None, resume: None });
    assert_eq!(state_of(&s, "c").as_deref(), Some("error"));
    assert!(io.typed_text().is_empty());
}

#[test]
fn mcp_missing_follows_token_call_and_age() {
    let facts = |has_token, called, age_ms| McpFacts { has_token, called, age_ms };
    let (_, s) = svc(world().with_mcp("pty-a", facts(true, false, 40_000)).with_mcp("pty-b", facts(true, true, 90_000)));
    assert!(s.pane_mcp_missing("a"));
    assert!(!s.pane_mcp_missing("b"));
    assert!(!s.pane_mcp_missing("c"));
    assert!(!s.pane_mcp_missing("nope"));
    let (_, young) = svc(world().with_mcp("pty-a", facts(true, false, 1_000)));
    assert!(!young.pane_mcp_missing("a"));
    let (_, none) = svc(world());
    assert!(none.pane_mcp_missing("a"));
}

#[test]
fn reload_mcp_waits_for_the_owner_click() {
    let (io, s) = svc(world());
    assert!(!s.reload_mcp("a", false));
    assert!(!s.reload_mcp("c", true));
    assert!(s.reload_mcp("a", true));
    assert!(io.typed_text().is_empty());
}

#[test]
fn wake_moves_only_parked_panes_to_starting() {
    let ws = json!({
        "panes": [
            { "key": "a", "preset": "shell", "cwd": "/w/app", "parked": true },
            { "key": "b", "preset": "shell", "cwd": "/w/app", "parked": true }
        ],
        "tabs": [{ "key": "tab1", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "a" }, "b": { "pane": "b" } }, "focus": "a" }],
        "active": "a"
    });
    let io = super::fake::FakeIo::new().with_now(super::tests_panes::NOW).with_pref(super::model::PANES_KEY, &ws.to_string());
    let (_io, s) = svc(io);
    s.start_plan("a");
    assert_eq!(state_of(&s, "a").as_deref(), Some("parked"));
    let woken = s.wake(&["a".to_owned(), "nope".to_owned()]);
    assert_eq!(woken, vec!["a".to_owned()]);
    assert_eq!(state_of(&s, "a").as_deref(), Some("starting"));
    assert_eq!(state_of(&s, "b").as_deref(), Some("parked"));
    assert!(s.wake(&["a".to_owned()]).is_empty());
}

#[test]
fn save_panes_makes_a_parked_pane_wakeable_and_rejects_bad_json() {
    let (io, s) = svc(super::fake::FakeIo::new().with_now(super::tests_panes::NOW));
    assert!(s.wake(&["a".to_owned()]).is_empty());
    let ws = json!({
        "panes": [
            { "key": "a", "preset": "shell", "cwd": "/w/app", "parked": true },
            { "key": "l", "preset": "log", "cwd": "/w/app", "kind": "log" }
        ],
        "tabs": [{ "key": "g1", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "a" }, "b": { "pane": "l" } }, "focus": "a" }],
        "active": "a"
    });
    assert!(!s.save_panes("not json"));
    assert!(!s.save_panes("[]"));
    assert!(s.save_panes(&ws.to_string()));
    assert!(io.prefs.lock().unwrap().get(super::model::PANES_KEY).unwrap().contains("\"parked\":true"));
    assert_eq!(s.wake(&["a".to_owned(), "l".to_owned()]), vec!["a".to_owned()]);
    assert_eq!(state_of(&s, "a").as_deref(), Some("starting"));
}
