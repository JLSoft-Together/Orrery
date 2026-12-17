use std::io;
use std::time::{Duration, Instant};

use crate::ctl::exchange_with_deadline;
use crate::info::{read_info, InstanceInfo};
use crate::paths::Layout;
use crate::proto::{decode_reply, encode_request, HelloReply, Op, Reply, Request, ERR_CLOSING, ERR_DECLINED, ERR_TOKEN};

const OP_DEADLINE: Duration = Duration::from_secs(5);
const QUIT_SLACK: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitAnswer {
    Quitting,
    Declined,
}

#[derive(Clone, Debug)]
pub struct Peer {
    layout: Layout,
}

fn refused(e: &str) -> io::Error {
    let kind = match e {
        ERR_TOKEN => io::ErrorKind::PermissionDenied,
        ERR_CLOSING => io::ErrorKind::NotConnected,
        _ => io::ErrorKind::Other,
    };
    io::Error::new(kind, format!("ctl refused: {e}"))
}

impl Peer {
    pub fn new(layout: Layout) -> Peer {
        Peer { layout }
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn info(&self) -> Option<InstanceInfo> {
        read_info(&self.layout.info())
    }

    fn call(&self, op: Op, deadline: Duration) -> io::Result<Reply> {
        let info = self.info().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no instance.json"))?;
        let line = encode_request(&Request { op, token: info.ctl_token });
        #[cfg(unix)]
        let target = self.layout.socket();
        #[cfg(windows)]
        let target = self.layout.pipe();
        let raw = exchange_with_deadline(
            move || {
                #[cfg(unix)]
                return crate::sys_unix::exchange(&target, &line, deadline);
                #[cfg(windows)]
                return crate::sys_win::exchange(&target, &line, deadline);
            },
            deadline + Duration::from_millis(500),
        )?;
        decode_reply(&raw).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "ctl reply"))
    }

    pub fn hello(&self) -> io::Result<HelloReply> {
        match self.call(Op::Hello, OP_DEADLINE)? {
            Reply::Hello(h) => Ok(h),
            Reply::Error(e) => Err(refused(&e)),
            _ => Err(io::Error::new(io::ErrorKind::InvalidData, "hello reply")),
        }
    }

    fn done(&self, op: Op) -> io::Result<()> {
        match self.call(op, OP_DEADLINE)? {
            Reply::Done => Ok(()),
            Reply::Error(e) => Err(refused(&e)),
            _ => Err(io::Error::new(io::ErrorKind::InvalidData, "reply")),
        }
    }

    fn yield_foreground(&self) {
        #[cfg(windows)]
        if let Some(info) = self.info() {
            crate::sys_win::allow_foreground(info.pid);
        }
    }

    pub fn show(&self) -> io::Result<()> {
        self.yield_foreground();
        self.done(Op::Show)
    }

    pub fn link(&self, url: &str) -> io::Result<()> {
        self.yield_foreground();
        self.done(Op::Link { url: url.to_owned() })
    }

    pub fn quit(&self, reason: &str, timeout: Duration) -> io::Result<QuitAnswer> {
        let op = Op::Quit { reason: reason.to_owned(), timeout_ms: timeout.as_millis() as u64 };
        match self.call(op, timeout + QUIT_SLACK)? {
            Reply::Quitting => Ok(QuitAnswer::Quitting),
            Reply::Error(e) if e == ERR_DECLINED => Ok(QuitAnswer::Declined),
            Reply::Error(e) => Err(refused(&e)),
            _ => Err(io::Error::new(io::ErrorKind::InvalidData, "quit reply")),
        }
    }

    pub fn wait_released(&self, timeout: Duration, poll: Duration) -> Option<crate::Guard> {
        let until = Instant::now() + timeout;
        loop {
            if let Ok(crate::Outcome::Owner(g)) = crate::acquire(&self.layout.dir) {
                return Some(g);
            }
            if Instant::now() >= until {
                return None;
            }
            std::thread::sleep(poll);
        }
    }
}
