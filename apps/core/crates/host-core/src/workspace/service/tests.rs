use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use super::fake::FakeIo;
use super::io::TermInfo;
use super::*;
use crate::workspace::{Asked, Caller, WorkspaceAction, WorkspaceHost};

const ROOT: &str = "/w/app";

fn service(io: FakeIo) -> (Arc<FakeIo>, WorkspaceService) {
    let io = Arc::new(io);
    let s = WorkspaceService::new(io.clone()).with_run_wait(Duration::from_millis(200));
    (io, s)
}

fn term(alias: Option<&str>, title: Option<&str>, source: Option<&str>, status: &str) -> TermInfo {
    TermInfo { alias: alias.map(Into::into), title: title.map(Into::into), name_source: source.map(Into::into), status: status.into(), last_activity_at: None }
}

fn ask(s: &WorkspaceService, action: WorkspaceAction, args: Value) -> Value {
    match s.ask(action, args, &Caller::Mcp { pane: "p1".into() }, Duration::ZERO) {
        Asked::Reply(v) => v,
        Asked::Offline => json!("offline"),
    }
}

fn session(id: &str, cfg: &str, device: Option<&str>, state: &str, started: u64) -> Value {
    json!({ "id": id, "configId": cfg, "configName": "App", "type": "flutter", "cwd": ROOT, "deviceId": device, "deviceName": device.map(|_| "Pixel"), "state": state, "startedAt": started })
}

