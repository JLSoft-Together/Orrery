#![cfg(feature = "e2e")]

use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::e2e::bridge::Work;
use orrery_win::e2e::exec::{Ctx, run_sync};
use orrery_win::e2e::seed;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_peers;
use orrery_win::vm::model::VmModel;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::net::TcpStream;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tungstenite::client::IntoClientRequest;
use tungstenite::{Message, WebSocket};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn connect(port: u16, token: &str) -> Result<WebSocket<TcpStream>, String> {
    let stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let mut req = format!("ws://127.0.0.1:{port}/e2e").into_client_request().map_err(|e| e.to_string())?;
    req.headers_mut().insert("Sec-WebSocket-Protocol", format!("orrery.e2e.{token}").parse().map_err(|_| "header".to_owned())?);
    tungstenite::client(req, stream).map(|(ws, _)| ws).map_err(|e| e.to_string())
}

fn call(ws: &mut WebSocket<TcpStream>, id: u64, cmd: &str, args: Value) -> Value {
    ws.send(Message::text(json!({"id": id, "cmd": cmd, "args": args}).to_string())).unwrap();
    loop {
        match ws.read().unwrap() {
            Message::Text(t) => {
                let v: Value = serde_json::from_str(t.as_str()).unwrap();
                if v.get("id").and_then(Value::as_u64) == Some(id) {
                    return v;
                }
            }
            Message::Close(_) => panic!("closed"),
            _ => {}
        }
    }
}

fn script(port: u16, done: mpsc::Sender<Result<(), String>>) {
    let run = || -> Result<(), String> {
        let bad = connect(port, "wrong-token-wrong-token-0000");
        if bad.is_ok() {
            return Err("bad token accepted".into());
        }
        let mut ws = connect(port, TOKEN)?;
        let second = connect(port, TOKEN);
        if second.is_ok_and(|mut s| s.read().is_ok_and(|m| !m.is_close())) {
            return Err("second client accepted".into());
        }
        let hello = call(&mut ws, 1, "hello", json!({"client": "t", "proto": 1}));
        if hello["result"]["sandbox"] != true || hello["result"]["app"] != "orrery-win" {
            return Err(format!("hello {hello}"));
        }
        let counts = call(&mut ws, 2, "vm", json!({"slice": "counts"}));
        if counts["ok"] != true || counts["result"]["terminals"].as_u64().unwrap_or(0) == 0 {
            return Err(format!("vm {counts}"));
        }
        let menu = call(&mut ws, 3, "menu", json!({"path": ["File"]}));
        if menu["error"]["code"] != "unsupported" {
            return Err(format!("menu {menu}"));
        }
        let os_key = call(&mut ws, 4, "key", json!({"combo": "a", "os": true}));
        if os_key["error"]["code"] != "forbidden" {
            return Err(format!("os key {os_key}"));
        }
        let metrics = call(&mut ws, 5, "metrics", json!({}));
        if metrics["result"]["rssPrivate"].as_u64().unwrap_or(0) == 0 {
            return Err(format!("metrics {metrics}"));
        }
        let nf = call(&mut ws, 6, "find", json!({"id": "kit.button.zzz"}));
        if nf["error"]["code"] != "not_found" {
            return Err(format!("find {nf}"));
        }
        let link = call(&mut ws, 8, "app", json!({"op": "open-link", "url": "orrery://session/m/1"}));
        if link["ok"] != true {
            return Err(format!("open-link {link}"));
        }
        let bad_link = call(&mut ws, 9, "app", json!({"op": "open-link", "url": "http://evil"}));
        if bad_link["error"]["code"] != "bad_args" {
            return Err(format!("bad open-link {bad_link}"));
        }
        let second = call(&mut ws, 10, "app", json!({"op": "second-instance", "args": ["orrery://session/m/2"]}));
        if second["result"]["exited"] != true || second["result"]["code"] != 0 {
            return Err(format!("second-instance {second}"));
        }
        let mcp = call(&mut ws, 11, "mcp", json!({"tool": "list_sessions", "args": {}}));
        if mcp["error"]["code"] != "unsupported" {
            return Err(format!("mcp {mcp}"));
        }
        let seeded = call(&mut ws, 12, "seed", json!({"fixture": "workspace", "args": {"waiting": true}}));
        let panes = seeded["result"]["panes"].as_array().map(Vec::len).unwrap_or(0);
        if seeded["ok"] != true || panes != 1 {
            return Err(format!("seed workspace {seeded}"));
        }
        let menu = call(&mut ws, 13, "seed", json!({"fixture": "workspace", "args": {"menu": "permission"}}));
        if menu["error"]["code"] != "unsupported" {
            return Err(format!("seed menu {menu}"));
        }
        let tg = call(&mut ws, 14, "seed", json!({"fixture": "telegram", "args": {"api": "http://127.0.0.1:1", "token": "t", "pairedChatId": 1}}));
        if tg["error"]["code"] != "unsupported" {
            return Err(format!("seed telegram {tg}"));
        }
        let phone = call(&mut ws, 15, "seed", json!({"fixture": "phone", "args": {"role": "view"}}));
        if phone["error"]["code"] != "unsupported" {
            return Err(format!("seed phone {phone}"));
        }
        let unknown = call(&mut ws, 7, "frobnicate", json!({}));
        if unknown["error"]["code"] != "unsupported" {
            return Err(format!("unknown {unknown}"));
        }
        Ok(())
    };
    let _ = done.send(run());
}

