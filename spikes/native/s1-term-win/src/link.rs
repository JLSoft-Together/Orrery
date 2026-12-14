use crate::core::{Core, SpawnSpec, ORIGIN};
use crate::pane::{Pane, Up};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::runtime::Handle;
use tokio::sync::mpsc::unbounded_channel;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;

pub fn open(rt: &Handle, core: &Core, pane: Arc<Pane>, spec: SpawnSpec, cols: u16, rows: u16) {
    let (tx, rx) = unbounded_channel::<Up>();
    let _ = pane.up.set(tx);
    let (port, token) = (core.port, core.token.clone());
    rt.spawn(async move {
        if let Err(e) = run(port, token, pane.clone(), spec, cols, rows, rx).await {
            eprintln!("pane {} link error: {e}", pane.index);
        }
        pane.exited.store(true, Ordering::Release);
        pane.wake.notify_one();
    });
}

async fn run(
    port: u16,
    token: String,
    pane: Arc<Pane>,
    spec: SpawnSpec,
    cols: u16,
    rows: u16,
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Up>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut req = format!("ws://127.0.0.1:{port}/pty").into_client_request()?;
    req.headers_mut().insert("Origin", HeaderValue::from_static(ORIGIN));
    req.headers_mut().insert("Sec-WebSocket-Protocol", HeaderValue::from_str(&format!("ccm.pty.{token}"))?);
    let (ws, _) = tokio_tungstenite::connect_async(req).await?;
    let (mut sink, mut stream) = ws.split();
    let env: serde_json::Map<String, Value> = spec.env.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    let spawn = json!({ "t": "spawn", "preset": "s1", "cols": cols, "rows": rows, "file": spec.file, "args": spec.args, "cwd": spec.cwd, "env": env });
    sink.send(Message::text(spawn.to_string())).await?;
    loop {
        tokio::select! {
            msg = stream.next() => match msg {
                Some(Ok(Message::Binary(b))) => pane.feed(&b),
                Some(Ok(Message::Text(t))) => {
                    if on_text(&pane, &t) {
                        let (c, r) = { let m = crate::util::lock(&pane.model); (m.cols(), m.rows()) };
                        if (c, r) != (cols, rows) {
                            sink.send(Message::text(json!({ "t": "resize", "cols": c, "rows": r }).to_string())).await?;
                        }
                    }
                }
                Some(Ok(Message::Close(_))) | None => return Ok(()),
                Some(Ok(_)) => {}
                Some(Err(e)) => return Err(e.into()),
            },
            up = rx.recv() => match up {
                Some(Up::Input(b)) => sink.send(Message::binary(b)).await?,
                Some(Up::Resize(c, r)) => sink.send(Message::text(json!({ "t": "resize", "cols": c, "rows": r }).to_string())).await?,
                None => return Ok(()),
            },
        }
    }
}

fn on_text(pane: &Pane, raw: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(raw) else { return false };
    match v.get("t").and_then(Value::as_str) {
        Some("ready") => {
            pane.pid.store(v.get("pid").and_then(Value::as_u64).unwrap_or(0) as u32, Ordering::Release);
            pane.ready.store(true, Ordering::Release);
            return true;
        }
        Some("exit") | Some("gone") | Some("error") => {
            pane.exited.store(true, Ordering::Release);
            pane.wake.notify_one();
        }
        _ => {}
    }
    false
}
