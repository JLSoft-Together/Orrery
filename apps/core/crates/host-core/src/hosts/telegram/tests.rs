use serde_json::{json, Value};

use super::*;
use crate::workspace::Miss;

#[test]
fn every_bot_action_maps_to_its_page_action() {
    for (bot, page) in [("status", "session.status"), ("all", "session.sendAll"), ("close", "session.closeOwner"), ("new", "session.create"), ("resumeList", "session.resumeList"), ("answer", "session.answer")] {
        assert_eq!(orrery_action(bot), Some(page));
    }
    assert_eq!(orrery_action("rm"), None);
}

#[test]
fn the_ask_request_carries_the_whole_inbound_as_args_from_telegram() {
    let req = json!({"id": "r1", "action": "send", "project": "/p", "text": "hi"});
    let out = ask_request("x", &req).unwrap();
    assert_eq!(out["id"], "x");
    assert_eq!(out["action"], "session.send");
    assert_eq!(out["args"], req);
    assert_eq!(out["caller"], json!({"source": "telegram"}));
    assert!(ask_request("x", &json!({"action": "nope"})).is_none());
    assert!(ask_request("x", &json!({})).is_none());
}

#[test]
fn the_pty_list_for_the_bot_keeps_live_panes_with_their_working_folder() {
    let census = vec![
        json!({"id": "P1", "preset": "claude", "cwd": "/p", "liveCwd": "/p/sub", "pid": 1, "alive": true}),
        json!({"id": "P2", "preset": "codex", "cwd": "/q", "pid": 2, "alive": true}),
        json!({"id": "P3", "preset": "claude", "cwd": "/p", "pid": 3, "alive": false}),
        json!({"id": "", "preset": "claude", "cwd": "/p", "alive": true}),
    ];
    assert_eq!(pty_rows(Some(census)), json!([{"id": "P1", "preset": "claude", "cwd": "/p/sub"}, {"id": "P2", "preset": "codex", "cwd": "/q"}]));
    assert_eq!(pty_rows(None), Value::Null);
    assert_eq!(pty_rows(Some(Vec::new())), json!([]));
}

#[test]
fn screenshots_pick_a_ready_online_device() {
    let snap = json!({"devices": [
        {"id": "A", "name": "Off", "online": false, "state": "ready"},
        {"id": "B", "name": "Pixel", "online": true, "state": "unauthorized"},
        {"id": "C", "name": "Tab", "online": true, "state": "ready"},
    ]});
    assert_eq!(pick_device(&snap, None), Some(("C".into(), "Tab".into())));
    assert_eq!(pick_device(&snap, Some("C")), Some(("C".into(), "Tab".into())));
    assert_eq!(pick_device(&snap, Some("A")), None);
    assert_eq!(pick_device(&json!({}), None), None);
}

#[test]
fn screenshot_png_is_decoded_and_saved_as_a_file() {
    let png = [0x89u8, 0x50, 0x4e, 0x47, 1, 2, 3];
    let url = format!("data:image/png;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png));
    let bytes = png_bytes(&url).unwrap();
    assert_eq!(bytes, png);
    assert!(png_bytes("data:image/png;base64,aGVsbG8=").is_none());
    let dir = crate::config::test_temp_dir().join(format!("orrery-host-extra-shot-{}", std::process::id()));
    let file = save_shot(&dir, &bytes).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), png);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn run_configs_drop_the_ones_that_need_trust() {
    let list = json!([
        {"id": "a", "name": "App", "shared": false},
        {"id": "b", "name": "Shared", "shared": true},
        {"id": "imp-1", "name": "Imported", "shared": false},
        {"id": "c"},
    ]);
    assert_eq!(trusted_configs(&list), vec![json!({"id": "a", "name": "App"})]);
    assert!(trusted_configs(&Value::Null).is_empty());
}

#[test]
fn run_start_picks_a_device_only_for_selected_device_configs() {
    assert!(wants_device(&json!({"type": "flutter", "device": "selected"})));
    assert!(!wants_device(&json!({"type": "custom", "device": "selected"})));
    assert!(!wants_device(&json!({"type": "android", "device": "all"})));
    assert_eq!(first_ready(&json!([{"id": "x", "state": "offline"}, {"id": "y", "state": "ready"}])), Some("y".into()));
    assert_eq!(first_ready(&json!([])), None);
}

