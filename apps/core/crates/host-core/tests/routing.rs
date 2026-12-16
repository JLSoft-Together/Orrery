use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use core_desk::mcp::pane_host::tool_action;
use core_desk::mcp::parse_page::parse_mcp_page_result;
use host_core::desk_wire::{boot, env_for, wire, EmitHook, HostCall};
use host_core::testing::{FakeEffects, FakeUi, FakeWorkspace};
use host_core::workspace::actions::{row_of, ACTIONS};
use host_core::workspace::service::fake::FakeIo;
use host_core::workspace::service::route::native_actions;
use host_core::workspace::service::{TermInfo, WorkspaceService};
use host_core::workspace::routed::{route, PHASE};
use host_core::workspace::{Phase, Route, RoutedWorkspace};
use host_core::{Asked, Caller, HostConfig, HostCore, ShellKind, WorkspaceAction, WorkspaceHost};
use serde_json::{json, Value};

const P4_NATIVE: [&str; 5] = ["owner.notify", "file.editors", "run.app", "run.status", "run.log"];

#[test]
fn workspace_routing_matrix() {
    for phase in Phase::ALL {
        for a in WorkspaceAction::ALL {
            let want = match phase {
                Phase::P3 => Route::Page,
                Phase::P4 if P4_NATIVE.contains(&a.as_str()) => Route::Native,
                Phase::P4 => Route::Page,
                _ => Route::Native,
            };
            assert_eq!(route(phase, *a), want, "{phase:?} {}", a.as_str());
            assert_eq!(route(phase, *a) == Route::Native, phase >= row_of(*a).native_from);
        }
    }
    assert_eq!(PHASE, Phase::P4);
    assert_eq!(native_actions(Phase::P3).len(), 0);
    assert_eq!(native_actions(Phase::P4).len(), 5);
    assert_eq!(native_actions(Phase::P5).len(), WorkspaceAction::ALL.len());
}

#[test]
fn every_mcp_workspace_tool_has_a_row_and_p4_rows_are_mcp_tools() {
    let tools = ["notify_owner", "open_in_workspace", "who_is_editing", "hand_back", "list_sessions", "send_to_session", "close_session", "run_app", "run_status", "run_log"];
    for t in tools {
        let a = WorkspaceAction::parse(tool_action(t).unwrap()).unwrap();
        assert!(row_of(a).sources.contains(&host_core::workspace::actions::Source::Mcp), "{t}");
    }
    assert!(ACTIONS.iter().filter(|r| r.native_from == Phase::P4).all(|r| tools.iter().any(|t| tool_action(t) == Some(r.action.as_str()))));
}

fn seeded(seed: &Value) -> Arc<FakeIo> {
    let mut io = FakeIo::new().with_now(seed["now"].as_u64().unwrap_or(0));
    for (from, p) in seed["panes"].as_object().unwrap() {
        io = io.with_pane(from, p["cwd"].as_str().unwrap(), p["pid"].as_u64().unwrap_or(0) as u32);
    }
    for (id, t) in seed["terminals"].as_object().unwrap() {
        io = io.with_terminal(id, t["pid"].as_u64().map(|p| p as u32), TermInfo::from_json(t));
    }
    for (k, v) in seed["prefs"].as_object().unwrap() {
        io = io.with_pref(k, v.as_str().unwrap());
    }
    for (k, v) in seed["desk"].as_object().unwrap() {
        io = io.with_desk(k, v.clone());
    }
    Arc::new(io)
}

#[test]
fn golden_replies_of_the_p4_actions() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/workspace_reply.json")).unwrap();
    let golden: Value = serde_json::from_str(&text).unwrap();
    let cases = golden["cases"].as_array().unwrap();
    assert!(cases.len() >= 8);
    let mut seen = std::collections::BTreeSet::new();
    for case in cases {
        let io = seeded(&golden["seed"]);
        let service = WorkspaceService::new(io).with_run_wait(Duration::from_secs(2));
        for ev in golden["seed"]["events"].as_array().unwrap() {
            service.on_run_event(ev);
        }
        let action = WorkspaceAction::parse(case["action"].as_str().unwrap()).unwrap();
        seen.insert(action.as_str());
        let Asked::Reply(got) = service.ask(action, case["args"].clone(), &Caller::Mcp { pane: "p1".into() }, Duration::from_secs(8)) else { panic!("{} offline", case["name"]) };
        assert_eq!(got, case["reply"], "{}", case["name"]);
        let tool = case["tool"].as_str().unwrap();
        assert_eq!(parse_mcp_page_result(&got, tool), parse_mcp_page_result(&case["reply"], tool), "{}", case["name"]);
        assert_ne!(parse_mcp_page_result(&got, tool)["error"], "unavailable", "{}", case["name"]);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), {
        let mut v = P4_NATIVE.to_vec();
        v.sort();
        v
    });
}

