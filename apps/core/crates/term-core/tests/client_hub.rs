use std::sync::Arc;
use std::time::Duration;

use core_pty::control::{CoreToMain, MainToCore, Resolved};
use core_pty::hub::{Control, Event, Hub};
use core_pty::ws::{self, Auth};
use serde_json::json;
use term_core::client::{request, REPLACED_CLOSE};
use term_core::{AttachMode, ClientEvent, Endpoint, Launch, PtyClient, SpawnSpec, NATIVE_ORIGIN};
use tokio::net::TcpListener;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

const TOKEN: &str = "t0ken";
const STEP: Duration = Duration::from_secs(20);

struct Replies(UnboundedSender<Event>);

fn script(preset: &str) -> (String, Vec<String>) {
    #[cfg(unix)]
    let sh = |c: &str| ("/bin/sh".to_owned(), vec!["-c".to_owned(), c.to_owned()]);
    #[cfg(windows)]
    let sh = |c: &str| ("cmd.exe".to_owned(), vec!["/d".to_owned(), "/c".to_owned(), c.to_owned()]);
    #[cfg(unix)]
    let (quick, long) = ("exit 7", "sleep 30");
    #[cfg(windows)]
    let (quick, long) = ("exit 7", "ping -n 30 127.0.0.1 >nul");
    sh(if preset == "quick" { quick } else { long })
}

impl Control for Replies {
    fn send(&self, msg: CoreToMain) {
        let CoreToMain::Resolve { rid, msg } = msg else {
            return;
        };
        let preset = msg["preset"].as_str().unwrap_or("shell");
        let id = msg["name"].as_str().unwrap_or("T0").to_owned();
        let (file, args) = script(preset);
        let cwd = std::env::temp_dir().to_string_lossy().into_owned();
        let env: Vec<(String, String)> = std::env::vars().collect();
        let resolved = Resolved { rid, id, file, args, env, cwd, agent_session: None, si: None, account_missing: false };
        let _ = self.0.send(Event::Control(Some(MainToCore::Resolved(resolved))));
    }
}

struct Server {
    endpoint: Endpoint,
    events: UnboundedSender<Event>,
}

async fn serve() -> Server {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let (ev_tx, mut ev_rx) = unbounded_channel::<Event>();
    let auth = Arc::new(Auth::new(TOKEN.into(), vec![NATIVE_ORIGIN.into()]));
    let mut hub = Hub::new(Replies(ev_tx.clone()), ev_tx.clone());
    let accept_tx = ev_tx.clone();
    tokio::spawn(async move {
        let mut conn = 1u64;
        loop {
            tokio::select! {
                accepted = listener.accept() => {
                    let Ok((stream, _)) = accepted else { return };
                    tokio::spawn(ws::serve(stream, conn, auth.clone(), accept_tx.clone()));
                    conn += 1;
                }
                ev = ev_rx.recv() => match ev {
                    Some(ev) => hub.handle(ev),
                    None => return,
                },
            }
        }
    });
    Server { endpoint: Endpoint { url: format!("ws://127.0.0.1:{port}/pty"), protocol: format!("ccm.pty.{TOKEN}") }, events: ev_tx }
}

impl Server {
    fn open(&self, launch: Launch, cols: u16, rows: u16) -> (PtyClient, UnboundedReceiver<ClientEvent>) {
        PtyClient::connect(&Handle::current(), self.endpoint.clone(), launch, cols, rows)
    }

    fn spawn(&self, preset: &str, name: &str) -> (PtyClient, UnboundedReceiver<ClientEvent>) {
        let spec = SpawnSpec { preset: preset.into(), name: Some(name.into()), ..SpawnSpec::default() };
        self.open(Launch::Spawn(Box::new(spec)), 80, 24)
    }

    fn attach(&self, id: &str, mode: AttachMode, cols: u16, rows: u16) -> (PtyClient, UnboundedReceiver<ClientEvent>) {
        self.open(Launch::Attach { id: id.into(), mode }, cols, rows)
    }
}

async fn next(rx: &mut UnboundedReceiver<ClientEvent>) -> Option<ClientEvent> {
    tokio::time::timeout(STEP, rx.recv()).await.expect("event within 20s")
}

async fn until(rx: &mut UnboundedReceiver<ClientEvent>, what: &str, mut hit: impl FnMut(&ClientEvent) -> bool) -> Vec<ClientEvent> {
    let mut seen = Vec::new();
    loop {
        let Some(ev) = next(rx).await else { panic!("stream ended before {what}: {seen:?}") };
        let done = hit(&ev);
        if !matches!(&ev, ClientEvent::Data(c) if c.len() > 64) {
            seen.push(ev);
        }
        if done {
            return seen;
        }
    }
}

async fn ready_id(rx: &mut UnboundedReceiver<ClientEvent>) -> String {
    let seen = until(rx, "ready", |e| matches!(e, ClientEvent::Ready { .. })).await;
    match seen.last() {
        Some(ClientEvent::Ready { id, .. }) => id.clone(),
        _ => unreachable!(),
    }
}

fn inject(server: &Server, key: u64, data: Vec<u8>) {
    let ev = core_pty::session::PtyEvent::Data(data);
    let _ = server.events.send(Event::Pty { key, ev, credit: None });
}

