use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc, Mutex, Weak};
use std::time::Duration;

#[cfg(unix)]
use core_instance::compat::HIDDEN_ARG;
use core_instance::{AppInfo, Guard, Handler, HelloReply, Opened, Outcome, Second};

use crate::config::ShellConfig;
use crate::core::HostCore;

pub const NO_SINGLE_ENV: &str = "ORRERY_E2E_NO_SINGLE";
pub const QUIT_ANSWER_MAX: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CtlEvent {
    Show,
    Link(String),
    Quit,
}

pub type CtlSink = Arc<dyn Fn(CtlEvent) + Send + Sync>;

#[derive(Clone, Debug)]
pub struct InstanceOptions {
    pub data_dir: PathBuf,
    pub app: AppInfo,
    pub args: Vec<String>,
    pub legacy_running: bool,
    pub compat_socket: Option<PathBuf>,
    pub no_single: bool,
}

impl InstanceOptions {
    pub fn new(data_dir: PathBuf, channel: &str, version: &str, args: Vec<String>, legacy_running: bool) -> InstanceOptions {
        let no_single = no_single_gate(crate::config::e2e_isolated(), std::env::var(NO_SINGLE_ENV).ok().as_deref());
        InstanceOptions { data_dir, app: AppInfo::new(channel, version), args, legacy_running, compat_socket: compat_socket_for(!cfg!(debug_assertions), no_single), no_single }
    }

    pub fn from_env(data_dir: Option<PathBuf>, channel: &str, version: &str, args: Vec<String>, legacy_running: bool) -> Result<InstanceOptions, String> {
        let dir = match data_dir {
            Some(d) => d,
            None => ShellConfig::from_lookup(&args, &|k| std::env::var(k).ok())?.data_dir,
        };
        Ok(InstanceOptions::new(dir, channel, version, args, legacy_running))
    }
}

pub fn no_single_gate(isolated: bool, flag: Option<&str>) -> bool {
    isolated && flag == Some("1")
}

pub fn compat_socket_for(release: bool, no_single: bool) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") || !release || no_single {
        return None;
    }
    Some(PathBuf::from(core_instance::compat::tauri_names(core_instance::compat::RELEASE_ID).socket))
}

pub enum InstanceStart {
    Owner(Box<Instance>),
    Done,
    Declined,
    NotResponding,
    LegacyRunning,
    InUse,
}

impl InstanceStart {
    pub fn kind(&self) -> &'static str {
        match self {
            InstanceStart::Owner(_) => "owner",
            InstanceStart::Done => "done",
            InstanceStart::Declined => "declined",
            InstanceStart::NotResponding => "not-responding",
            InstanceStart::LegacyRunning => "legacy-running",
            InstanceStart::InUse => "in-use",
        }
    }
}

pub struct Instance {
    dir: PathBuf,
    app: AppInfo,
    compat_socket: Option<PathBuf>,
    guard: Mutex<Option<Guard>>,
    compat: Mutex<Option<Box<dyn Send>>>,
}

#[cfg(unix)]
fn legacy_alive(socket: Option<&Path>) -> bool {
    socket.is_some_and(core_instance::compat::unix::legacy_alive)
}

#[cfg(not(unix))]
fn legacy_alive(_socket: Option<&Path>) -> bool {
    false
}

pub fn acquire(opts: &InstanceOptions, ask_quit: &dyn Fn(&HelloReply) -> bool) -> io::Result<InstanceStart> {
    let legacy = || opts.legacy_running || legacy_alive(opts.compat_socket.as_deref());
    let own = |guard: Guard| InstanceStart::Owner(Box::new(Instance { dir: opts.data_dir.clone(), app: opts.app.clone(), compat_socket: opts.compat_socket.clone(), guard: Mutex::new(Some(guard)), compat: Mutex::new(None) }));
    match core_instance::acquire(&opts.data_dir)? {
        Outcome::Owner(_) if legacy() => Ok(InstanceStart::LegacyRunning),
        Outcome::Owner(guard) => Ok(own(guard)),
        Outcome::Other(_) if opts.no_single => Ok(InstanceStart::InUse),
        Outcome::Other(peer) => {
            let legacy = legacy();
            for opened in all_opened(&opts.args) {
                match core_instance::second_instance(&peer, &opts.app, &opened, legacy, ask_quit) {
                    Second::Done => {}
                    Second::Proceed(guard) => return Ok(own(guard)),
                    Second::Declined => return Ok(InstanceStart::Declined),
                    Second::NotResponding => return Ok(InstanceStart::NotResponding),
                    Second::LegacyRunning => return Ok(InstanceStart::LegacyRunning),
                }
            }
            Ok(InstanceStart::Done)
        }
    }
}

fn all_opened(args: &[String]) -> Vec<Opened> {
    let is_link = |a: &str| is_link(a);
    let args = core_instance::compat::filter_args(args, &is_link);
    let links: Vec<Opened> = args.iter().filter(|a| is_link(a)).map(|a| Opened::Link(a.clone())).collect();
    if links.is_empty() {
        return vec![core_instance::opened_from(&args, &is_link)];
    }
    let skip = links.len().saturating_sub(crate::links::QUEUE_MAX);
    links.into_iter().skip(skip).collect()
}

