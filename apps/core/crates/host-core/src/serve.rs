use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use core_serve::alerts::Emit;
use core_serve::config::ServeConfig;
use core_serve::{Picker, StoreTap, TrustedTap};

use crate::stdio::{take_stdin, ControlPipe};
use crate::sync::lock;

pub const PORT_IN_USE_EXIT: i32 = 3;
const BOOT_TIMEOUT: Duration = Duration::from_secs(30);
const STOP_TIMEOUT: Duration = Duration::from_secs(4);
const IO_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, PartialEq, Eq)]
pub enum ServeError {
    PortInUse,
    Exited(i32),
    Timeout,
    Io(String),
}

pub struct Serve {
    control: ControlPipe,
    thread: Option<JoinHandle<i32>>,
    tap: Arc<OnceLock<TrustedTap>>,
}

pub struct Reply {
    pub status: u16,
    pub body: String,
}

pub fn request(port: u16, method: &str, target: &str, key: Option<&str>, body: Option<&str>) -> Option<Reply> {
    let mut stream = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), IO_TIMEOUT).ok()?;
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    let mut head = format!("{method} {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n");
    if let Some(k) = key {
        head.push_str(&format!("x-ccm-app: {k}\r\n"));
    }
    if let Some(b) = body {
        head.push_str(&format!("content-type: application/json\r\ncontent-length: {}\r\n", b.len()));
    }
    head.push_str("\r\n");
    head.push_str(body.unwrap_or(""));
    stream.write_all(head.as_bytes()).ok()?;
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw).into_owned();
    let status = text.split(' ').nth(1)?.parse().ok()?;
    let body = text.split_once("\r\n\r\n").map_or(String::new(), |(_, b)| b.to_owned());
    Some(Reply { status, body })
}

pub fn healthy(port: u16) -> bool {
    request(port, "GET", "/health", None, None).is_some_and(|r| r.status == 200 && r.body.contains("\"ok\":true"))
}

impl Serve {
    pub fn start(cfg: ServeConfig, emit: Emit, picker: Option<Picker>) -> Result<Serve, ServeError> {
        let port = cfg.port;
        if healthy(port) {
            return Err(ServeError::PortInUse);
        }
        let control = take_stdin().map_err(|e| ServeError::Io(e.to_string()))?;
        let tap = Arc::new(OnceLock::new());
        let slot = tap.clone();
        let thread = std::thread::Builder::new().name("core-serve".into()).spawn(move || core_serve::run_embedded(cfg, emit, Box::new(move |t| drop(slot.set(t))), picker)).map_err(|e| ServeError::Io(e.to_string()))?;
        let mut serve = Serve { control, thread: Some(thread), tap };
        let deadline = Instant::now() + BOOT_TIMEOUT;
        while Instant::now() < deadline {
            if serve.thread.as_ref().is_some_and(JoinHandle::is_finished) {
                let code = serve.thread.take().map_or(1, |t| t.join().unwrap_or(1));
                return Err(if code == PORT_IN_USE_EXIT { ServeError::PortInUse } else { ServeError::Exited(code) });
            }
            if healthy(port) {
                return Ok(serve);
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        serve.stop();
        Err(ServeError::Timeout)
    }

    pub fn tap(&self) -> Option<StoreTap> {
        self.tap.get().map(TrustedTap::filtered)
    }

    pub(crate) fn trusted(&self) -> Option<TrustedTap> {
        self.tap.get().cloned()
    }

    pub fn post(&mut self, msg: &serde_json::Value) {
        if self.thread.is_some() {
            self.control.send(&msg.to_string());
        }
    }

    pub fn stop(&mut self) {
        let Some(thread) = self.thread.take() else { return };
        self.control.send("{\"type\":\"shutdown\"}");
        let deadline = Instant::now() + STOP_TIMEOUT;
        while !thread.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        if thread.is_finished() {
            let _ = thread.join();
        }
    }
}

impl crate::core::HostCore {
    pub fn episode_sink(&self) -> Emit {
        self.episodes.sink()
    }

    pub fn start_serve(&self, picker: Option<Picker>) -> Result<bool, ServeError> {
        let mut slot = lock(&self.serve);
        if slot.is_some() {
            return Ok(false);
        }
        *slot = Some(Serve::start(self.serve_cfg.clone(), self.episode_sink(), picker)?);
        Ok(true)
    }

    pub fn stop_serve(&self) -> bool {
        let taken = lock(&self.serve).take();
        match taken {
            Some(mut serve) => {
                serve.stop();
                true
            }
            None => false,
        }
    }

    pub fn serve_tap(&self) -> Option<StoreTap> {
        lock(&self.serve).as_ref().and_then(Serve::tap)
    }

    pub fn post_to_serve(&self, note: &serde_json::Value) {
        if let Some(serve) = lock(&self.serve).as_mut() {
            serve.post(note);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_port_is_not_healthy_and_gives_no_reply() {
        let port = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
        assert!(!healthy(port));
        assert!(request(port, "GET", "/", None, None).is_none());
    }

    #[test]
    fn reads_status_and_body_of_a_reply() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let n = s.read(&mut buf).unwrap();
            let head = String::from_utf8_lossy(&buf[..n]).into_owned();
            s.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 21\r\n\r\n{\"ok\":true,\"seq\":0}\n\n").unwrap();
            head
        });
        assert!(healthy(port));
        let head = server.join().unwrap();
        assert!(head.starts_with("GET /health HTTP/1.1\r\n"));
        assert!(!head.contains("x-ccm-app"));
    }
}
