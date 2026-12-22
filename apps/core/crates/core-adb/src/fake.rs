use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};

use crate::client::AgentClient;
use crate::msg::{DisplayPowerMode, FrameFormat, Req, TextVia};
use crate::proto::{BodyReader, BodyWriter, ErrorCode, Frame, REPLY_BIT, TAG_ERROR, decode_frame, read_frame, tag};
use crate::reply::{CAP_CLIPBOARD, CAP_INPUT, CAP_SHELL, CAP_UI, FrameReply, HelloInfo, Reply, ShellReply, UiTreeReply};
use crate::ui::UiNode;

#[derive(Debug, Clone)]
pub struct FakeAgentConfig {
    pub token: String,
    pub sha: String,
    pub sdk: i32,
    pub caps: u32,
    pub screen: (i32, i32, i32),
    pub delays: HashMap<u8, Duration>,
    pub hang: HashSet<u8>,
    pub unsupported: HashSet<u8>,
    pub props: HashMap<String, String>,
    pub nodes: Vec<UiNode>,
    pub frame: Option<(i32, i32, Vec<u8>)>,
}

impl FakeAgentConfig {
    pub fn new(token: &str) -> Self {
        Self {
            token: token.into(),
            sha: "0".repeat(64),
            sdk: 34,
            caps: CAP_INPUT | CAP_CLIPBOARD | CAP_UI | CAP_SHELL,
            screen: (1080, 2340, 0),
            delays: HashMap::new(),
            hang: HashSet::new(),
            unsupported: HashSet::new(),
            props: HashMap::from([("ro.build.version.sdk".to_string(), "34".to_string())]),
            nodes: sample_nodes(),
            frame: None,
        }
    }
}

pub(crate) struct Inner {
    cfg: Mutex<FakeAgentConfig>,
    received: Mutex<Vec<Frame>>,
    clipboard: Mutex<Option<String>>,
    display: Mutex<Option<DisplayPowerMode>>,
    stop: watch::Sender<bool>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone)]
pub struct FakeAgent {
    inner: Arc<Inner>,
}

pub fn sample_nodes() -> Vec<UiNode> {
    let node = |i: u32, text: &str, id: &str, clickable: bool, bounds: (i32, i32, i32, i32)| UiNode {
        path: format!("0/{i}"),
        index: i,
        text: text.into(),
        resource_id: id.into(),
        desc: String::new(),
        class: if clickable { "android.widget.Button" } else { "android.widget.TextView" }.into(),
        package: "com.example".into(),
        bounds,
        clickable,
        long_clickable: false,
        checkable: false,
        enabled: true,
        checked: false,
        focused: false,
        scrollable: false,
        selected: false,
        password: false,
        focusable: None,
    };
    vec![
        node(0, "Hello", "com.example:id/title", false, (0, 0, 1080, 200)),
        node(1, "OK", "com.example:id/ok", true, (100, 300, 500, 420)),
    ]
}

impl FakeAgent {
    pub fn new(token: &str) -> Self {
        Self::with_config(FakeAgentConfig::new(token))
    }

    pub fn with_config(cfg: FakeAgentConfig) -> Self {
        Self {
            inner: Arc::new(Inner {
                cfg: Mutex::new(cfg),
                received: Mutex::new(Vec::new()),
                clipboard: Mutex::new(None),
                display: Mutex::new(None),
                stop: watch::Sender::new(false),
            }),
        }
    }

    pub(crate) fn inner(&self) -> Arc<Inner> {
        self.inner.clone()
    }

    pub fn configure(&self, f: impl FnOnce(&mut FakeAgentConfig)) {
        f(&mut lock(&self.inner.cfg));
    }

    pub fn received(&self) -> Vec<Frame> {
        lock(&self.inner.received).clone()
    }

    pub fn clipboard(&self) -> Option<String> {
        lock(&self.inner.clipboard).clone()
    }

    pub fn display_power(&self) -> Option<DisplayPowerMode> {
        *lock(&self.inner.display)
    }

    pub fn kill(&self) {
        self.inner.stop.send_replace(true);
    }

    pub fn connect(&self) -> AgentClient {
        let (a, b) = tokio::io::duplex(1 << 20);
        tokio::spawn(serve_stream(self.inner.clone(), b));
        AgentClient::new(a)
    }

