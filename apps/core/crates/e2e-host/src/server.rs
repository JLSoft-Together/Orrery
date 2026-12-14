use crate::adapter::Adapter;
use crate::config::Config;
use crate::dispatch::dispatch;
use crate::guard::{check_upgrade, Reject};
use crate::sandbox::{verify, SandboxError};
use e2e_proto::{Event, Reply};
use futures_util::{SinkExt, StreamExt};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::{HeaderValue, StatusCode};
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::Message;

const MAX_FRAME: usize = 1024 * 1024;

#[derive(Debug)]
pub enum StartError {
    Sandbox(SandboxError),
    Bind(std::io::Error),
}

pub struct RunningServer {
    pub port: u16,
    events: broadcast::Sender<Event>,
    stop: watch::Sender<bool>,
    join: JoinHandle<()>,
}

impl RunningServer {
    pub fn emit(&self, event: Event) {
        let _ = self.events.send(event);
    }

    pub async fn stop(self) {
        let _ = self.stop.send(true);
        let _ = self.join.await;
    }
}

struct Slot(Arc<AtomicBool>);

impl Slot {
    fn claim(flag: &Arc<AtomicBool>) -> Option<Slot> {
        flag.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).ok().map(|_| Slot(flag.clone()))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn refuse(r: Reject) -> ErrorResponse {
    let mut resp = ErrorResponse::new(Some(r.reason.to_owned()));
    *resp.status_mut() = StatusCode::from_u16(r.status).unwrap_or(StatusCode::FORBIDDEN);
    resp
}

fn header<'a>(req: &'a Request, name: &str) -> Option<&'a str> {
    req.headers().get(name).and_then(|v| v.to_str().ok())
}

pub async fn start(cfg: Config, adapter: Arc<dyn Adapter>) -> Result<RunningServer, StartError> {
    verify(&cfg.data_dir, &cfg.temp_root).map_err(StartError::Sandbox)?;
    let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], cfg.port))).await.map_err(StartError::Bind)?;
    let port = listener.local_addr().map_err(StartError::Bind)?.port();
    let (events, _) = broadcast::channel(256);
    let (stop, stop_rx) = watch::channel(false);
    let busy = Arc::new(AtomicBool::new(false));
    let cfg = Arc::new(cfg);
    let ev = events.clone();
    let join = tokio::spawn(accept_loop(listener, cfg, adapter, busy, ev, stop_rx));
    Ok(RunningServer { port, events, stop, join })
}

async fn accept_loop(
    listener: TcpListener,
    cfg: Arc<Config>,
    adapter: Arc<dyn Adapter>,
    busy: Arc<AtomicBool>,
    events: broadcast::Sender<Event>,
    mut stop: watch::Receiver<bool>,
) {
    loop {
        tokio::select! {
            _ = stop.changed() => return,
            accepted = listener.accept() => {
                let Ok((stream, _)) = accepted else { continue };
                let (cfg, adapter, busy) = (cfg.clone(), adapter.clone(), busy.clone());
                let (rx, stop) = (events.subscribe(), stop.clone());
                tokio::spawn(async move { serve(stream, cfg, adapter, busy, rx, stop).await });
            }
        }
    }
}

#[allow(clippy::result_large_err)]
async fn serve(
    stream: TcpStream,
    cfg: Arc<Config>,
    adapter: Arc<dyn Adapter>,
    busy: Arc<AtomicBool>,
    mut events: broadcast::Receiver<Event>,
    mut stop: watch::Receiver<bool>,
) {
    let token = cfg.token.clone();
    let taken = busy.clone();
    let callback = move |req: &Request, mut resp: Response| -> Result<Response, ErrorResponse> {
        let chosen = check_upgrade(req.uri().path(), header(req, "host"), header(req, "origin"), header(req, "sec-websocket-protocol"), &token)
            .map_err(refuse)?;
        if taken.load(Ordering::Acquire) {
            return Err(refuse(Reject { status: 409, reason: "client already connected" }));
        }
        if let Ok(v) = HeaderValue::from_str(&chosen) {
            resp.headers_mut().insert("sec-websocket-protocol", v);
        }
        Ok(resp)
    };
    let ws_cfg = WebSocketConfig::default().max_message_size(Some(MAX_FRAME)).max_frame_size(Some(MAX_FRAME));
    let Ok(mut ws) = tokio_tungstenite::accept_hdr_async_with_config(stream, callback, Some(ws_cfg)).await else { return };
    let Some(_slot) = Slot::claim(&busy) else {
        let _ = ws.close(None).await;
        return;
    };
    loop {
        tokio::select! {
            _ = stop.changed() => break,
            ev = events.recv() => match ev {
                Ok(e) => {
                    let Ok(text) = serde_json::to_string(&e) else { continue };
                    if ws.send(Message::text(text)).await.is_err() {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(_) => break,
            },
            msg = ws.next() => match msg {
                Some(Ok(Message::Text(t))) => {
                    let reply = dispatch(&cfg, adapter.as_ref(), t.as_str()).await;
                    let Ok(text) = serde_json::to_string(&reply) else { continue };
                    if ws.send(Message::text(text)).await.is_err() {
                        break;
                    }
                }
                Some(Ok(Message::Binary(_))) => {
                    let reply = Reply::err(0, e2e_proto::ErrorBody::bad_args("binary frame"));
                    let Ok(text) = serde_json::to_string(&reply) else { continue };
                    let _ = ws.send(Message::text(text)).await;
                }
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
    }
}
