use e2e_host::{check_upgrade, start, verify_sandbox, Adapter, AppInfo, BoxFuture, Config, RunningServer, SandboxError, SANDBOX_MARKER};
use e2e_proto::{Cmd, ErrorBody, Event};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{client_async, WebSocketStream};

const TOKEN: &str = "t0k3n-abcdef";

struct Fake;

impl Adapter for Fake {
    fn info(&self) -> AppInfo {
        AppInfo { app: "fake".into(), version: "0".into(), os: "test".into(), build: "debug".into() }
    }

    fn targets_agent_pane(&self, cmd: &Cmd) -> bool {
        matches!(cmd, Cmd::Type { id: Some(id), .. } if id.contains("agent"))
    }

    fn handle(&self, cmd: Cmd) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async move {
            match cmd {
                Cmd::Text { id } if id == "leak" => Ok(json!("use sk-abcdef123456789 now")),
                Cmd::Text { .. } => Ok(json!("plain")),
                Cmd::Type { .. } => Ok(json!({})),
                _ => Err(ErrorBody::unsupported("fake")),
            }
        })
    }
}

fn sandbox() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!("orrery-e2e-host-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(dir.join(SANDBOX_MARKER), "").expect("marker");
    dir
}

async fn boot(tweak: impl FnOnce(&mut Config)) -> (RunningServer, PathBuf) {
    let dir = sandbox();
    let mut cfg = Config::new(TOKEN, &dir);
    tweak(&mut cfg);
    (start(cfg, Arc::new(Fake)).await.expect("start"), dir)
}

type Ws = WebSocketStream<TcpStream>;

async fn connect(port: u16, protocol: &str, origin: Option<&str>) -> Result<Ws, String> {
    let stream = TcpStream::connect(("127.0.0.1", port)).await.map_err(|e| e.to_string())?;
    let mut req = format!("ws://127.0.0.1:{port}/e2e").into_client_request().map_err(|e| e.to_string())?;
    req.headers_mut().insert("sec-websocket-protocol", HeaderValue::from_str(protocol).map_err(|e| e.to_string())?);
    if let Some(o) = origin {
        req.headers_mut().insert("origin", HeaderValue::from_str(o).map_err(|e| e.to_string())?);
    }
    client_async(req, stream).await.map(|(ws, _)| ws).map_err(|e| e.to_string())
}

fn good() -> String {
    format!("orrery.e2e.{TOKEN}")
}

async fn call(ws: &mut Ws, frame: Value) -> Value {
    ws.send(Message::text(frame.to_string())).await.expect("send");
    loop {
        match ws.next().await.expect("open").expect("frame") {
            Message::Text(t) => {
                let v: Value = serde_json::from_str(t.as_str()).expect("json");
                if v.get("event").is_none() {
                    return v;
                }
            }
            _ => continue,
        }
    }
}

#[tokio::test]
async fn token_gate_accepts_good_and_rejects_bad() {
    let (srv, _d) = boot(|_| {}).await;
    assert!(connect(srv.port, "orrery.e2e.wrong", None).await.is_err());
    assert!(connect(srv.port, "orrery.e2e.", None).await.is_err());
    assert!(connect(srv.port, "other", None).await.is_err());
    let mut ws = connect(srv.port, &good(), None).await.expect("good token");
    let r = call(&mut ws, json!({"id":1,"cmd":"hello","args":{"client":"t","proto":1}})).await;
    assert_eq!(r["ok"], json!(true));
    assert_eq!(r["result"]["sandbox"], json!(true));
    assert_eq!(r["result"]["app"], json!("fake"));
    srv.stop().await;
}

#[tokio::test]
async fn origin_header_is_rejected() {
    let (srv, _d) = boot(|_| {}).await;
    assert!(connect(srv.port, &good(), Some("http://127.0.0.1:4317")).await.is_err());
    assert!(connect(srv.port, &good(), Some("http://evil.example")).await.is_err());
    srv.stop().await;
}

#[test]
fn upgrade_guard_rules() {
    let ok = |host: Option<&str>, origin: Option<&str>, path: &str| check_upgrade(path, host, origin, Some(&good()), TOKEN);
    assert!(ok(Some("127.0.0.1:5000"), None, "/e2e").is_ok());
    assert!(ok(Some("localhost:5000"), None, "/e2e").is_ok());
    assert_eq!(ok(Some("evil.example:5000"), None, "/e2e").unwrap_err().status, 403);
    assert_eq!(ok(Some("0.0.0.0:5000"), None, "/e2e").unwrap_err().status, 403);
    assert_eq!(ok(None, None, "/e2e").unwrap_err().status, 403);
    assert_eq!(ok(Some("127.0.0.1:5000"), Some("http://127.0.0.1:5000"), "/e2e").unwrap_err().status, 403);
    assert_eq!(ok(Some("127.0.0.1:5000"), None, "/other").unwrap_err().status, 404);
    let multi = format!("junk, {}", good());
    assert!(check_upgrade("/e2e", Some("127.0.0.1:1"), None, Some(&multi), TOKEN).is_ok());
    assert_eq!(check_upgrade("/e2e", Some("127.0.0.1:1"), None, None, TOKEN).unwrap_err().status, 401);
}