    pub async fn listen(&self) -> std::io::Result<SocketAddr> {
        let l = TcpListener::bind("127.0.0.1:0").await?;
        let addr = l.local_addr()?;
        let inner = self.inner.clone();
        let mut stop = self.inner.stop.subscribe();
        tokio::spawn(async move {
            loop {
                let accepted = tokio::select! {
                    a = l.accept() => a,
                    _ = stop.wait_for(|s| *s) => break,
                };
                let Ok((s, _)) = accepted else { break };
                tokio::spawn(serve_stream(inner.clone(), s));
            }
        });
        Ok(addr)
    }
}

pub(crate) async fn serve_stream<S: AsyncRead + AsyncWrite + Send + 'static>(inner: Arc<Inner>, s: S) {
    let (mut rd, mut wr) = tokio::io::split(s);
    let (tx, mut rx) = mpsc::channel::<Frame>(256);
    let conn = watch::Sender::new(false);
    let mut wstop = inner.stop.subscribe();
    let mut wconn = conn.subscribe();
    let mut rstop = inner.stop.subscribe();
    let writer = tokio::spawn(async move {
        loop {
            let next = tokio::select! {
                biased;
                m = rx.recv() => m,
                _ = wstop.wait_for(|s| *s) => None,
                _ = wconn.wait_for(|s| *s) => None,
            };
            let Some(f) = next else { break };
            let Ok(bytes) = f.encode() else { break };
            if wr.write_all(&bytes).await.is_err() {
                break;
            }
        }
        let _ = wr.shutdown().await;
    });
    let mut authed = false;
    loop {
        let f = tokio::select! {
            r = read_frame(&mut rd) => match r { Ok(f) => f, Err(_) => break },
            _ = rstop.wait_for(|s| *s) => break,
        };
        lock(&inner.received).push(f.clone());
        if !authed {
            let reply = hello(&inner, &f);
            let ok = reply.tag != TAG_ERROR;
            let _ = tx.send(reply).await;
            if !ok {
                break;
            }
            authed = true;
            continue;
        }
        match f.tag {
            tag::HELLO => {
                let _ = tx.send(hello(&inner, &f)).await;
            }
            tag::SHUTDOWN => {
                let _ = tx.send(Frame::new(tag::SHUTDOWN | REPLY_BIT, f.req_id, Vec::new())).await;
                break;
            }
            tag::BATCH => {
                let _ = tx.send(batch(&inner, &f)).await;
            }
            _ => {
                let (delay, hang) = {
                    let c = lock(&inner.cfg);
                    (c.delays.get(&f.tag).copied(), c.hang.contains(&f.tag))
                };
                let inner = inner.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    if hang {
                        return;
                    }
                    if let Some(d) = delay {
                        tokio::time::sleep(d).await;
                    }
                    let reply = respond(&inner, &f);
                    if !f.no_reply() {
                        let _ = tx.send(reply).await;
                    }
                });
            }
        }
    }
    drop(tx);
    conn.send_replace(true);
    let _ = tokio::time::timeout(Duration::from_secs(1), writer).await;
}

fn hello(inner: &Inner, f: &Frame) -> Frame {
    if f.tag != tag::HELLO {
        return Frame::error(f.req_id, ErrorCode::Unauthorized, "hello first");
    }
    let c = lock(&inner.cfg).clone();
    match Req::decode(f.tag, &f.body) {
        Ok(Req::Hello { token, .. }) if token == c.token => {
            let info = HelloInfo {
                agent_ver: "fake".into(),
                sha: c.sha,
                sdk: c.sdk,
                caps: c.caps,
                screen_w: c.screen.0,
                screen_h: c.screen.1,
                rotation: c.screen.2,
            };
            Frame::new(tag::HELLO | REPLY_BIT, f.req_id, Reply::Hello(info).body())
        }
        Ok(_) => Frame::error(f.req_id, ErrorCode::Unauthorized, "bad token"),
        Err(e) => Frame::error(f.req_id, ErrorCode::BadFrame, &e.to_string()),
    }
}

