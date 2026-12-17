mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use core_http::{Hooks, TapError};
use core_store::event::{IdOnly, MonitorEvent};
use futures_util::StreamExt;
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

async fn next_text(ws: &mut Ws) -> String {
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(5), ws.next()).await.expect("a message in time").expect("open").expect("no error");
        if let Message::Text(t) = msg {
            return t.as_str().to_owned();
        }
    }
}

type Log = Arc<Mutex<Vec<String>>>;

fn recorder() -> (impl Fn(Arc<str>) + Send + Sync + 'static, Log) {
    let got = Arc::new(Mutex::new(Vec::new()));
    let sink = got.clone();
    (move |m: Arc<str>| sink.lock().unwrap().push(m.to_string()), got)
}

#[tokio::test]
async fn the_tap_gets_the_snapshot_then_the_same_batches_as_a_ws_client_byte_for_byte() {
    let (server, store) = serve(dist_with_index("ok"), |_| {}, Hooks::default()).await;
    let mut ws = ws_connect(server.port(), &[]).await.unwrap();
    let ws_snapshot = next_text(&mut ws).await;
    let tap = server.tap();
    let (f, got) = recorder();
    let (snapshot, _guard) = tap.attach(f);
    assert_eq!(snapshot, ws_snapshot);
    assert_eq!(tap.snapshot(), ws_snapshot);
    store.with(|s| s.upsert_terminal(terminal("t1", "one")));
    let first = next_text(&mut ws).await;
    store.with(|s| s.upsert_terminal(terminal("t2", "two")));
    let second = next_text(&mut ws).await;
    wait_for(|| got.lock().unwrap().len() >= 2).await;
    assert_eq!(*got.lock().unwrap(), vec![first, second]);
    server.shutdown().await;
}

#[tokio::test]
async fn forbidden_types_are_denied_and_never_reach_the_dispatch() {
    let (hooks, seen) = collecting();
    let (server, _store) = serve(dist_with_index("ok"), |_| {}, hooks).await;
    let tap = server.tap();
    for kind in ["client.presence", "terminal.open", "terminal.focusWindow", "folder.pick", "favorite.open", "notify.update", "sensitive.update", "office.enable"] {
        let msg = json!({ "type": kind, "terminalId": "t", "dir": "d", "requestId": "r", "attentive": true, "app": "vscode", "mode": "new" });
        assert_eq!(tap.send(msg, |_| {}), Err(TapError::Denied), "{kind}");
    }
    assert_eq!(tap.send(json!({ "no": "type" }), |_| {}), Err(TapError::Invalid));
    assert_eq!(tap.send(json!({ "type": "terminal.alias" }), |_| {}), Err(TapError::Invalid));
    assert!(seen.lock().unwrap().is_empty());
    assert_eq!(tap.send(json!({ "type": "terminal.alias", "terminalId": "t1", "alias": "x" }), |_| {}), Ok(None));
    assert_eq!(seen.lock().unwrap().len(), 1);
    assert_eq!(tap.send(json!({ "type": "tool-spans.get" }), |_| {}), Ok(None));
    assert_eq!(seen.lock().unwrap().len(), 2);
    for msg in [json!({ "type": "timeline.get" }), json!({ "type": "heatmap.get" }), json!({ "type": "toolstats.get", "days": 7, "project": null })] {
        assert_eq!(tap.send(msg, |_| {}), Ok(None));
    }
    assert_eq!(seen.lock().unwrap().len(), 5);
    assert_eq!(tap.send(json!({ "type": "toolstats.get", "days": 3, "project": null }), |_| {}), Err(TapError::Invalid));
    server.shutdown().await;
}

#[tokio::test]
async fn a_direct_reply_goes_back_to_the_tap_that_asked_and_to_nobody_else() {
    let hooks = Hooks {
        on_client_message: Some(Arc::new(|m, ctx| {
            if m == core_http::ClientMessage::HistoryGet {
                ctx.reply(MonitorEvent::TerminalRemoved(IdOnly { id: "answer".into() }));
            }
        })),
        ..Hooks::default()
    };
    let (server, _store) = serve(dist_with_index("ok"), |_| {}, hooks).await;
    let mut ws = ws_connect(server.port(), &[]).await.unwrap();
    next_text(&mut ws).await;
    let tap = server.tap();
    let (batches, batch_got) = recorder();
    let _guard = tap.subscribe(batches);
    let (reply, reply_got) = recorder();
    assert_eq!(tap.send(json!({ "type": "history.get" }), reply), Ok(None));
    wait_for(|| reply_got.lock().unwrap().len() == 1).await;
    assert!(reply_got.lock().unwrap()[0].contains("answer"));
    assert!(batch_got.lock().unwrap().is_empty());
    assert!(tokio::time::timeout(Duration::from_millis(200), ws.next()).await.is_err());
    let snapshot = tap.send(json!({ "type": "resync" }), |_| {}).unwrap().unwrap();
    assert!(snapshot.contains("\"snapshot\""));
    server.shutdown().await;
}