#[tokio::test]
async fn only_one_client_at_a_time() {
    let (srv, _d) = boot(|_| {}).await;
    let mut first = connect(srv.port, &good(), None).await.expect("first");
    let r = call(&mut first, json!({"id":1,"cmd":"text","args":{"id":"a"}})).await;
    assert_eq!(r["ok"], json!(true));
    assert!(connect(srv.port, &good(), None).await.is_err());
    drop(first);
    let mut again = None;
    for _ in 0..50 {
        if let Ok(ws) = connect(srv.port, &good(), None).await {
            again = Some(ws);
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(again.is_some(), "slot not released after disconnect");
    srv.stop().await;
}

#[test]
fn sandbox_rules() {
    let tmp = std::env::temp_dir();
    let dir = sandbox();
    assert_eq!(verify_sandbox(&dir, &tmp), Ok(()));
    std::fs::remove_file(dir.join(SANDBOX_MARKER)).expect("rm");
    assert_eq!(verify_sandbox(&dir, &tmp), Err(SandboxError::NoMarker));
    assert_eq!(verify_sandbox(&tmp, &tmp), Err(SandboxError::OutsideTemp));
    assert_eq!(verify_sandbox(&dir.join("missing"), &tmp), Err(SandboxError::NoDataDir));
    let other = sandbox();
    assert_eq!(verify_sandbox(&other, &dir), Err(SandboxError::OutsideTemp));
    let home = home();
    assert_eq!(verify_sandbox(&home, &tmp), Err(SandboxError::OutsideTemp));
}

#[tokio::test]
async fn start_refuses_unsandboxed_data_dir() {
    let dir = sandbox();
    std::fs::remove_file(dir.join(SANDBOX_MARKER)).expect("rm");
    let r = start(Config::new(TOKEN, &dir), Arc::new(Fake)).await;
    assert!(r.is_err());
    let mut cfg = Config::new(TOKEN, home());
    cfg.port = 0;
    assert!(start(cfg, Arc::new(Fake)).await.is_err());
}

#[tokio::test]
async fn secrets_are_masked_and_forbidden_inputs_refused() {
    let (srv, _d) = boot(|_| {}).await;
    let mut ws = connect(srv.port, &good(), None).await.expect("ws");
    let r = call(&mut ws, json!({"id":1,"cmd":"text","args":{"id":"leak"}})).await;
    assert_eq!(r["result"], json!("use [masked] now"));
    let r = call(&mut ws, json!({"id":2,"cmd":"type","args":{"text":"hi","id":"workspace.pane.agent-1"}})).await;
    assert_eq!(r["error"]["code"], json!("forbidden"));
    let r = call(&mut ws, json!({"id":3,"cmd":"type","args":{"text":"hi","id":"workspace.pane.shell-1"}})).await;
    assert_eq!(r["ok"], json!(true));
    let r = call(&mut ws, json!({"id":4,"cmd":"key","args":{"combo":"Ctrl+K","os":true}})).await;
    assert_eq!(r["error"]["code"], json!("forbidden"));
    let r = call(&mut ws, json!({"id":5,"cmd":"click","args":{}})).await;
    assert_eq!(r["error"]["code"], json!("bad_args"));
    let r = call(&mut ws, json!({"id":6,"cmd":"bogus"})).await;
    assert_eq!(r["error"]["code"], json!("unsupported"));
    srv.stop().await;
}

#[tokio::test]
async fn approval_flags_open_the_gates() {
    let (srv, _d) = boot(|c| {
        c.allow_agent_input = true;
        c.allow_os_input = true;
    })
    .await;
    let mut ws = connect(srv.port, &good(), None).await.expect("ws");
    let r = call(&mut ws, json!({"id":1,"cmd":"type","args":{"text":"hi","id":"workspace.pane.agent-1"}})).await;
    assert_eq!(r["ok"], json!(true));
    let r = call(&mut ws, json!({"id":2,"cmd":"key","args":{"combo":"Ctrl+K","os":true}})).await;
    assert_eq!(r["error"]["code"], json!("unsupported"));
    srv.stop().await;
}

#[tokio::test]
async fn events_reach_the_connected_client() {
    let (srv, _d) = boot(|_| {}).await;
    let mut ws = connect(srv.port, &good(), None).await.expect("ws");
    let r = call(&mut ws, json!({"id":1,"cmd":"text","args":{"id":"a"}})).await;
    assert_eq!(r["ok"], json!(true));
    srv.emit(Event { event: "frame".into(), seq: 7, t: 9 });
    let got = loop {
        if let Message::Text(t) = ws.next().await.expect("open").expect("frame") {
            break serde_json::from_str::<Value>(t.as_str()).expect("json");
        }
    };
    assert_eq!(got, json!({"event":"frame","seq":7,"t":9}));
    srv.stop().await;
}

fn home() -> PathBuf {
    let key = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(key).map(PathBuf::from).expect("home dir")
}
