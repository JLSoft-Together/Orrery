use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;

use host_core::desk_wire::{boot, env_for, wire, EmitHook, HostCall};
use host_core::testing::{lock, FakeEffects, FakeUi, FakeWorkspace};
use host_core::{Caller, HostConfig, HostCore, ShellKind, WorkspaceAction};
use serde_json::{json, Value};

fn data_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("headless-{tag}-{}", std::process::id()));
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

fn wire_desk(core: &Arc<HostCore>, dir: &Path) {
    let desk = boot(&env_for(dir, "9.9.9"));
    let weak = Arc::downgrade(core);
    let host: HostCall = Arc::new(move |caller, method, params| match weak.upgrade() {
        Some(core) => host_core::hosts::call(&core, caller, method, params).unwrap_or_else(|| Err(format!("no host for {method}"))),
        None => Err("stopped".into()),
    });
    let on_emit: EmitHook = Arc::new(|_, _| {});
    wire(core, desk, host, on_emit);
    core.start_mcp();
}

fn pane_token(core: &Arc<HostCore>, dir: &Path) -> (u16, String) {
    let link = core.mcp_link().expect("mcp server");
    let cwd = std::fs::canonicalize(dir.join("work")).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_owned();
    let token = link.reg.add("p1", "claude", &cwd, None, None);
    link.reg.spawned("p1", std::process::id());
    (link.port, token)
}

fn rpc(port: u16, token: &str, id: u64, method: &str, params: Value) -> Value {
    let body = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string();
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let req = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert_eq!(&out[9..12], "200", "{out}");
    serde_json::from_str(out.split("\r\n\r\n").nth(1).unwrap_or("")).unwrap()
}

fn tool(port: u16, token: &str, id: u64, name: &str, args: Value) -> Value {
    let v = rpc(port, token, id, "tools/call", json!({ "name": name, "arguments": args }));
    assert!(v.get("error").is_none(), "{name}: {v}");
    v["result"].clone()
}

fn only_emits(ui: &FakeUi) {
    assert!(lock(&ui.confirms).is_empty());
    assert!(lock(&ui.picks).is_empty());
    assert!(lock(&ui.saves).is_empty());
    assert!(lock(&ui.notices).is_empty());
    assert!(lock(&ui.withdrawn).is_empty());
    assert!(lock(&ui.badges).is_empty());
    assert!(lock(&ui.attentions).is_empty());
    assert!(lock(&ui.urls).is_empty());
    assert!(lock(&ui.opened).is_empty());
    assert!(lock(&ui.revealed).is_empty());
    assert!(lock(&ui.captures).is_empty());
    assert!(lock(&ui.quits).is_empty());
    assert!(lock(&ui.clipboard_images).is_empty());
    assert!(lock(&ui.backgrounds).is_empty());
    assert_eq!(ui.shown.load(Ordering::SeqCst), 0);
    assert_eq!(ui.tray_refreshes.load(Ordering::SeqCst), 0);
}

#[test]
fn mcp_answers_without_tauri_or_a_page() {
    let dir = data_dir("page");
    let core = prepare(&dir);
    let ui = Arc::new(FakeUi::new());
    let sessions = json!({ "ok": true, "sessions": [{ "sessionId": "p2", "name": "api", "agent": "codex", "status": "idle" }] });
    let workspace = Arc::new(FakeWorkspace::new().reply(WorkspaceAction::SessionList, sessions));
    core.attach(ui.clone(), ShellKind::Page(workspace.clone()));
    wire_desk(&core, &dir);
    let (port, token) = pane_token(&core, &dir);

    let tools = rpc(port, &token, 1, "tools/list", json!({}));
    let names: Vec<&str> = tools["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    for want in ["open_session", "list_sessions", "list_servers", "todo_add", "todo_list", "disk_usage", "telegram_notify", "preview_layout"] {
        assert!(names.contains(&want), "{want} in {names:?}");
    }

    let servers = tool(port, &token, 2, "list_servers", json!({}));
    assert_ne!(servers["structuredContent"]["error"], "unavailable", "{servers}");
    assert!(servers["content"][0]["text"].as_str().is_some_and(|t| !t.is_empty()), "{servers}");

    let added = tool(port, &token, 3, "todo_add", json!({ "text": "headless item" }));
    assert_eq!(added["structuredContent"]["ok"], true, "{added}");
    let id = added["structuredContent"]["item"]["id"].as_str().unwrap().to_owned();
    let listed = tool(port, &token, 4, "todo_list", json!({}));
    let text = listed["content"][0]["text"].as_str().unwrap_or("");
    assert!(text.contains(&format!("{id} (agent) headless item")), "{listed}");

    let list = tool(port, &token, 5, "list_sessions", json!({}));
    assert_eq!(list["structuredContent"]["sessions"][0]["sessionId"], "p2", "{list}");
    let call = workspace.calls().into_iter().find(|c| c.action == WorkspaceAction::SessionList).expect("session.list asked");
    assert_eq!(call.caller, Caller::Mcp { pane: "p1".into() });

    let open = tool(port, &token, 6, "open_session", json!({ "agent": "codex", "prompt": "go" }));
    assert_eq!(open["structuredContent"]["error"], "unavailable", "{open}");
    assert_eq!(open["isError"], true);

    only_emits(&ui);
    core.shutdown();
    drop(workspace);
    assert_eq!(Arc::strong_count(&core), 1);
    drop(core);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_native_shell_answers_from_the_service_without_a_page() {
    let dir = data_dir("native");
    let core = prepare(&dir);
    let ui = Arc::new(FakeUi::new());
    let effects = Arc::new(FakeEffects::new());
    core.attach(ui.clone(), ShellKind::Native(effects));
    assert!(core.workspace().ready());
    wire_desk(&core, &dir);
    let (port, token) = pane_token(&core, &dir);

    let open = tool(port, &token, 1, "open_session", json!({ "agent": "codex", "prompt": "go" }));
    assert_eq!(open["structuredContent"]["ok"], true, "{open}");
    let list = tool(port, &token, 2, "list_sessions", json!({}));
    assert_eq!(list["structuredContent"]["error"], "caller", "{list}");

    only_emits(&ui);
    core.shutdown();
    assert_eq!(Arc::strong_count(&core), 1);
    drop(core);
    let _ = std::fs::remove_dir_all(dir);
}