fn run_io() -> FakeIo {
    FakeIo::new()
        .with_pane("p1", ROOT, 7)
        .with_desk("ccm:run-configs", json!([
            { "id": "c1", "name": "App", "type": "flutter", "cwd": ROOT, "device": "selected" },
            { "id": "c2", "name": "Pinned", "type": "android", "cwd": ROOT, "device": "emu-1" },
            { "id": "c3", "name": "Script", "type": "custom", "cwd": ROOT }
        ]))
        .with_desk("ccm:run-devices", json!([
            { "id": "d1", "name": "Pixel", "platform": "android-arm64", "state": "ready", "source": "flutter" },
            { "id": "d2", "name": "Chrome", "platform": "web-javascript", "state": "ready", "source": "flutter" }
        ]))
        .with_desk("ccm:run-detect", json!({ "root": ROOT, "projects": [{ "dir": ROOT, "kind": "flutter", "platforms": ["android"] }] }))
        .with_desk("ccm:run-sessions", json!([]))
        .with_pref("ccm.run.selected", r#"{"\\w\\app":{"config":"c1","device":"d2"}}"#)
}

#[test]
fn owner_notify_keeps_a_note_for_the_callers_terminal() {
    let io = FakeIo::new().with_pane("p1", "/w/app", 41).with_terminal("t1", Some(41), term(None, Some("chat summary"), Some("auto"), "idle")).with_now(1_700_000_000_000);
    let (_, s) = service(io);
    let out = ask(&s, WorkspaceAction::OwnerNotify, json!({ "from": "p1", "text": "  done\u{0007} build  ", "level": "done", "merged": 2.7 }));
    assert_eq!(out, json!({ "ok": true, "tool": "notify_owner", "name": "app", "terminalId": "t1", "inbox": true }));
    let note = s.note_of("t1").expect("note");
    assert_eq!((note.text.as_str(), note.level.as_str(), note.merged), ("done build", "done", 2));
    assert_eq!(note.at, "2023-11-14T22:13:20.000Z");
}

#[test]
fn owner_notify_refuses_unknown_callers_and_bad_input() {
    let (_, s) = service(FakeIo::new().with_pane("p1", "/w/app", 0));
    assert_eq!(ask(&s, WorkspaceAction::OwnerNotify, json!({ "from": "nope", "text": "x", "level": "info" })), json!({ "ok": false, "error": "caller" }));
    assert_eq!(ask(&s, WorkspaceAction::OwnerNotify, json!({ "from": "p1", "text": "x", "level": "loud" })), json!({ "ok": false, "error": "failed" }));
    assert_eq!(ask(&s, WorkspaceAction::OwnerNotify, json!({ "from": "p1", "text": "\u{0007}", "level": "info" })), json!({ "ok": false, "error": "failed" }));
    let out = ask(&s, WorkspaceAction::OwnerNotify, json!({ "from": "p1", "text": "hi", "level": "info" }));
    assert_eq!(out, json!({ "ok": true, "tool": "notify_owner", "name": "app", "inbox": false }));
    assert!(s.notes_json().as_object().unwrap().is_empty());
}

#[test]
fn a_pane_of_the_saved_workspace_names_the_caller_like_the_page() {
    let panes = json!({
        "panes": [{ "key": "a", "preset": "claude", "cwd": "/w/api", "sessionId": "pty-a", "terminalId": "t9" }],
        "tabs": [{ "key": "tab1", "root": { "pane": "a" }, "focus": "a", "name": "Backend" }],
        "active": "a"
    });
    let io = FakeIo::new().with_pref("ccm.workspace.panes", &panes.to_string()).with_terminal("t9", None, term(None, Some("auto title"), None, "working"));
    let (io, s) = service(io);
    assert_eq!(s.pane_count(), 1);
    let c = s.caller("pty-a").expect("caller");
    assert_eq!((c.pane_key.as_deref(), c.name.as_str(), c.terminal_id.as_deref()), (Some("a"), "Backend", Some("t9")));
    io.terminals.lock().unwrap().insert("t9".into(), term(Some("api agent"), None, None, "working"));
    assert_eq!(s.caller("pty-a").unwrap().name, "api agent");
    io.terminals.lock().unwrap().insert("t9".into(), term(None, Some("Named"), Some("user"), "stale"));
    let c = s.caller("pty-a").unwrap();
    assert_eq!((c.name.as_str(), c.terminal_id), ("Backend", None));
    assert!(s.caller("").is_none());
}

#[test]
fn run_status_lists_configs_devices_and_sessions_with_the_saved_pick() {
    let (io, s) = service(run_io());
    s.on_run_event(&json!({ "type": "session", "session": session("s1", "c1", Some("d1"), "running", 10) }));
    let out = ask(&s, WorkspaceAction::RunStatus, json!({ "from": "p1", "cwd": ROOT }));
    assert_eq!(out["configs"], json!([
        { "id": "c1", "name": "App", "type": "flutter", "selected": true },
        { "id": "c2", "name": "Pinned", "type": "android", "selected": false, "device": "emu-1" },
        { "id": "c3", "name": "Script", "type": "custom", "selected": false }
    ]));
    assert_eq!(out["devices"][0], json!({ "serial": "d1", "name": "Pixel", "platform": "android-arm64", "state": "ready", "selected": true }));
    assert_eq!(out["devices"][1]["selected"], false);
    assert_eq!(out["sessions"][0]["state"], "running");
    assert_eq!(out["sessions"][0]["lastError"], Value::Null);
    assert_eq!(out["focused"], "s1");
    assert_eq!(io.calls_to("ccm:run-configs"), vec![json!([ROOT])]);
    let parsed = core_desk::mcp::parse_page::parse_mcp_page_result(&out, "run_status");
    assert_eq!(parsed["ok"], true, "{parsed}");
}

#[test]
fn run_app_starts_refuses_and_waits_like_the_page() {
    let (io, s) = service(run_io().with_desk("ccm:run-start", json!({ "ok": true, "sessionId": "s9" })));
    let out = ask(&s, WorkspaceAction::RunApp, json!({ "from": "p1", "cwd": ROOT, "action": "start" }));
    assert_eq!(out["refused"], Value::Null);
    assert_eq!(io.calls_to("ccm:run-start"), vec![json!([{ "root": ROOT, "configId": "c1", "deviceId": "d1" }])]);
    let out = ask(&s, WorkspaceAction::RunApp, json!({ "from": "p1", "cwd": ROOT, "action": "start", "config": "zz" }));
    assert_eq!(out["refused"], json!({ "code": "config" }));
    let out = ask(&s, WorkspaceAction::RunApp, json!({ "from": "p1", "cwd": ROOT, "action": "start", "config": "c2", "device": "d1" }));
    assert_eq!(out["refused"], json!({ "code": "device" }));
    let out = ask(&s, WorkspaceAction::RunApp, json!({ "from": "p1", "cwd": ROOT, "action": "stop" }));
    assert_eq!(out["refused"], json!({ "code": "no-session" }));
    s.on_run_event(&json!({ "type": "session", "session": session("s1", "c1", Some("d1"), "building", 10) }));
    let out = ask(&s, WorkspaceAction::RunApp, json!({ "from": "p1", "cwd": ROOT, "action": "start" }));
    assert_eq!(out["refused"], json!({ "code": "running" }));
    assert_eq!(out["session"]["state"], "starting");
    let out = ask(&s, WorkspaceAction::RunApp, json!({ "from": "p1", "cwd": ROOT, "action": "reload" }));
    assert_eq!(out["refused"], json!({ "code": "not-running" }));
    assert_eq!(ask(&s, WorkspaceAction::RunApp, json!({ "from": "x", "cwd": ROOT, "action": "start" })), json!({ "ok": false, "error": "caller" }));
}

#[test]
fn a_slow_stop_answers_waiting() {
    let (_, s) = service(run_io().with_desk("ccm:run-stop", json!({ "ok": true })).slow("ccm:run-stop", Duration::from_millis(600)));
    s.on_run_event(&json!({ "type": "session", "session": session("s1", "c1", Some("d1"), "running", 10) }));
    let out = ask(&s, WorkspaceAction::RunApp, json!({ "from": "p1", "cwd": ROOT, "action": "stop" }));
    assert_eq!(out["refused"], json!({ "code": "waiting" }));
    assert_eq!(out["session"]["id"], "s1");
}

#[test]
fn run_log_reads_the_tail_and_follows_the_cursor() {
    let (_, s) = service(run_io());
    s.on_run_event(&json!({ "type": "session", "session": session("s1", "c1", None, "failed", 10) }));
    let lines: Vec<Value> = (0..5).map(|i| json!({ "stream": "app", "text": format!("line {i}") })).collect();
    s.on_run_event(&json!({ "type": "log", "sessionId": "s1", "lines": lines }));
    s.on_run_event(&json!({ "type": "log", "sessionId": "s1", "lines": [{ "stream": "app", "level": "E", "text": "boom" }] }));
    s.on_run_event(&json!({ "type": "log", "sessionId": "nope", "lines": [{ "stream": "app", "text": "lost" }] }));
    let out = ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 2 }));
    assert_eq!(out["lines"], json!([{ "stream": "app", "text": "line 4" }, { "stream": "app", "level": "E", "text": "boom" }]));
    assert_eq!(out["cursor"], "s1.0.6");
    assert_eq!(out["session"]["lastError"], "boom");
    assert_eq!(out["partial"], false);
    let out = ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 2, "since": "s1.0.2" }));
    assert_eq!(out["lines"], json!([{ "stream": "app", "text": "line 2" }, { "stream": "app", "text": "line 3" }]));
    assert_eq!(out["cursor"], "s1.0.4");
    assert_eq!(out.get("reset"), None);
    let out = ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 50, "since": "other.0.2" }));
    assert_eq!(out["reset"], true);
    assert_eq!(out["lines"].as_array().unwrap().len(), 6);
    let out = ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 50, "match": "LINE [13]", "ignoreCase": true }));
    assert_eq!(out["lines"].as_array().unwrap().len(), 2);
    assert_eq!(ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 5, "match": "(" })), json!({ "ok": false, "error": "failed" }));
    let out = ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 5, "errorsOnly": true }));
    assert_eq!(out["lines"], json!([{ "stream": "app", "level": "E", "text": "boom" }]));
    let parsed = core_desk::mcp::parse_page::parse_mcp_page_result(&out, "run_log");
    assert_eq!(parsed["ok"], true, "{parsed}");
}