#[test]
fn golden_replies_of_pane_actions_stay_with_the_page_in_p4() {
    let page = Arc::new(FakeWorkspace::new().online());
    for a in WorkspaceAction::ALL {
        page.replies.lock().unwrap().push((*a, json!({ "page": a.as_str() })));
    }
    let source = page.clone();
    let service = Arc::new(WorkspaceService::new(Arc::new(FakeIo::new())));
    let routed = RoutedWorkspace::new(Phase::P4, Box::new(move || Some(source.clone() as Arc<dyn WorkspaceHost>)), service);
    for a in WorkspaceAction::ALL {
        let got = routed.ask(*a, json!({ "from": "nobody", "cwd": "/w" }), &Caller::Phone, Duration::ZERO);
        if P4_NATIVE.contains(&a.as_str()) {
            assert!(matches!(&got, Asked::Reply(v) if v.get("page").is_none()), "{} {got:?}", a.as_str());
        } else {
            assert_eq!(got, Asked::Reply(json!({ "page": a.as_str() })), "{}", a.as_str());
        }
    }
    assert_eq!(page.calls().len(), WorkspaceAction::ALL.len() - P4_NATIVE.len());
}

fn data_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("routing-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("work")).unwrap();
    dir
}

fn prepare(dir: &Path) -> Arc<HostCore> {
    let data = dir.to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    HostCore::prepare(HostConfig {
        version: "9.9.9".into(),
        serve: core_serve::config::ServeConfig::from_vars(&get, true).unwrap(),
        data_dir: dir.to_path_buf(),
        core_bin: dir.join("orrery-core"),
        port: 0,
        app_key: "k".into(),
    })
    .unwrap()
}

fn tool(port: u16, token: &str, id: u64, name: &str, args: Value) -> Value {
    let body = json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } }).to_string();
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let req = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let v: Value = serde_json::from_str(out.split("\r\n\r\n").nth(1).unwrap_or("")).unwrap();
    v["result"].clone()
}

#[test]
fn headless_native_mcp_answers_run_and_notes_without_a_page() {
    let dir = data_dir("native");
    let core = prepare(&dir);
    let ui = Arc::new(FakeUi::new());
    core.attach(ui, ShellKind::Native(Arc::new(FakeEffects::new())));
    assert!(core.page().is_none());
    let desk = boot(&env_for(&dir, "9.9.9"));
    let weak = Arc::downgrade(&core);
    let host: HostCall = Arc::new(move |caller, method, params| match weak.upgrade() {
        Some(core) => host_core::hosts::call(&core, caller, method, params).unwrap_or_else(|| Err(format!("no host for {method}"))),
        None => Err("stopped".into()),
    });
    let on_emit: EmitHook = Arc::new(|_, _| {});
    wire(&core, desk, host, on_emit);
    core.start_mcp();
    let link = core.mcp_link().expect("mcp server");
    let cwd = std::fs::canonicalize(dir.join("work")).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_owned();
    let token = link.reg.add("p1", "claude", &cwd, None, None);
    link.reg.spawned("p1", std::process::id());
    let port = link.port;

    let note = tool(port, &token, 1, "notify_owner", json!({ "text": "headless note", "level": "info" }));
    assert_eq!(note["structuredContent"]["ok"], true, "{note}");
    assert_eq!(note["structuredContent"]["name"], "work", "{note}");
    let log = tool(port, &token, 2, "run_log", json!({}));
    assert_eq!(log["structuredContent"]["ok"], true, "{log}");
    assert_eq!(log["structuredContent"]["session"], Value::Null, "{log}");
    let open = tool(port, &token, 3, "open_session", json!({ "agent": "codex", "prompt": "go" }));
    assert_eq!(open["structuredContent"]["ok"], true, "{open}");

    core.emit("ccm:run-event", json!({ "type": "session", "session": { "id": "r1", "configId": "c1", "configName": "App", "type": "custom", "cwd": cwd, "state": "running", "startedAt": 1 } }));
    core.emit("ccm:run-event", json!({ "type": "log", "sessionId": "r1", "lines": [{ "stream": "app", "text": "hello" }] }));
    let log = tool(port, &token, 4, "run_log", json!({ "lines": 5 }));
    assert_eq!(log["structuredContent"]["lines"][0]["text"], "hello", "{log}");

    core.shutdown();
    assert_eq!(Arc::strong_count(&core), 1);
    drop(core);
    let _ = std::fs::remove_dir_all(dir);
}

