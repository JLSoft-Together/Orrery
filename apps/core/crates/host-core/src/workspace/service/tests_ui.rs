use core_vm::workspace::{UiLayout, UiPane, WsPane};
use serde_json::{json, Value};

use super::fake::FakeIo;
use super::io::PaneLink;
use super::model::PANES_KEY;
use super::tests_panes::{call, svc, term, NOW};
use super::*;
use crate::sync::lock;
use crate::workspace::{Caller, WorkspaceAction};

fn ui(key: &str, preset: &str, started: bool) -> UiPane {
    UiPane { key: key.into(), preset: preset.into(), cwd: Some("/w/app".into()), started, ..UiPane::default() }
}

fn layout(panes: Vec<UiPane>, active: &str) -> UiLayout {
    UiLayout { panes, active: Some(active.into()).filter(|a: &String| !a.is_empty()) }
}

fn keys(list: &[WsPane]) -> Vec<&str> {
    list.iter().map(|p| p.key.as_str()).collect()
}

fn phone(s: &WorkspaceService, action: WorkspaceAction, cmd: Value) -> Value {
    call(s, action, &Caller::Phone, json!({ "device": "Pixel", "cmd": cmd }))
}

fn summary_keys(v: &Value) -> Vec<String> {
    v["tabs"].as_array().into_iter().flatten().flat_map(|t| t["panes"].as_array().unwrap().iter().map(|p| p["key"].as_str().unwrap().to_owned())).collect()
}

fn fresh() -> FakeIo {
    FakeIo::new().with_now(NOW)
}

#[test]
fn the_first_sync_replaces_panes_of_the_last_run_and_publishes_shells_too() {
    let old = json!({ "panes": [{ "key": "old", "preset": "claude", "cwd": "/w", "sessionId": "dead" }], "tabs": [{ "key": "t1", "root": { "pane": "old" }, "focus": "old" }], "active": "old" });
    let (io, s) = svc(fresh().with_pref(PANES_KEY, &old.to_string()));
    assert!(!s.ui_attached());
    let out = s.sync_ui(&layout(vec![ui("a", "shell", true), ui("b", "claude", false)], "a"));
    assert_eq!(keys(&out), ["a", "b"]);
    assert!(s.ui_attached());
    assert_eq!((out[0].parked, out[1].parked), (false, true));
    let sent = lock(&io.published).last().cloned().unwrap();
    assert_eq!(summary_keys(&sent), ["a", "b"]);
    assert_eq!(sent["tabs"][0]["panes"][0]["state"], "starting");
    assert_eq!(sent["tabs"][1]["panes"][0]["state"], "parked");
    assert!(sent["tabs"][0]["key"].is_string());
    assert!(lock(&io.changes).is_empty(), "a sync from the UI must not echo back");
    assert_eq!(phone(&s, WorkspaceAction::WsReopen, json!({}))["error"], "notFound");
}

#[test]
fn an_empty_first_sync_clears_the_last_run_and_the_phone_board() {
    let (io, s) = svc(fresh());
    s.sync_ui(&layout(vec![ui("a", "shell", true)], "a"));
    s.sync_ui(&layout(vec![], ""));
    assert_eq!(s.pane_count(), 0);
    assert!(summary_keys(lock(&io.published).last().unwrap()).is_empty());
}

#[test]
fn a_pane_the_phone_opened_survives_a_sync_that_does_not_know_it_yet() {
    let (io, s) = svc(fresh());
    s.sync_ui(&layout(vec![ui("a", "shell", true)], "a"));
    let out = phone(&s, WorkspaceAction::WsOpen, json!({ "cwd": "/w/app", "preset": "claude", "prompt": "hi", "submit": true }));
    let key = out["paneKey"].as_str().unwrap().to_owned();
    assert!(!lock(&io.changes).is_empty());
    let kept = s.sync_ui(&layout(vec![ui("a", "shell", true)], "a"));
    assert_eq!(keys(&kept), ["a", key.as_str()]);
    assert!(!kept[1].parked && kept[1].session.is_some());
    let both = s.sync_ui(&layout(vec![ui("a", "shell", true), ui(&key, "claude", true)], "a"));
    assert_eq!(both.len(), 2);
    lock(&io.links).insert(key.clone(), PaneLink { session_id: key.clone(), terminal_id: Some("t9".into()), running: true });
    lock(&io.terminals).insert("t9".into(), term("idle", 0, None));
    s.tick();
    assert_eq!(io.typed_text(), vec![(key.clone(), "hi\r".to_owned())]);
    let gone = s.sync_ui(&layout(vec![ui("a", "shell", true)], "a"));
    assert_eq!(keys(&gone), ["a"]);
}

#[test]
fn a_pane_the_phone_closed_is_not_added_back_by_a_late_sync() {
    let (_, s) = svc(fresh());
    let two = layout(vec![ui("a", "shell", true), ui("b", "shell", true)], "a");
    s.sync_ui(&two);
    assert_eq!(phone(&s, WorkspaceAction::WsClose, json!({ "paneKey": "b" })), json!({ "ok": true }));
    assert_eq!(keys(&s.sync_ui(&two)), ["a"]);
    assert_eq!(keys(&s.sync_ui(&layout(vec![ui("a", "shell", true)], "a"))), ["a"]);
    let back = phone(&s, WorkspaceAction::WsReopen, json!({}));
    assert_eq!(back["ok"], true, "{back}");
    assert_eq!(s.ui_panes().len(), 2);
}