fn batch(inner: &Inner, f: &Frame) -> Frame {
    let parsed = (|| {
        let mut r = BodyReader::new(&f.body);
        let count = r.u16()?;
        let mut subs = Vec::new();
        for _ in 0..count {
            let (sub, used) = decode_frame(r.rest())?;
            r.advance(used)?;
            subs.push(sub);
        }
        Ok::<_, crate::proto::ProtoError>((subs, r.bool()?))
    })();
    let (subs, stop) = match parsed {
        Ok(v) => v,
        Err(e) => return Frame::error(f.req_id, ErrorCode::BadFrame, &e.to_string()),
    };
    let mut replies = Vec::new();
    let mut done: u16 = 0;
    for sub in subs {
        let reply = respond(inner, &sub);
        let failed = reply.tag == TAG_ERROR;
        if reply.encode_into(&mut replies).is_err() {
            return Frame::error(f.req_id, ErrorCode::Failed, "batch reply too large");
        }
        done += 1;
        if stop && failed {
            break;
        }
    }
    let mut w = BodyWriter::new();
    w.u16(done).raw(&replies);
    Frame::new(tag::BATCH | REPLY_BIT, f.req_id, w.finish())
}

fn respond(inner: &Inner, f: &Frame) -> Frame {
    if lock(&inner.cfg).unsupported.contains(&f.tag) {
        return Frame::error(f.req_id, ErrorCode::Unsupported, "fake unsupported");
    }
    let req = match Req::decode(f.tag, &f.body) {
        Ok(r) => r,
        Err(_) if !is_known(f.tag) => return Frame::error(f.req_id, ErrorCode::UnknownTag, &format!("tag {:#04x}", f.tag)),
        Err(e) => return Frame::error(f.req_id, ErrorCode::BadFrame, &e.to_string()),
    };
    let reply = match req {
        Req::Hello { .. } | Req::Shutdown => return Frame::error(f.req_id, ErrorCode::UnknownTag, "not here"),
        Req::Ping { nonce } => Reply::Pong(nonce),
        Req::Tap { .. } | Req::Touch { .. } | Req::Swipe { .. } | Req::Key { .. } | Req::Scroll { .. } => Reply::Empty,
        Req::Text { text } => Reply::Text(if text.bytes().all(|b| (0x20..0x7f).contains(&b)) { TextVia::Keys } else { TextVia::Paste }),
        Req::SetClipboard { text, .. } => {
            *lock(&inner.clipboard) = Some(text);
            Reply::Empty
        }
        Req::GetClipboard => Reply::Clipboard(lock(&inner.clipboard).clone()),
        Req::DisplayPower { mode } => {
            *lock(&inner.display) = Some(mode);
            Reply::Empty
        }
        Req::UiTree { .. } => Reply::UiTree(UiTreeReply {
            package: "com.example".into(),
            cached: false,
            json: serde_json::to_string(&lock(&inner.cfg).nodes).unwrap_or_default(),
        }),
        Req::UiFind(q) => {
            let hits: Vec<UiNode> = lock(&inner.cfg)
                .nodes
                .clone()
                .into_iter()
                .filter(|n| q.text.is_empty() || n.text == q.text)
                .filter(|n| q.text_contains.is_empty() || n.text.contains(&q.text_contains))
                .filter(|n| q.resource_id.is_empty() || n.resource_id == q.resource_id)
                .filter(|n| q.clickable.is_none_or(|c| n.clickable == c))
                .collect();
            Reply::UiFind(serde_json::to_string(&hits).unwrap_or_default())
        }
        Req::UiWaitIdle { .. } => Reply::Idle(true),
        Req::UiRelease => Reply::Empty,
        Req::Frame { format, .. } => Reply::Frame(match lock(&inner.cfg).frame.clone() {
            Some((w, h, data)) => FrameReply { w, h, format, data },
            None => FrameReply { w: 2, h: 2, format, data: vec![0; if format == FrameFormat::Rgba { 16 } else { 4 }] },
        }),
        Req::Shell { cmd, .. } => Reply::Shell(ShellReply { exit: 0, out: format!("{cmd}\n"), truncated: false }),
        Req::Getprop { key } => Reply::Getprop(lock(&inner.cfg).props.get(&key).cloned().unwrap_or_default()),
    };
    Frame::new(f.tag | REPLY_BIT, f.req_id, reply.body())
}

fn is_known(t: u8) -> bool {
    matches!(
        t,
        tag::HELLO
            | tag::PING
            | tag::SHUTDOWN
            | tag::TAP
            | tag::TOUCH
            | tag::SWIPE
            | tag::KEY
            | tag::TEXT
            | tag::SCROLL
            | tag::DISPLAY_POWER
            | tag::SET_CLIPBOARD
            | tag::GET_CLIPBOARD
            | tag::UI_TREE
            | tag::UI_FIND
            | tag::UI_WAIT_IDLE
            | tag::UI_RELEASE
            | tag::FRAME
            | tag::SHELL
            | tag::GETPROP
    )
}
