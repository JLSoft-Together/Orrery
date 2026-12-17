use std::io::{self, BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::info::{ct_eq, AppInfo};
use crate::proto::{decode_request, encode_reply, HelloReply, Op, Reply, ERR_CLOSING, ERR_DECLINED, ERR_TOKEN, LINE_MAX};

pub const CONN_MAX: usize = 8;

pub trait Handler: Send + Sync + 'static {
    fn quit(&self, reason: &str, timeout: Duration) -> bool;
    fn link(&self, url: &str);
    fn show(&self);
}

pub struct Shared {
    pub token: String,
    pub app: AppInfo,
    pub pid: u32,
    pub handler: Arc<dyn Handler>,
    pub stop: AtomicBool,
    pub closing: AtomicBool,
    pub active: AtomicUsize,
}

pub fn answer(line: &str, shared: &Shared) -> Reply {
    let req = match decode_request(line) {
        Ok(r) => r,
        Err(e) => return Reply::Error(e.into()),
    };
    if !ct_eq(&req.token, &shared.token) {
        return Reply::Error(ERR_TOKEN.into());
    }
    if shared.closing.load(Ordering::SeqCst) {
        return Reply::Error(ERR_CLOSING.into());
    }
    match req.op {
        Op::Hello => Reply::Hello(HelloReply { channel: shared.app.channel.clone(), version: shared.app.version.clone(), pid: shared.pid }),
        Op::Show => {
            shared.handler.show();
            Reply::Done
        }
        Op::Link { url } => {
            shared.handler.link(&url);
            Reply::Done
        }
        Op::Quit { reason, timeout_ms } => {
            if shared.handler.quit(&reason, Duration::from_millis(timeout_ms)) {
                Reply::Quitting
            } else {
                Reply::Error(ERR_DECLINED.into())
            }
        }
    }
}

pub fn read_line<R: Read>(stream: R) -> io::Result<String> {
    let mut line = String::new();
    BufReader::new(stream.take(LINE_MAX as u64 + 1)).read_line(&mut line)?;
    if line.len() > LINE_MAX || !line.ends_with('\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "ctl line"));
    }
    Ok(line)
}

pub fn serve_conn<S: Read + Write>(mut stream: S, shared: &Shared) {
    let reply = match read_line(&mut stream) {
        Ok(line) => answer(&line, shared),
        Err(_) => Reply::Error(crate::proto::ERR_BAD.into()),
    };
    let _ = stream.write_all(format!("{}\n", encode_reply(&reply)).as_bytes());
    let _ = stream.flush();
}

pub fn spawn_conn<S: Read + Write + Send + 'static>(stream: S, shared: &Arc<Shared>) {
    if shared.active.fetch_add(1, Ordering::SeqCst) >= CONN_MAX {
        shared.active.fetch_sub(1, Ordering::SeqCst);
        return;
    }
    let shared = shared.clone();
    let spawned = std::thread::Builder::new().name("orrery-ctl-conn".into()).spawn({
        let shared = shared.clone();
        move || {
            serve_conn(stream, &shared);
            shared.active.fetch_sub(1, Ordering::SeqCst);
        }
    });
    if spawned.is_err() {
        shared.active.fetch_sub(1, Ordering::SeqCst);
    }
}

pub struct Server {
    pub(crate) shared: Arc<Shared>,
    pub(crate) wake: Box<dyn Fn() + Send + Sync>,
    pub(crate) thread: Option<JoinHandle<()>>,
    pub(crate) cleanup: Vec<std::path::PathBuf>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        (self.wake)();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        for p in &self.cleanup {
            let _ = std::fs::remove_file(p);
        }
    }
}

pub fn exchange_with_deadline<F>(f: F, deadline: Duration) -> io::Result<String>
where
    F: FnOnce() -> io::Result<String> + Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new().name("orrery-ctl-client".into()).spawn(move || {
        let _ = tx.send(f());
    })?;
    rx.recv_timeout(deadline).unwrap_or_else(|_| Err(io::Error::new(io::ErrorKind::TimedOut, "ctl timeout")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{encode_request, Request};
    use std::sync::Mutex;

    #[derive(Default)]
    pub struct Seen {
        pub calls: Mutex<Vec<String>>,
        pub allow_quit: AtomicBool,
    }

    impl Handler for Seen {
        fn quit(&self, reason: &str, _timeout: Duration) -> bool {
            self.calls.lock().unwrap().push(format!("quit:{reason}"));
            self.allow_quit.load(Ordering::SeqCst)
        }
        fn link(&self, url: &str) {
            self.calls.lock().unwrap().push(format!("link:{url}"));
        }
        fn show(&self) {
            self.calls.lock().unwrap().push("show".into());
        }
    }

    fn shared(h: Arc<Seen>) -> Shared {
        Shared { token: "secret".into(), app: AppInfo::new("stable", "5.0.0"), pid: 7, handler: h, stop: AtomicBool::new(false), closing: AtomicBool::new(false), active: AtomicUsize::new(0) }
    }

    fn line(op: Op, token: &str) -> String {
        encode_request(&Request { op, token: token.into() })
    }

    #[test]
    fn wrong_token_never_reaches_handler() {
        let seen = Arc::new(Seen::default());
        let s = shared(seen.clone());
        for op in [Op::Show, Op::Hello, Op::Link { url: "agent-monitor://x".into() }, Op::Quit { reason: "r".into(), timeout_ms: 1 }] {
            assert_eq!(answer(&line(op, "secreT"), &s), Reply::Error(ERR_TOKEN.into()));
        }
        assert_eq!(answer(&line(Op::Show, ""), &s), Reply::Error(ERR_TOKEN.into()));
        assert!(seen.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn quit_declined_or_quitting() {
        let seen = Arc::new(Seen::default());
        let s = shared(seen.clone());
        let q = || line(Op::Quit { reason: "channel-switch".into(), timeout_ms: 30_000 }, "secret");
        assert_eq!(answer(&q(), &s), Reply::Error(ERR_DECLINED.into()));
        seen.allow_quit.store(true, Ordering::SeqCst);
        assert_eq!(answer(&q(), &s), Reply::Quitting);
        assert_eq!(answer(&line(Op::Hello, "secret"), &s), Reply::Hello(HelloReply { channel: "stable".into(), version: "5.0.0".into(), pid: 7 }));
        assert_eq!(seen.calls.lock().unwrap().len(), 2);
    }

    #[test]
    fn oversized_or_unterminated_line_is_bad() {
        assert!(read_line(&b"{\"v\":1}"[..]).is_err());
        let big = format!("{}\n", "a".repeat(LINE_MAX + 1));
        assert!(read_line(big.as_bytes()).is_err());
        assert_eq!(read_line(&b"ok\nmore"[..]).unwrap(), "ok\n");
    }

    #[test]
    fn deadline_bounds_a_stuck_exchange() {
        let started = std::time::Instant::now();
        let r = exchange_with_deadline(
            || {
                std::thread::sleep(Duration::from_secs(5));
                Ok(String::new())
            },
            Duration::from_millis(100),
        );
        assert_eq!(r.unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(2));
    }
}