#[test]
fn run_start_results_read_like_electron() {
    assert_eq!(start_result(&json!({"ok": true, "sessionId": "s1"})), json!({"ok": true, "sessionId": "s1"}));
    assert_eq!(start_result(&json!({"ok": true})), json!({"ok": false, "error": "failed"}));
    assert_eq!(start_result(&json!({"ok": false, "error": {"code": "denied"}})), json!({"ok": false, "error": "denied"}));
    assert_eq!(start_result(&Value::Null), json!({"ok": false, "error": "failed"}));
}

#[test]
fn run_logs_keep_the_last_200_lines_of_the_last_20_sessions() {
    let mut logs = RunLogs::default();
    let lines: Vec<Value> = (0..250).map(|i| json!({"text": format!("l{i}")})).collect();
    logs.push("s0", &lines);
    let got = logs.get("s0");
    assert_eq!(got.len(), 200);
    assert_eq!(got[0], "l50");
    logs.push("s0", &[json!("plain")]);
    assert_eq!(logs.get("s0").last().unwrap(), "plain");
    for i in 1..=20 {
        logs.push(&format!("s{i}"), &[json!("x")]);
    }
    assert!(logs.get("s0").is_empty());
    assert_eq!(logs.get("s20"), vec!["x".to_owned()]);
}

#[test]
fn telegram_page_answers_carry_a_reason() {

    assert_eq!(answer_value("a", Answer::Reply(json!({ "ok": true }))), json!({ "ok": true }));
    assert_eq!(answer_value("a", Answer::Slow), json!({ "ok": false, "error": "slow", "ask": "a" }));
    assert_eq!(answer_value("a", Answer::Failed(Miss::NoWindow)), json!({ "ok": false, "error": "offline" }));
    assert_eq!(answer_value("a", Answer::Failed(Miss::Loading)), json!({ "ok": false, "error": "loading" }));
    assert_eq!(answer_value("a", Answer::Failed(Miss::NoReply)), json!({ "ok": false, "error": "noReply" }));
}

#[test]
fn telegram_terminal_rows_and_typing_args() {
    let t = json!({ "status": "working", "statusSince": "2026-12-14T10:00:00.000Z", "waitingFor": null, "title": "secret chat" });
    assert_eq!(terminal_row("T1", Some(&t)), json!({ "id": "T1", "status": "working", "since": 1_797_242_400_000i64 }));
    assert_eq!(terminal_row("T2", None), json!({ "id": "T2", "status": "unknown" }));
    assert_eq!(type_args(&json!({ "pane": "P1", "data": "hi", "submit": true })), Some(("P1", "hi", true)));
    assert_eq!(type_args(&json!({ "pane": "P1", "data": "hi" })), Some(("P1", "hi", false)));
    assert_eq!(type_args(&json!({ "pane": "", "data": "hi" })), None);
    assert_eq!(type_args(&json!({ "pane": "P1", "data": "" })), None);
    assert_eq!(type_args(&json!({ "pane": "P1", "data": "x".repeat(70_000) })), None);
}

#[test]
fn a_telegram_ask_expires_when_the_bot_stops_waiting() {
    let req = json!({"id": "r1", "action": "send", "project": "/p", "text": "hi"});
    let out = ask_payload("x", &req, 1_000).unwrap();
    assert_eq!(out["expires"], json!(1_000 + 66_000));
    assert_eq!(out["args"], req);
    assert!(ask_payload("x", &json!({"action": "nope"}), 1_000).is_none());
}

mod wired {
    use std::sync::Arc;

    use serde_json::json;

    use super::super::{call, on_run_event};
    use crate::core::ShellKind;
    use crate::desk_wire::RUN_EVENT;
    use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
    use crate::workspace::{Caller, WorkspaceAction};