#[test]
fn tab_names_from_the_phone_stay_when_the_ui_syncs() {
    let (_, s) = svc(fresh());
    let one = layout(vec![ui("a", "shell", false)], "a");
    let tab = s.sync_ui(&one)[0].tab.clone();
    assert_eq!(phone(&s, WorkspaceAction::WsRename, json!({ "tabKey": tab, "name": "Main" })), json!({ "ok": true }));
    let out = s.sync_ui(&one);
    assert_eq!(out[0].tab_name.as_deref(), Some("Main"));
    assert!(out[0].parked);
    assert_eq!(s.wake(&["a".to_owned()]), vec!["a".to_owned()]);
    assert!(!s.sync_ui(&one)[0].parked);
}

#[test]
fn an_agent_typed_in_a_shell_takes_prompts_and_goes_back_to_shell_when_it_ends() {
    let sid = "0f8fad5b-d9cb-469f-a165-70867728950e";
    let io = fresh()
        .with_link("a", "a", Some("t1"))
        .with_terminal("t1", None, term("idle", 0, None))
        .with_terminals_json(vec![json!({ "id": "t1", "status": "idle", "provider": "claude", "claudeSessionId": sid })]);
    let (io, s) = svc(io);
    s.sync_ui(&layout(vec![ui("a", "shell", true)], "a"));
    let v = s.summary_json();
    assert_eq!(v["tabs"][0]["panes"][0]["agent"], "claude", "{v}");
    assert_eq!(phone(&s, WorkspaceAction::WsSend, json!({ "paneKey": "a", "text": "go" }))["ok"], true);
    lock(&io.links).insert("a".into(), PaneLink { session_id: "a".into(), terminal_id: None, running: true });
    lock(&io.terms_json).clear();
    assert_eq!(s.summary_json()["tabs"][0]["panes"][0]["agent"], "shell");
    lock(&io.links).insert("a".into(), PaneLink { session_id: "a".into(), terminal_id: None, running: false });
    assert_eq!(s.summary_json()["tabs"][0]["panes"][0]["state"], "exited");
}

#[test]
fn host_ids_are_unique_uuids_for_panes_and_sessions() {
    use core_vm::workspace::store::WsIds;
    let mut ids = super::ui_sync::HostIds;
    let (a, b) = (ids.key('p', 1.0), ids.key('p', 1.0));
    assert_ne!(a, b);
    assert!(crate::agent_env::presets::is_session_id(&a) && crate::agent_env::presets::is_session_id(&ids.uuid()));
    assert!(ids.key('t', 1.0).starts_with('t'));
}

#[test]
fn a_pane_the_phone_opened_gets_its_own_tab_so_a_rename_touches_one_pane() {
    let (_, s) = svc(fresh());
    let one = layout(vec![ui("a", "shell", true)], "a");
    s.sync_ui(&one);
    let key = phone(&s, WorkspaceAction::WsOpen, json!({ "cwd": "/w/app", "preset": "shell" }))["paneKey"].as_str().unwrap().to_owned();
    let got = s.sync_ui(&one);
    assert_eq!(keys(&got), ["a", key.as_str()]);
    assert_ne!(got[0].tab, got[1].tab);
    assert_eq!(phone(&s, WorkspaceAction::WsRename, json!({ "tabKey": got[1].tab, "name": "Logs" })), json!({ "ok": true }));
    let out = s.sync_ui(&layout(vec![ui("a", "shell", true), ui(&key, "shell", true)], "a"));
    assert_eq!((out[0].tab_name.as_deref(), out[1].tab_name.as_deref()), (None, Some("Logs")));
}

#[test]
fn a_name_the_ui_kept_from_the_last_run_comes_back_with_the_tab() {
    let (_, s) = svc(fresh());
    let one = layout(vec![UiPane { name: Some("Main".into()), ..ui("a", "shell", false) }], "a");
    let out = s.sync_ui(&one);
    assert_eq!(out[0].tab_name.as_deref(), Some("Main"));
    assert_eq!(phone(&s, WorkspaceAction::WsRename, json!({ "tabKey": out[0].tab, "name": "" })), json!({ "ok": true }));
    assert_eq!(s.sync_ui(&one)[0].tab_name, None, "the name on the phone wins after the first sync");
}

#[test]
fn a_pane_moved_on_the_phone_tells_the_ui_its_new_tab() {
    let (io, s) = svc(fresh());
    let two = layout(vec![UiPane { name: Some("Main".into()), ..ui("a", "shell", true) }, ui("b", "shell", true)], "a");
    let tab = s.sync_ui(&two)[0].tab.clone();
    assert!(lock(&io.changes).is_empty());
    assert_eq!(phone(&s, WorkspaceAction::WsMove, json!({ "paneKey": "b", "tabKey": tab })), json!({ "ok": true }));
    assert!(!lock(&io.changes).is_empty());
    let out = s.sync_ui(&two);
    assert_eq!(out.iter().map(|p| (p.key.as_str(), p.tab == tab, p.tab_name.as_deref())).collect::<Vec<_>>(), [("a", true, Some("Main")), ("b", true, None)]);
}