fn boot_native(tag: &str) -> (Arc<HostCore>, u16, String, String, PathBuf) {
    let dir = data_dir(tag);
    let core = prepare(&dir);
    core.attach(Arc::new(FakeUi::new()), ShellKind::Native(Arc::new(FakeEffects::new())));
    let desk = boot(&env_for(&dir, "9.9.9"));
    let weak = Arc::downgrade(&core);
    let host: HostCall = Arc::new(move |caller, method, params| match weak.upgrade() {
        Some(core) => host_core::hosts::call(&core, caller, method, params).unwrap_or_else(|| Err(format!("no host for {method}"))),
        None => Err("stopped".into()),
    });
    let on_emit: EmitHook = Arc::new(|_, _| {});
    wire(&core, desk, host, on_emit);
    core.start_mcp();
    let link = core.mcp_link().expect("mcp server");
    let cwd = std::fs::canonicalize(dir.join("work")).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_owned();
    let token = link.reg.add("p1", "claude", &cwd, None, None);
    link.reg.spawned("p1", std::process::id());
    let port = link.port;
    (core, port, token, cwd, dir)
}

const MCP_ACTION_TOOLS: [&str; 10] = ["list_sessions", "send_to_session", "close_session", "hand_back", "open_in_workspace", "who_is_editing", "notify_owner", "run_app", "run_status", "run_log"];

#[test]
fn native_shell_answers_every_workspace_mcp_tool_from_the_service() {
    let (core, port, token, cwd, dir) = boot_native("tools");
    assert!(core.page().is_none());
    let mut id = 0;
    let mut call = |name: &str, args: Value| {
        id += 1;
        tool(port, &token, id, name, args)
    };
    let open = call("open_session", json!({ "agent": "codex" }));
    assert_eq!(open["structuredContent"]["ok"], true, "{open}");
    let list = call("list_sessions", json!({}));
    assert_eq!(list["structuredContent"], json!({ "ok": false, "error": "caller" }), "{list}");
    let sent = call("send_to_session", json!({ "session": "no-such-session", "text": "x" }));
    assert_eq!(sent["structuredContent"]["error"], "caller", "{sent}");
    let closed = call("close_session", json!({ "session": "no-such-session" }));
    assert_eq!(closed["structuredContent"]["error"], "caller", "{closed}");
    let file = format!("{cwd}/a.txt");
    std::fs::write(&file, "x").unwrap();
    let shown = call("open_in_workspace", json!({ "path": file }));
    assert_eq!(shown["structuredContent"]["error"], "caller", "{shown}");
    let editors = call("who_is_editing", json!({ "path": file }));
    assert_eq!(editors["structuredContent"]["ok"], true, "{editors}");
    let note = call("notify_owner", json!({ "text": "n", "level": "info" }));
    assert_eq!(note["structuredContent"]["ok"], true, "{note}");
    let status = call("run_status", json!({}));
    assert_eq!(status["structuredContent"]["ok"], true, "{status}");
    let log = call("run_log", json!({}));
    assert_eq!(log["structuredContent"]["ok"], true, "{log}");
    let app = call("run_app", json!({}));
    assert!(app["structuredContent"].is_object(), "{app}");
    for t in MCP_ACTION_TOOLS {
        let action = WorkspaceAction::parse(tool_action(t).unwrap()).unwrap();
        assert_eq!(route(Phase::P5, action), Route::Native, "{t}");
    }
    core.shutdown();
    drop(core);
    let _ = std::fs::remove_dir_all(dir);
}