    #[test]
    fn a_sleeping_pane_answers_slow_first_and_the_wait_returns_its_result() {
        let (core, dir) = temp_core("tg-asleep");
        let ws = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionSend, json!({ "ok": true, "queued": true, "waking": "wake-1" })));
        core.attach(Arc::new(FakeUi::new()), ShellKind::Page(ws));
        let first = call(&core, "telegram.ask", &json!({ "req": { "action": "send", "project": "/w", "text": "hi" } })).unwrap().unwrap();
        assert_eq!(first, json!({ "ok": false, "error": "slow", "ask": "wake-1", "pane": true }));
        std::fs::create_dir_all(&dir).unwrap();
        core.use_prefs(Arc::new(core_prefs::Prefs::open(&dir).unwrap()));
        let s = core.workspace_service();
        s.take_requests();
        assert!(s.save_panes(r#"{"panes":[{"key":"a","preset":"claude","cwd":"/w","parked":true}],"tabs":[{"key":"g","root":{"pane":"a"},"focus":"a"}],"active":"a","seq":0}"#));
        let sent = s.answer_as(WorkspaceAction::SessionSend, &json!({ "project": "/w", "text": "hi", "from": "me" }), &Caller::Telegram).unwrap();
        assert_eq!(sent["waking"], "wake-1", "{sent}");
        let seq = s.take_requests().seq;
        assert!(s.save_panes(&json!({ "panes": [], "tabs": [], "seq": seq }).to_string()));
        let got = call(&core, "telegram.askWait", &json!({ "ask": "wake-1" })).unwrap().unwrap();
        assert_eq!(got, json!({ "ok": false, "error": "gone" }));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn without_a_page_the_ask_goes_to_the_workspace_as_telegram() {
        let (core, dir) = temp_core("tg-native");
        let ws = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionSend, json!({ "ok": true, "sent": 1 })));
        core.attach(Arc::new(FakeUi::new()), ShellKind::Page(ws.clone()));
        let got = call(&core, "telegram.ask", &json!({ "req": { "action": "send", "project": "/p", "text": "hi" } })).unwrap().unwrap();
        assert_eq!(got, json!({ "ok": true, "sent": 1 }));
        let calls = ws.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].caller, Caller::Telegram);
        assert_eq!(calls[0].args["text"], "hi");
        let off = call(&core, "telegram.ask", &json!({ "req": { "action": "tail" } })).unwrap().unwrap();
        assert_eq!(off, json!({ "ok": false, "error": "offline" }));
        assert_eq!(call(&core, "telegram.ask", &json!({ "req": { "action": "rm" } })).unwrap().unwrap()["error"], "unavailable");
        assert_eq!(call(&core, "telegram.askWait", &json!({ "ask": "a1" })).unwrap().unwrap()["error"], "noReply");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn run_logs_are_kept_only_after_the_bot_side_listens() {
        let (core, dir) = temp_core("tg-feed");
        let ui = Arc::new(FakeUi::new());
        core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
        let event = json!({ "type": "log", "sessionId": "s1", "lines": ["a", { "text": "b" }] });
        on_run_event(&core, &event);
        assert_eq!(call(&core, "telegram.runLog", &json!({ "sessionId": "s1" })).unwrap().unwrap(), json!([]));
        super::super::listen(&core);
        core.emit(RUN_EVENT, event);
        assert_eq!(call(&core, "telegram.runLog", &json!({ "sessionId": "s1" })).unwrap().unwrap(), json!(["a", "b"]));
        assert_eq!(lock(&ui.emits).len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn focus_and_locale_use_the_core() {
        let (core, dir) = temp_core("tg-focus");
        let ui = Arc::new(FakeUi::new().with_main(false));
        core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
        assert_eq!(call(&core, "telegram.focus", &json!({})).unwrap().unwrap(), json!(true));
        assert_eq!(ui.shown.load(std::sync::atomic::Ordering::SeqCst), 1);
        let loc = call(&core, "telegram.locale", &json!({})).unwrap().unwrap();
        assert!(loc == "en" || loc == "vi");
        let load = call(&core, "telegram.load", &json!({})).unwrap().unwrap();
        assert!(load.is_null() || load.get("cpu").is_some(), "{load}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
