pub mod compat;
mod ctl;
mod flow;
mod info;
mod lock;
mod paths;
mod peer;
mod proto;
mod sha;
#[cfg(unix)]
mod sys_unix;
#[cfg(windows)]
mod sys_win;
#[doc(hidden)]
pub mod testdir;
mod turnover;

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::Arc;

pub use ctl::Handler;
pub use flow::{opened_from, plan, second_instance, Opened, Plan, Second, HELLO_GAP, HELLO_TRIES, QUIT_POLL, QUIT_WAIT, TURN_WAIT};
pub use info::{ct_eq, now_ms, read_info, AppInfo, InstanceInfo};
pub use paths::{hash8, hash8_of, mutex_name, pipe_name, socket_path, Layout, INFO_FILE, LOCK_FILE, SOCKET_FILE};
pub use peer::{Peer, QuitAnswer};
pub use proto::{HelloReply, Op, Reply, Request};
pub use sha::sha256;
pub use turnover::{begin_close, closed_within, turning, CLOSED_FILE};

pub enum Outcome {
    Owner(Guard),
    Other(Peer),
}

pub struct Guard {
    layout: Layout,
    _lock: lock::Lock,
    server: Option<ctl::Server>,
}

impl Guard {
    pub fn data_dir(&self) -> &Path {
        &self.layout.dir
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn is_published(&self) -> bool {
        self.server.is_some()
    }

    pub fn publish(&mut self, app: AppInfo, handler: Arc<dyn Handler>) -> io::Result<()> {
        if self.server.is_some() {
            return Ok(());
        }
        let token = info::new_token()?;
        let pid = std::process::id();
        let shared = Arc::new(ctl::Shared { token: token.clone(), app: app.clone(), pid, handler, stop: AtomicBool::new(false), closing: AtomicBool::new(false), active: AtomicUsize::new(0) });
        turnover::track(&self.layout.dir, &shared);
        #[cfg(unix)]
        let server = sys_unix::start(&self.layout.socket(), shared)?;
        #[cfg(windows)]
        let server = sys_win::start(&self.layout.pipe(), shared)?;
        let record = InstanceInfo { pid, channel: app.channel, version: app.version, ctl_token: token, started_at: now_ms() };
        info::write_info(&self.layout.info(), &record)?;
        self.server = Some(server);
        Ok(())
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if self.server.take().is_some() {
            let _ = std::fs::remove_file(self.layout.info());
        }
        turnover::stamp(&self.layout.dir);
    }
}

pub fn acquire(data_dir: &Path) -> io::Result<Outcome> {
    std::fs::create_dir_all(data_dir)?;
    let layout = Layout::new(data_dir);
    match lock::try_lock(&layout)? {
        Some(lock) => Ok(Outcome::Owner(Guard { layout, _lock: lock, server: None })),
        None => Ok(Outcome::Other(Peer::new(layout))),
    }
}