#[gpui::test]
fn websocket_bridge_roundtrip(cx: &mut TestAppContext) {
    let base = std::env::temp_dir().join(format!("orrery-e2e-ws-{}", std::process::id()));
    let data = base.join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join(".orrery-e2e-sandbox"), "orrery-e2e\n").unwrap();
    unsafe {
        std::env::set_var("CCM_DATA_DIR", &data);
        std::env::set_var("ORRERY_E2E_TOKEN", TOKEN);
        std::env::set_var("ORRERY_E2E_OUT", base.join("out"));
    }
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    vm.update(cx, |m, cx| m.set_machines(fixture_peers::peers(jiff::Timestamp::now()), fixture_peers::local_questions(), cx));
    let handle = cx.add_window(|window, cx| Root::new(vm, orrery_win::vm::services::Services::dev(true, true), window, cx));
    let vcx = VisualTestContext::from_window(handle.into(), cx);
    vcx.run_until_parked();
    let env = orrery_win::e2e::bridge::env_from(&|k| std::env::var(k).ok()).unwrap();
    let jobs = orrery_win::e2e::bridge::start_server(&env, data.clone()).unwrap();
    let ctx = Ctx { handle: handle.into(), out_dir: base.join("out"), allow_agent_input: false };

    let pump = |cx: &mut TestAppContext| {
        while let Ok(job) = jobs.try_recv() {
            let r = cx.update(|app| match job.work {
                Work::Cmd(cmd) => run_sync(cmd, &ctx, app),
                Work::SeedWorkspace(s) => seed::workspace(&ctx, s, app),
            });
            let _ = job.reply.try_send(r);
        }
    };
    let started = Instant::now();
    let port = loop {
        vcx.run_until_parked();
        if let Ok(text) = std::fs::read_to_string(data.join("e2e.json"))
            && let Some(p) = serde_json::from_str::<Value>(&text).ok().and_then(|v| v["port"].as_u64())
        {
            break p as u16;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "e2e.json not written");
        std::thread::sleep(Duration::from_millis(5));
    };
    let (tx, rx) = mpsc::channel();
    let worker = std::thread::spawn(move || script(port, tx));
    let result = loop {
        vcx.run_until_parked();
        pump(cx);
        if let Ok(r) = rx.try_recv() {
            break r;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "script timed out");
        std::thread::sleep(Duration::from_millis(2));
    };
    worker.join().unwrap();
    let _ = std::fs::remove_dir_all(&base);
    result.unwrap();
}