pub fn is_link(arg: &str) -> bool {
    crate::links::parse(arg, cfg!(windows)).is_some() || crate::links::is_session_url(arg)
}

pub type QuitAsk = Arc<dyn Fn(Duration) -> bool + Send + Sync>;

struct Ctl {
    core: Weak<HostCore>,
    sink: CtlSink,
    headless: bool,
    quit_ask: Option<QuitAsk>,
}

impl Ctl {
    fn with_core(core: &Arc<HostCore>, sink: CtlSink) -> Ctl {
        Ctl { core: Arc::downgrade(core), sink, headless: false, quit_ask: None }
    }

    fn headless(sink: CtlSink, quit_ask: Option<QuitAsk>) -> Ctl {
        Ctl { core: Weak::new(), sink, headless: true, quit_ask }
    }
}

impl Handler for Ctl {
    fn quit(&self, _reason: &str, timeout: Duration) -> bool {
        if self.headless {
            let agreed = self.quit_ask.as_ref().is_none_or(|ask| ask(timeout.min(QUIT_ANSWER_MAX)));
            if agreed {
                (self.sink)(CtlEvent::Quit);
            }
            return agreed;
        }
        let Some(core) = self.core.upgrade() else { return false };
        if core.quitting.load(Ordering::SeqCst) {
            return true;
        }
        let (tx, rx) = mpsc::channel();
        let sink = self.sink.clone();
        let asked = core.confirm_quit(move |ok| {
            if ok {
                sink(CtlEvent::Quit);
            }
            let _ = tx.send(ok);
        });
        asked && rx.recv_timeout(timeout.min(QUIT_ANSWER_MAX)).unwrap_or(false)
    }

    fn link(&self, url: &str) {
        if self.headless {
            (self.sink)(CtlEvent::Link(url.to_owned()));
            return;
        }
        let Some(core) = self.core.upgrade() else { return };
        crate::links::handle(&core, url);
        (self.sink)(CtlEvent::Link(url.to_owned()));
    }

    fn show(&self) {
        if self.headless {
            (self.sink)(CtlEvent::Show);
            return;
        }
        let Some(core) = self.core.upgrade() else { return };
        core.ui().show_main();
        (self.sink)(CtlEvent::Show);
    }
}

#[cfg(unix)]
fn forward(ctl: &Ctl, args: Vec<String>) {
    let links: Vec<&String> = args.iter().filter(|a| a.as_str() != HIDDEN_ARG).collect();
    if !links.is_empty() {
        links.into_iter().for_each(|url| ctl.link(url));
    } else if args.is_empty() {
        ctl.show();
    }
}

#[cfg(unix)]
fn hold_compat(path: &Path, ctl: Arc<Ctl>) -> Option<Box<dyn Send>> {
    use core_instance::compat::unix::{hold, Hold};
    use core_instance::compat::Inbox;
    let inbox = Arc::new(Inbox::new(Box::new(is_link), Box::new(move |args| forward(&ctl, args))));
    match hold(path, inbox) {
        Ok(Hold::Held(listener)) => Some(Box::new(listener)),
        Ok(Hold::LegacyRunning) => {
            eprintln!("[host] instance: Tauri 4.x socket already served");
            None
        }
        Err(e) => {
            eprintln!("[host] instance compat: {e}");
            None
        }
    }
}

#[cfg(not(unix))]
fn hold_compat(_path: &Path, _ctl: Arc<Ctl>) -> Option<Box<dyn Send>> {
    None
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Instance {
    pub fn data_dir(&self) -> &Path {
        &self.dir
    }

    pub fn is_published(&self) -> bool {
        lock(&self.guard).as_ref().is_some_and(Guard::is_published)
    }

    pub fn is_held(&self) -> bool {
        lock(&self.guard).is_some()
    }

    pub fn compat_held(&self) -> bool {
        lock(&self.compat).is_some()
    }

    pub fn publish(&self, core: &Arc<HostCore>, sink: CtlSink) -> io::Result<()> {
        let mut slot = lock(&self.guard);
        let Some(guard) = slot.as_mut() else { return Err(io::Error::other("instance released")) };
        if guard.is_published() {
            return Ok(());
        }
        self.publish_ctl(guard, Arc::new(Ctl::with_core(core, sink)))
    }

    pub fn publish_headless(&self, sink: CtlSink, quit_ask: Option<QuitAsk>) -> io::Result<()> {
        let mut slot = lock(&self.guard);
        let Some(guard) = slot.as_mut() else { return Err(io::Error::other("instance released")) };
        if guard.is_published() {
            return Ok(());
        }
        self.publish_ctl(guard, Arc::new(Ctl::headless(sink, quit_ask)))
    }

    fn publish_ctl(&self, guard: &mut Guard, ctl: Arc<Ctl>) -> io::Result<()> {
        guard.publish(self.app.clone(), ctl.clone())?;
        if let Some(path) = &self.compat_socket {
            *lock(&self.compat) = hold_compat(path, ctl);
        }
        Ok(())
    }

    pub fn release(&self) {
        lock(&self.compat).take();
        lock(&self.guard).take();
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        self.release();
    }
}

#[cfg(test)]
mod tests;
