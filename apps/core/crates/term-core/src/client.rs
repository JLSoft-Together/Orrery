use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Map, Value};
use tokio::net::TcpStream;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::OwnedSemaphorePermit;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::{Bytes, Message};
use tokio_tungstenite::{client_async_with_config, WebSocketStream};

use crate::flow::{Chunk, InputBudget, OutputBudget, INPUT_CHUNK};
use crate::reattach::{ReattachPolicy, RESET_TERMINAL};

pub const NATIVE_ORIGIN: &str = "orrery-native://app";
pub const REPLACED_CLOSE: u16 = 4000;
pub const OVERFLOW_CLOSE: u16 = 4001;
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

type Ws = WebSocketStream<TcpStream>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub url: String,
    pub protocol: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachMode {
    Own,
    View,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchOpts {
    pub model: Option<String>,
    pub permission: Option<String>,
    pub effort: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpawnSpec {
    pub preset: String,
    pub cwd: Option<String>,
    pub resume: Option<String>,
    pub open: Option<String>,
    pub session: Option<String>,
    pub account: Option<String>,
    pub name: Option<String>,
    pub integrate: Option<bool>,
    pub shim: Option<bool>,
    pub fork: bool,
    pub launch: Option<LaunchOpts>,
}

impl SpawnSpec {
    pub fn shell() -> SpawnSpec {
        SpawnSpec { preset: "shell".into(), ..SpawnSpec::default() }
    }

    pub fn to_value(&self, cols: u16, rows: u16) -> Value {
        let mut m = Map::new();
        m.insert("t".into(), json!("spawn"));
        m.insert("preset".into(), json!(self.preset));
        m.insert("cols".into(), json!(cols));
        m.insert("rows".into(), json!(rows));
        let strings = [
            ("cwd", &self.cwd),
            ("resume", &self.resume),
            ("open", &self.open),
            ("session", &self.session),
            ("account", &self.account),
            ("name", &self.name),
        ];
        for (key, v) in strings {
            if let Some(v) = v {
                m.insert(key.into(), json!(v));
            }
        }
        for (key, v) in [("integrate", self.integrate), ("shim", self.shim)] {
            if let Some(v) = v {
                m.insert(key.into(), json!(v));
            }
        }
        if self.fork {
            m.insert("fork".into(), json!(true));
        }
        if let Some(l) = &self.launch {
            let mut o = Map::new();
            for (key, v) in [("model", &l.model), ("permission", &l.permission), ("effort", &l.effort)] {
                if let Some(v) = v {
                    o.insert(key.into(), json!(v));
                }
            }
            m.insert("launch".into(), Value::Object(o));
        }
        Value::Object(m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    Spawn(Box<SpawnSpec>),
    Attach { id: String, mode: AttachMode },
}

#[derive(Debug, Clone, PartialEq)]
pub enum CmdEvent {
    Start { command: String },
    End { command: String, code: i64, ms: u64, cwd: Option<String> },
}

#[derive(Debug)]
pub enum ClientEvent {
    Ready { id: String, preset: String, pid: u32, cwd: String, replay: bool, si: Option<String>, account_missing: bool },
    Data(Chunk),
    Pid(u32),
    Resized { cols: u16, rows: u16 },
    Exit { code: i64 },
    Gone,
    Error { message: String },
    Cwd(Option<String>),
    Branch(Option<String>),
    Cmd(CmdEvent),
    Owners(Value),
    Worktree(Value),
    Reattaching { attempt: u32 },
    Disconnected { code: Option<u16> },
}

enum Cmd {
    Text(String),
    Input(Bytes, OwnedSemaphorePermit),
    Detach,
}

enum Outcome {
    Closed(Option<u16>),
    Failed,
    Gone,
    Detached,
}

struct Shared {
    mode: AttachMode,
    size: AtomicU32,
    resized_by_other: AtomicBool,
}

impl Shared {
    fn size(&self) -> (u16, u16) {
        let s = self.size.load(Ordering::Relaxed);
        ((s >> 16) as u16, (s & 0xffff) as u16)
    }
}

pub struct PtyClient {
    cmds: UnboundedSender<Cmd>,
    input: InputBudget,
    shared: Arc<Shared>,
}

impl PtyClient {
    pub fn connect(
        handle: &Handle,
        endpoint: Endpoint,
        launch: Launch,
        cols: u16,
        rows: u16,
    ) -> (PtyClient, UnboundedReceiver<ClientEvent>) {
        let mode = match &launch {
            Launch::Attach { mode, .. } => *mode,
            Launch::Spawn(_) => AttachMode::Own,
        };
        let shared = Arc::new(Shared { mode, size: AtomicU32::new(pack(cols, rows)), resized_by_other: AtomicBool::new(false) });
        let (cmds, cmd_rx) = unbounded_channel();
        let (events, event_rx) = unbounded_channel();
        let budget = if mode == AttachMode::Own { OutputBudget::gated() } else { OutputBudget::ungated() };
        handle.spawn(run(endpoint, launch, shared.clone(), cmd_rx, events, budget));
        (PtyClient { cmds, input: InputBudget::default(), shared }, event_rx)
    }

    pub fn input(&self, data: &[u8]) -> bool {
        if data.is_empty() {
            return true;
        }
        if !self.input.fits(data.len()) || self.cmds.is_closed() {
            return false;
        }
        if self.shared.mode == AttachMode::Own && self.shared.resized_by_other.swap(false, Ordering::Relaxed) {
            let _ = self.cmds.send(Cmd::Text(json!({ "t": "claim" }).to_string()));
        }
        for part in data.chunks(INPUT_CHUNK) {
            let Some(permit) = self.input.take(part.len()) else {
                return false;
            };
            if self.cmds.send(Cmd::Input(Bytes::copy_from_slice(part), permit)).is_err() {
                return false;
            }
        }
        true
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        self.shared.size.store(pack(cols, rows), Ordering::Relaxed);
        self.text(json!({ "t": "resize", "cols": cols, "rows": rows }));
    }

    pub fn claim(&self) {
        self.shared.resized_by_other.store(false, Ordering::Relaxed);
        self.text(json!({ "t": "claim" }));
    }

    pub fn resized_by_other(&self) -> bool {
        self.shared.resized_by_other.load(Ordering::Relaxed)
    }

    pub fn report_cwd(&self, cwd: &str) {
        self.text(json!({ "t": "cwd", "cwd": cwd }));
    }

    pub fn kill(&self) {
        self.text(json!({ "t": "kill" }));
    }

    pub fn detach(&self) {
        let _ = self.cmds.send(Cmd::Detach);
    }

    pub fn is_closed(&self) -> bool {
        self.cmds.is_closed()
    }

    pub fn pending_input(&self) -> usize {
        self.input.pending()
    }

    fn text(&self, v: Value) {
        let _ = self.cmds.send(Cmd::Text(v.to_string()));
    }
}

fn pack(cols: u16, rows: u16) -> u32 {
    (u32::from(cols) << 16) | u32::from(rows)
}

pub async fn request(endpoint: &Endpoint, msg: Value, timeout: Duration) -> Option<Value> {
    let ask = async {
        let mut ws = connect_ws(endpoint).await.ok()?;
        ws.send(Message::text(msg.to_string())).await.ok()?;
        while let Some(frame) = ws.next().await {
            match frame.ok()? {
                Message::Text(t) => return serde_json::from_str::<Value>(&t).ok(),
                Message::Close(_) => return None,
                _ => {}
            }
        }
        None
    };
    tokio::time::timeout(timeout, ask).await.ok().flatten()
}

pub async fn kill_by_id(endpoint: &Endpoint, id: &str) -> bool {
    let send = async {
        let mut ws = connect_ws(endpoint).await.ok()?;
        ws.send(Message::text(json!({ "t": "kill", "id": id }).to_string())).await.ok()?;
        let _ = ws.close(None).await;
        Some(())
    };
    tokio::time::timeout(CONNECT_TIMEOUT, send).await.ok().flatten().is_some()
}

async fn connect_ws(endpoint: &Endpoint) -> Result<Ws, ()> {
    let attempt = async {
        let mut req = endpoint.url.as_str().into_client_request().map_err(|_| ())?;
        let headers = req.headers_mut();
        headers.insert("origin", HeaderValue::from_static(NATIVE_ORIGIN));
        headers.insert("sec-websocket-protocol", HeaderValue::from_str(&endpoint.protocol).map_err(|_| ())?);
        let authority = req.uri().authority().ok_or(())?.as_str().to_owned();
        let stream = TcpStream::connect(authority).await.map_err(|_| ())?;
        let _ = stream.set_nodelay(true);
        client_async_with_config(req, stream, None).await.map(|(ws, _)| ws).map_err(|_| ())
    };
    tokio::time::timeout(CONNECT_TIMEOUT, attempt).await.map_err(|_| ())?
}

fn first_message(launch: &Launch, shared: &Shared) -> String {
    let (cols, rows) = shared.size();
    match launch {
        Launch::Spawn(spec) => spec.to_value(cols, rows).to_string(),
        Launch::Attach { id, mode: AttachMode::Own } => json!({ "t": "attach", "id": id, "cols": cols, "rows": rows }).to_string(),
        Launch::Attach { id, mode: AttachMode::View } => json!({ "t": "attach", "id": id, "mode": "view" }).to_string(),
    }
}

async fn run(
    endpoint: Endpoint,
    launch: Launch,
    shared: Arc<Shared>,
    mut cmds: UnboundedReceiver<Cmd>,
    events: UnboundedSender<ClientEvent>,
    budget: OutputBudget,
) {
    let mut policy = ReattachPolicy::default();
    let mut session_id: Option<String> = None;
    let mut launch = launch;
    loop {
        let first = first_message(&launch, &shared);
        let outcome = session(&endpoint, first, &shared, &mut cmds, &events, &budget, &mut session_id).await;
        match outcome {
            Outcome::Closed(Some(OVERFLOW_CLOSE)) if session_id.is_some() && !events.is_closed() && policy.allow(Instant::now()) => {
                let id = session_id.clone().unwrap_or_default();
                let _ = events.send(ClientEvent::Reattaching { attempt: policy.attempts() });
                let _ = events.send(ClientEvent::Data(Chunk::plain(RESET_TERMINAL)));
                launch = Launch::Attach { id, mode: shared.mode };
            }
            Outcome::Closed(code) => {
                let _ = events.send(ClientEvent::Disconnected { code });
                return;
            }
            Outcome::Failed => {
                let _ = events.send(ClientEvent::Disconnected { code: None });
                return;
            }
            Outcome::Gone | Outcome::Detached => return,
        }
    }
}

async fn session(
    endpoint: &Endpoint,
    first: String,
    shared: &Shared,
    cmds: &mut UnboundedReceiver<Cmd>,
    events: &UnboundedSender<ClientEvent>,
    budget: &OutputBudget,
    session_id: &mut Option<String>,
) -> Outcome {
    let Ok(ws) = connect_ws(endpoint).await else {
        return Outcome::Failed;
    };
    let (mut sink, mut stream) = ws.split();
    if sink.send(Message::text(first)).await.is_err() {
        return Outcome::Failed;
    }
    let reading = async {
        while let Some(frame) = stream.next().await {
            match frame {
                Ok(Message::Binary(b)) if !b.is_empty() => {
                    let chunk = budget.admit(b).await;
                    if events.send(ClientEvent::Data(chunk)).is_err() {
                        return Outcome::Detached;
                    }
                }
                Ok(Message::Text(t)) => {
                    let Some(ev) = decode(&t, shared, session_id) else {
                        continue;
                    };
                    let gone = matches!(ev, ClientEvent::Gone);
                    if events.send(ev).is_err() {
                        return Outcome::Detached;
                    }
                    if gone {
                        return Outcome::Gone;
                    }
                }
                Ok(Message::Close(f)) => return Outcome::Closed(f.map(|f| u16::from(f.code))),
                Err(_) => return Outcome::Closed(None),
                Ok(_) => {}
            }
        }
        Outcome::Closed(None)
    };
    let writing = async {
        while let Some(cmd) = cmds.recv().await {
            let sent = match cmd {
                Cmd::Text(t) => sink.send(Message::text(t)).await,
                Cmd::Input(bytes, permit) => {
                    let r = sink.send(Message::Binary(bytes)).await;
                    drop(permit);
                    r
                }
                Cmd::Detach => {
                    let _ = sink.close().await;
                    return Outcome::Detached;
                }
            };
            if sent.is_err() {
                std::future::pending::<()>().await;
            }
        }
        Outcome::Detached
    };
    tokio::select! {
        out = reading => out,
        out = writing => out,
    }
}

fn decode(raw: &str, shared: &Shared, session_id: &mut Option<String>) -> Option<ClientEvent> {
    let v: Value = serde_json::from_str(raw).ok()?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    let num = |k: &str| v.get(k).and_then(Value::as_i64);
    let nullable = |k: &str| match v.get(k) {
        Some(Value::Null) => Some(None),
        Some(Value::String(s)) => Some(Some(s.clone())),
        _ => None,
    };
    let t = v.get("t")?.as_str()?;
    Some(match t {
        "ready" => {
            let id = text("id")?;
            *session_id = Some(id.clone());
            if shared.mode == AttachMode::Own {
                shared.resized_by_other.store(false, Ordering::Relaxed);
            }
            ClientEvent::Ready {
                id,
                preset: text("preset").unwrap_or_default(),
                pid: num("pid").unwrap_or(0) as u32,
                cwd: text("cwd").unwrap_or_default(),
                replay: v.get("replay").and_then(Value::as_bool).unwrap_or(false),
                si: text("si"),
                account_missing: v.get("accountMissing").and_then(Value::as_bool).unwrap_or(false),
            }
        }
        "pid" => ClientEvent::Pid(num("pid")? as u32),
        "exit" => ClientEvent::Exit { code: num("code")? },
        "gone" => ClientEvent::Gone,
        "resized" => {
            shared.resized_by_other.store(true, Ordering::Relaxed);
            ClientEvent::Resized { cols: num("cols")? as u16, rows: num("rows")? as u16 }
        }
        "error" => ClientEvent::Error { message: text("message").unwrap_or_default() },
        "cwd" => ClientEvent::Cwd(nullable("cwd")?),
        "branch" => ClientEvent::Branch(nullable("branch")?),
        "owners" => ClientEvent::Owners(v.get("owners")?.clone()),
        "cmd" => match v.get("phase")?.as_str()? {
            "start" => ClientEvent::Cmd(CmdEvent::Start { command: text("command")? }),
            "end" => ClientEvent::Cmd(CmdEvent::End {
                command: text("command")?,
                code: num("code")?,
                ms: v.get("ms")?.as_u64()?,
                cwd: text("cwd"),
            }),
            _ => return None,
        },
        t if t.starts_with("wt.") => ClientEvent::Worktree(v),
        _ => return None,
    })
}