#[tokio::test]
async fn dropping_the_guard_stops_batches_and_a_tap_does_not_count_as_a_client() {
    let (server, store) = serve(dist_with_index("ok"), |_| {}, Hooks::default()).await;
    let tap = server.tap();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let guard = tap.subscribe(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    store.with(|s| s.upsert_terminal(terminal("t1", "one")));
    wait_for(|| calls.load(Ordering::SeqCst) == 1).await;
    drop(guard);
    store.with(|s| s.upsert_terminal(terminal("t2", "two")));
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    server.shutdown().await;
}

#[tokio::test]
async fn a_panicking_subscriber_does_not_break_the_store_or_other_subscribers() {
    let (server, store) = serve(dist_with_index("ok"), |_| {}, Hooks::default()).await;
    let tap = server.tap();
    let _bad = tap.subscribe(|_| panic!("subscriber failure"));
    let (f, got) = recorder();
    let _good = tap.subscribe(f);
    store.with(|s| s.upsert_terminal(terminal("t1", "one")));
    wait_for(|| got.lock().unwrap().len() == 1).await;
    server.shutdown().await;
}

#[tokio::test]
async fn the_trusted_tap_is_handed_out_once_and_takes_every_client_message() {
    let (hooks, seen) = collecting();
    let (server, _store) = serve(dist_with_index("ok"), |_| {}, hooks).await;
    let trusted = server.take_trusted_tap().expect("first take");
    assert!(server.take_trusted_tap().is_none());
    for kind in ["terminal.focusWindow", "client.presence"] {
        let msg = json!({ "type": kind, "terminalId": "t", "attentive": true });
        assert_eq!(trusted.send(msg, |_| {}), Ok(None), "{kind}");
    }
    assert_eq!(seen.lock().unwrap().len(), 2);
    assert_eq!(trusted.send(json!({ "no": "type" }), |_| {}), Err(TapError::Invalid));
    assert_eq!(trusted.send(json!({ "type": "resync" }), |_| {}), Ok(Some(trusted.snapshot())));
    let filtered = trusted.filtered();
    assert_eq!(filtered.send(json!({ "type": "terminal.focusWindow", "terminalId": "t" }), |_| {}), Err(TapError::Denied));
    assert_eq!(filtered.send(json!({ "type": "client.presence", "attentive": true }), |_| {}), Err(TapError::Denied));
    assert_eq!(seen.lock().unwrap().len(), 2);
    let (f, _got) = recorder();
    let (snapshot, _guard) = trusted.attach(f);
    assert_eq!(snapshot, trusted.snapshot());
    server.shutdown().await;
}

#[tokio::test]
async fn a_typed_tap_gets_the_same_snapshot_and_batches_as_the_json_tap() {
    let (server, store) = serve(dist_with_index("ok"), |_| {}, Hooks::default()).await;
    let trusted = server.take_trusted_tap().expect("trusted");
    let (f, json_got) = recorder();
    let (json_snapshot, _json_guard) = trusted.attach(f);
    let typed_got: Arc<Mutex<Vec<Arc<core_store::ServerMessage>>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = typed_got.clone();
    let (snapshot, guard) = trusted.attach_typed(move |m| sink.lock().unwrap().push(m));
    assert_eq!(serde_json::to_string(&snapshot).unwrap(), json_snapshot);
    assert_eq!(serde_json::to_string(&trusted.snapshot_message()).unwrap(), trusted.snapshot());
    store.with(|s| s.upsert_terminal(terminal("t1", "one")));
    wait_for(|| !typed_got.lock().unwrap().is_empty() && !json_got.lock().unwrap().is_empty()).await;
    store.with(|s| s.upsert_terminal(terminal("t2", "two")));
    wait_for(|| typed_got.lock().unwrap().len() >= 2 && json_got.lock().unwrap().len() >= 2).await;
    let typed: Vec<String> = typed_got.lock().unwrap().iter().map(|m| serde_json::to_string(m.as_ref()).unwrap()).collect();
    assert_eq!(typed, *json_got.lock().unwrap());
    drop(guard);
    store.with(|s| s.upsert_terminal(terminal("t3", "three")));
    wait_for(|| json_got.lock().unwrap().len() >= 3).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(typed_got.lock().unwrap().len(), 2);
    server.shutdown().await;
}

#[test]
fn only_core_http_builds_a_trusted_tap() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut stack = vec![crates.clone(), crates.join("../../shell/src")];
    let mut hits = Vec::new();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    stack.push(p);
                }
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&p).unwrap_or_default();
                if text.contains("TrustedTap::new(") || text.contains("TrustedTap {") {
                    hits.push(p.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    hits.sort();
    assert!(hits.iter().all(|h| ["core-http/src/tap.rs", "core-http/src/server.rs", "core-http/tests/tap.rs"].iter().any(|ok| h.ends_with(ok))), "{hits:?}");
    let tap_rs = std::fs::read_to_string(crates.join("core-http/src/tap.rs")).unwrap().replace("\r\n", "\n");
    assert!(tap_rs.contains("pub(crate) fn new(tap: StoreTap) -> TrustedTap"));
    assert!(tap_rs.contains("pub struct TrustedTap {\n    tap: StoreTap,"));
}