#[tokio::test]
async fn reattach_after_4001() {
    let server = serve().await;
    let (_client, mut rx) = server.spawn("shell", "A1");
    assert_eq!(ready_id(&mut rx).await, "A1");

    let chunk = vec![b'z'; 1024 * 1024];
    for _ in 0..24 {
        inject(&server, 1, chunk.clone());
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    inject(&server, 1, b"after-overflow".to_vec());

    let seen = until(&mut rx, "second ready", {
        let mut reattached = false;
        move |e| {
            reattached |= matches!(e, ClientEvent::Reattaching { .. });
            reattached && matches!(e, ClientEvent::Ready { .. })
        }
    })
    .await;
    assert!(!seen.iter().any(|e| matches!(e, ClientEvent::Disconnected { .. })), "4001 must not surface as a disconnect");
    let at = seen.iter().position(|e| matches!(e, ClientEvent::Reattaching { attempt: 1 })).expect("reattaching 1");
    match &seen[at + 1] {
        ClientEvent::Data(c) => {
            assert_eq!(c.as_slice(), b"\x1bc", "ESC c goes in before the replay")
        }
        other => panic!("expected ESC c, got {other:?}"),
    }
    assert!(matches!(seen.last(), Some(ClientEvent::Ready { id, replay: true, .. }) if id == "A1"));

    inject(&server, 1, b"marker-after".to_vec());
    let tail = until(&mut rx, "marker", {
        let mut acc: Vec<u8> = Vec::new();
        move |e| {
            if let ClientEvent::Data(c) = e {
                acc.extend_from_slice(c.as_slice());
            }
            acc.windows(12).any(|w| w == b"marker-after")
        }
    })
    .await;
    assert!(!tail.is_empty());
}

#[tokio::test]
async fn close_4000_ends_session() {
    let server = serve().await;
    let (first, mut rx1) = server.spawn("shell", "B1");
    assert_eq!(ready_id(&mut rx1).await, "B1");

    let (_second, mut rx2) = server.attach("B1", AttachMode::Own, 100, 30);
    assert_eq!(ready_id(&mut rx2).await, "B1");

    let seen = until(&mut rx1, "disconnect", |e| matches!(e, ClientEvent::Disconnected { .. })).await;
    assert!(matches!(seen.last(), Some(ClientEvent::Disconnected { code: Some(REPLACED_CLOSE) })));
    assert!(!seen.iter().any(|e| matches!(e, ClientEvent::Reattaching { .. })), "4000 never reattaches");
    assert!(next(&mut rx1).await.is_none(), "the stream ends after the disconnect");
    assert!(!first.input(b"x"), "a closed client refuses input");
    assert!(first.is_closed());
}

#[tokio::test]
async fn gone_session_reports_exit() {
    let server = serve().await;
    let (_client, mut rx) = server.spawn("quick", "C1");
    let seen = until(&mut rx, "exit", |e| matches!(e, ClientEvent::Exit { .. })).await;
    assert!(matches!(seen.last(), Some(ClientEvent::Exit { code: 7 })));

    let (_again, mut rx2) = server.attach("C1", AttachMode::Own, 80, 24);
    let seen = until(&mut rx2, "replayed exit", |e| matches!(e, ClientEvent::Exit { .. })).await;
    assert!(seen.iter().any(|e| matches!(e, ClientEvent::Ready { replay: true, .. })));
    assert!(matches!(seen.last(), Some(ClientEvent::Exit { code: 7 })));

    let (_missing, mut rx3) = server.attach("no-such-id", AttachMode::Own, 80, 24);
    assert!(matches!(next(&mut rx3).await, Some(ClientEvent::Gone)));
    assert!(next(&mut rx3).await.is_none(), "gone ends the client");
}

#[tokio::test]
async fn input_after_resized_by_other_claims_first() {
    let server = serve().await;
    let (owner, mut rx) = server.spawn("shell", "D1");
    assert_eq!(ready_id(&mut rx).await, "D1");
    let (viewer, mut vrx) = server.attach("D1", AttachMode::View, 50, 20);
    assert_eq!(ready_id(&mut vrx).await, "D1");

    viewer.resize(50, 20);
    viewer.claim();
    let seen = until(&mut rx, "resized", |e| matches!(e, ClientEvent::Resized { .. })).await;
    assert!(matches!(seen.last(), Some(ClientEvent::Resized { cols: 50, rows: 20 })));
    assert!(owner.resized_by_other());

    assert!(owner.input(b"x"));
    assert!(!owner.resized_by_other());
    let seen = until(&mut vrx, "resized back", |e| matches!(e, ClientEvent::Resized { cols: 80, rows: 24 })).await;
    assert!(!seen.is_empty());
}

#[tokio::test]
async fn short_requests_and_kill_use_their_own_socket() {
    let server = serve().await;
    let (_client, mut rx) = server.spawn("shell", "E1");
    assert_eq!(ready_id(&mut rx).await, "E1");
    let reply = request(&server.endpoint, json!({ "t": "owners", "pids": [1] }), Duration::from_secs(10)).await.expect("owners reply");
    assert_eq!(reply["t"], "owners");
    assert!(term_core::client::kill_by_id(&server.endpoint, "E1").await);
    let seen = until(&mut rx, "exit after kill", |e| matches!(e, ClientEvent::Exit { .. })).await;
    assert!(!seen.is_empty());
    let bad = Endpoint { url: server.endpoint.url.clone(), protocol: "ccm.pty.wrong".into() };
    assert!(request(&bad, json!({ "t": "owners", "pids": [] }), Duration::from_secs(5)).await.is_none());
}