#[test]
fn run_log_without_a_session_and_restored_sessions() {
    let (_, s) = service(run_io());
    assert_eq!(ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 5 })), json!({ "ok": true, "tool": "run_log", "session": null, "lines": [], "errors": [], "partial": false }));
    let (_, s) = service(run_io().with_desk("ccm:run-sessions", json!([session("s5", "c1", None, "running", 3)])));
    let out = ask(&s, WorkspaceAction::RunLog, json!({ "from": "p1", "cwd": ROOT, "lines": 5 }));
    assert_eq!(out["partial"], true);
    assert_eq!(out["cursor"], "s5.0.0");
}

#[test]
fn ended_runs_beyond_twenty_are_dropped_with_their_output() {
    let mut cache = RunCache::default();
    for i in 0..25u64 {
        cache.put_session(json!({ "id": format!("s{i}"), "cwd": ROOT, "state": "stopped", "startedAt": i, "endedAt": i }));
    }
    assert_eq!(cache.sessions_for(ROOT).len(), 20);
    assert!(cache.session("s4").is_none());
    assert!(cache.session("s5").is_some());
}

#[test]
fn pane_actions_stay_offline_until_p5() {
    let (_, s) = service(run_io());
    for a in WorkspaceAction::ALL {
        let native = matches!(a, WorkspaceAction::OwnerNotify | WorkspaceAction::FileEditors | WorkspaceAction::RunApp | WorkspaceAction::RunStatus | WorkspaceAction::RunLog);
        let out = s.ask(*a, json!({ "from": "p1", "cwd": ROOT, "lines": 1, "action": "start", "text": "x", "level": "info" }), &Caller::Url, Duration::ZERO);
        assert_eq!(out != Asked::Offline, native, "{}", a.as_str());
    }
    assert!(s.ready());
    assert!(!s.focus_terminal("t", Duration::ZERO));
}

