use super::commands::CoreCommand;
use super::dto::parse_frame;
use super::source::{Conn, SessionSource, SourceMsg};
use async_channel::Sender;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;
use thiserror::Error;
use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::{Message, WebSocket};

pub const DEFAULT_ADDR: &str = "127.0.0.1:4317";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_BACKOFF_SECS: u64 = 10;
const POLL: Duration = Duration::from_millis(250);
pub const SPANS_BACK_SECS: i64 = 7200;

#[derive(Debug, Error)]
pub enum DevCoreError {
    #[error("bad address {0}")]
    Address(String),
    #[error("connect: {0}")]
    Connect(#[from] std::io::Error),
    #[error("websocket: {0}")]
    Ws(String),
}

pub struct DevCoreSource {
    addr: String,
    commands: Option<async_channel::Receiver<CoreCommand>>,
}

impl DevCoreSource {
    pub fn new(addr: impl Into<String>) -> DevCoreSource {
        DevCoreSource { addr: addr.into(), commands: None }
    }

    pub fn with_commands(mut self, rx: async_channel::Receiver<CoreCommand>) -> DevCoreSource {
        self.commands = Some(rx);
        self
    }

    pub fn from_env() -> DevCoreSource {
        let port = std::env::var("CCM_PORT").ok().filter(|p| p.parse::<u16>().is_ok_and(|p| p != 0));
        DevCoreSource::new(port.map_or_else(|| DEFAULT_ADDR.to_owned(), |p| format!("127.0.0.1:{p}")))
    }
}

pub fn backoff(attempt: u32) -> u64 {
    (1u64 << attempt.min(4)).min(MAX_BACKOFF_SECS)
}

fn resolve(addr: &str) -> Result<SocketAddr, DevCoreError> {
    addr.to_socket_addrs().ok().and_then(|mut a| a.next()).ok_or_else(|| DevCoreError::Address(addr.to_owned()))
}

fn connect(addr: &str) -> Result<WebSocket<TcpStream>, DevCoreError> {
    let sock = resolve(addr)?;
    let stream = TcpStream::connect_timeout(&sock, CONNECT_TIMEOUT)?;
    stream.set_read_timeout(Some(CONNECT_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let mut req = format!("ws://{addr}/ws").into_client_request().map_err(|e| DevCoreError::Ws(e.to_string()))?;
    if let Ok(origin) = HeaderValue::from_str(&format!("http://{addr}")) {
        req.headers_mut().insert("Origin", origin);
    }
    let (ws, _) = tungstenite::client(req, stream).map_err(|e| DevCoreError::Ws(e.to_string()))?;
    ws.get_ref().set_read_timeout(Some(POLL))?;
    Ok(ws)
}

pub fn spans_since() -> String {
    let now = jiff::Timestamp::now();
    now.checked_sub(jiff::SignedDuration::from_secs(SPANS_BACK_SECS)).unwrap_or(now).to_string()
}

fn flush(ws: &mut WebSocket<TcpStream>, commands: Option<&async_channel::Receiver<CoreCommand>>) -> bool {
    let Some(rx) = commands else { return true };
    while let Ok(cmd) = rx.try_recv() {
        if ws.send(Message::text(cmd.to_json())).is_err() {
            return false;
        }
    }
    true
}

fn idle(e: &tungstenite::Error) -> bool {
    matches!(e, tungstenite::Error::Io(io) if matches!(io.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut))
}

fn pump(ws: &mut WebSocket<TcpStream>, tx: &Sender<SourceMsg>, commands: Option<&async_channel::Receiver<CoreCommand>>) -> bool {
    let _ = ws.send(Message::text(CoreCommand::ToolSpans { since: spans_since() }.to_json()));
    loop {
        if !flush(ws, commands) {
            return true;
        }
        match ws.read() {
            Ok(Message::Text(text)) => {
                let events = parse_frame(text.as_str());
                if !events.is_empty() && tx.send_blocking(SourceMsg::Events(events)).is_err() {
                    return false;
                }
            }
            Err(e) if idle(&e) => {}
            Ok(Message::Close(_)) | Err(_) => return true,
            Ok(_) => {}
        }
    }
}

impl SessionSource for DevCoreSource {
    fn start(self: Box<Self>, tx: Sender<SourceMsg>) {
        let spawned = std::thread::Builder::new().name("orrery-devcore".into()).spawn(move || {
            let mut attempt = 0u32;
            loop {
                if tx.send_blocking(SourceMsg::Conn(Conn::Connecting)).is_err() {
                    return;
                }
                match connect(&self.addr) {
                    Ok(mut ws) => {
                        attempt = 0;
                        if tx.send_blocking(SourceMsg::Conn(Conn::Live)).is_err() || !pump(&mut ws, &tx, self.commands.as_ref()) {
                            return;
                        }
                    }
                    Err(e) => eprintln!("orrery-win: dev core {}: {e}", self.addr),
                }
                let wait = backoff(attempt);
                attempt = attempt.saturating_add(1);
                if tx.send_blocking(SourceMsg::Conn(Conn::Offline { retry_secs: wait })).is_err() {
                    return;
                }
                std::thread::sleep(Duration::from_secs(wait));
            }
        });
        if let Err(e) = spawned {
            eprintln!("orrery-win: dev core thread: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_is_capped() {
        assert_eq!(backoff(0), 1);
        assert_eq!(backoff(3), 8);
        assert_eq!(backoff(30), MAX_BACKOFF_SECS);
    }

    #[test]
    fn refused_port_reports_offline() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr").to_string();
        drop(listener);
        let (tx, rx) = async_channel::unbounded();
        Box::new(DevCoreSource::new(addr)).start(tx);
        let first = rx.recv_blocking().expect("first");
        assert_eq!(first, SourceMsg::Conn(Conn::Connecting));
        let second = rx.recv_blocking().expect("second");
        assert!(matches!(second, SourceMsg::Conn(Conn::Offline { retry_secs: 1 })));
    }
}