#[test]
fn dir_keys_match_the_page() {
    assert_eq!(run::dir_key("/W/App/"), "\\w\\app");
    assert!(run::in_root("/w/app/sub", "/w/app"));
    assert!(!run::in_root("/w/apple", "/w/app"));
}

#[test]
fn file_editors_reads_git_of_the_caller_and_running_agent_panes() {
    let panes = json!({
        "panes": [
            { "key": "a", "preset": "claude", "cwd": "/w/app", "sessionId": "pty-a", "terminalId": "t1" },
            { "key": "b", "preset": "codex", "cwd": "/w/app-wt", "sessionId": "pty-b", "terminalId": "t2" },
            { "key": "c", "preset": "shell", "cwd": "/w/app", "sessionId": "pty-c" }
        ],
        "tabs": [{ "key": "tab1", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "a" }, "b": { "dir": "row", "ratio": 0.5, "a": { "pane": "b" }, "b": { "pane": "c" } } }, "focus": "a" }],
        "active": "a"
    });
    let t2 = TermInfo { alias: Some("reviewer".into()), status: "working".into(), last_activity_at: Some("2026-12-16T01:00:00.000Z".into()), ..TermInfo::default() };
    let io = FakeIo::new()
        .with_pref("ccm.workspace.panes", &panes.to_string())
        .with_terminal("t2", None, t2)
        .with_desk_for("ccm:overlap-files", "/w/app", json!({ "ok": true, "root": "/w/app", "common": "/w/app/.git", "branch": "main", "files": ["lib/a.dart"] }))
        .with_desk_for("ccm:overlap-files", "/w/app-wt", json!({ "ok": true, "root": "/w/app-wt", "common": "/w/app/.git", "branch": "feat", "files": ["lib/a.dart", "lib/b.dart"] }));
    let (io, s) = service(io);
    let out = ask(&s, WorkspaceAction::FileEditors, json!({ "from": "pty-a", "cwd": "/w/app", "path": "/w/app/lib/a.dart" }));
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["repo"], true, "{out}");
    let eds = out["editors"].as_array().unwrap();
    assert_eq!(eds.len(), 1, "{out}");
    assert_eq!((eds[0]["name"].as_str(), eds[0]["agent"].as_str(), eds[0]["branch"].as_str(), eds[0]["sameCheckout"].as_bool()), (Some("reviewer"), Some("codex"), Some("feat"), Some(false)));
    assert_eq!(io.calls_to("ccm:overlap-files").len(), 2);
    let parsed = core_desk::mcp::parse_page::parse_mcp_page_result(&out, "who_is_editing");
    assert_eq!(parsed["ok"], true, "{parsed}");
    assert_eq!(ask(&s, WorkspaceAction::FileEditors, json!({ "from": "nobody", "path": "/w/app/x" })), json!({ "ok": false, "error": "caller" }));
}
