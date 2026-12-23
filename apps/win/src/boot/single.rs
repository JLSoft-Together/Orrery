use std::path::PathBuf;
use std::sync::OnceLock;

use ui_base::i18n::Args;

use super::tauri_compat;
use crate::os::OsEvent;
use crate::ui::i18n::{I18n, locale_from_env};

pub fn channel_for(debug: bool, build: &'static str) -> &'static str {
    if debug { "dev" } else { build }
}

#[cfg(feature = "host")]
pub fn channel_id() -> &'static str {
    channel_for(cfg!(debug_assertions), host_core::channel::Channel::current().id())
}

#[cfg(not(feature = "host"))]
pub fn channel_id() -> &'static str {
    channel_for(cfg!(debug_assertions), "stable")
}

pub const NO_SINGLE_ENV: &str = "ORRERY_E2E_NO_SINGLE";

#[derive(Debug, PartialEq, Eq)]
pub enum Boot {
    Run,
    Exit,
}

type Events = (async_channel::Sender<OsEvent>, async_channel::Receiver<OsEvent>);

fn channel() -> &'static Events {
    static C: OnceLock<Events> = OnceLock::new();
    C.get_or_init(async_channel::unbounded)
}

pub fn events() -> async_channel::Receiver<OsEvent> {
    channel().1.clone()
}

pub fn sender() -> async_channel::Sender<OsEvent> {
    channel().0.clone()
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(feature = "host")]
pub fn version() -> &'static str {
    host_core::channel::version()
}

#[cfg(not(feature = "host"))]
pub fn version() -> &'static str {
    VERSION
}

pub fn data_dir() -> PathBuf {
    crate::vm::core_env::data_dir()
}

pub const JUST_CLOSED: std::time::Duration = std::time::Duration::from_secs(15);

pub fn begin_close() {
    core_instance::begin_close(&data_dir());
}

pub fn just_closed() -> bool {
    core_instance::closed_within(&data_dir(), JUST_CLOSED)
}

pub fn no_single_gate(e2e_build: bool, isolated: bool, flag: Option<&str>) -> bool {
    e2e_build && isolated && flag == Some("1")
}

#[cfg(feature = "host")]
fn host_isolated() -> bool {
    host_core::config::e2e_isolated()
}

#[cfg(not(feature = "host"))]
fn host_isolated() -> bool {
    false
}

#[cfg(feature = "e2e")]
fn sandbox_isolated() -> bool {
    e2e_host::verify_sandbox(&data_dir(), &std::env::temp_dir()).is_ok()
}

#[cfg(not(feature = "e2e"))]
fn sandbox_isolated() -> bool {
    false
}

fn isolated() -> bool {
    host_isolated() || sandbox_isolated()
}

pub fn no_single() -> bool {
    no_single_gate(cfg!(feature = "e2e"), isolated(), std::env::var(NO_SINGLE_ENV).ok().as_deref())
}

#[cfg(feature = "host")]
fn agent_link(arg: &str) -> bool {
    host_core::links::parse(arg, cfg!(windows)).is_some()
}

#[cfg(not(feature = "host"))]
fn agent_link(arg: &str) -> bool {
    core_instance::compat::default_link(arg)
}

pub fn is_link(arg: &str) -> bool {
    crate::os::parse_session_url(arg).is_some() || crate::os::parse_adopt_url(arg).is_some() || agent_link(arg)
}

pub fn event_for_link(url: &str) -> Option<OsEvent> {
    crate::os::deeplink::link_event(url)
}

pub fn product_name(channel: &str) -> &'static str {
    if channel == "preview" { "Orrery Preview" } else { "Orrery" }
}

fn tr(key: &str, args: &[(&str, String)]) -> String {
    let a = args.iter().fold(Args::new(), |a, (k, v)| a.set(k, v));
    I18n::new(locale_from_env()).text(key, &a)
}

fn inform(key: &str) {
    crate::os::inform("Orrery", &tr(key, &[]));
}

fn legacy() -> bool {
    tauri_compat::enabled() && tauri_compat::legacy_running()
}

fn ask_switch(other_channel: &str) -> bool {
    crate::os::ask("Orrery", &tr("instance.switchAsk", &[("other", product_name(other_channel).to_owned())]), &tr("instance.switchOk", &[]), &tr("instance.switchCancel", &[]))
}

fn exit_with(key: &str) -> Boot {
    inform(key);
    Boot::Exit
}

#[cfg(feature = "e2e")]
mod forward;
#[cfg(feature = "e2e")]
pub use forward::{deliver_link, forward_second, forward_second_in};

#[cfg(feature = "host")]
mod backend {
    use std::sync::atomic::Ordering;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use host_core::facade::{CtlEvent, CtlSink, HostCore, Instance, InstanceOptions, InstanceStart, QuitAsk, instance_acquire};

    use super::*;
    use crate::vm::core_source::CoreSlot;

    const PUBLISH_WAIT: Duration = Duration::from_secs(120);

    fn held() -> &'static Mutex<Option<Box<Instance>>> {
        static G: Mutex<Option<Box<Instance>>> = Mutex::new(None);
        &G
    }

    fn quit_slot() -> &'static Mutex<Option<Arc<CoreSlot>>> {
        static G: Mutex<Option<Arc<CoreSlot>>> = Mutex::new(None);
        &G
    }

    pub fn quit_request(core: Option<Arc<HostCore>>, tx: async_channel::Sender<OsEvent>) {
        match core {
            Some(core) => {
                core.confirm_quit(move |ok| {
                    if ok {
                        let _ = tx.try_send(OsEvent::Quit);
                    }
                });
            }
            None => {
                let _ = tx.try_send(OsEvent::Quit);
            }
        }
    }

    pub fn request_quit() {
        let core = quit_slot().lock().ok().and_then(|g| g.as_ref().filter(|s| !s.stopped()).and_then(|s| s.core().cloned()));
        quit_request(core, sender());
    }

    pub fn publish_headless() {
        if no_single() {
            return;
        }
        let Ok(g) = held().lock() else { return };
        let Some(instance) = g.as_ref() else { return };
        if let Err(e) = instance.publish_headless(sink(), None) {
            eprintln!("orrery-win: instance ctl: {e}");
        }
        crate::os::deeplink::deliver_os(crate::os::deeplink::take_startup(), &sender());
        if tauri_compat::enabled() {
            tauri_compat::hold(sender(), Arc::new(|_| {}));
        }
    }

    #[cfg(feature = "e2e")]
    pub fn deliver(url: &str) {
        if let Some(core) = crate::window::visibility::live_core() {
            host_core::links::handle(&core, url);
        }
        if let Some(ev) = event_for_link(url) {
            let _ = sender().try_send(ev);
        }
    }

    pub fn event_for_ctl(ev: CtlEvent) -> Option<OsEvent> {
        match ev {
            CtlEvent::Show => Some(OsEvent::ShowMain),
            CtlEvent::Link(url) => event_for_link(&url),
            CtlEvent::Quit => Some(OsEvent::Quit),
        }
    }

    fn sink() -> CtlSink {
        let tx = sender();
        Arc::new(move |ev| {
            if let Some(ev) = event_for_ctl(ev) {
                let _ = tx.try_send(ev);
            }
        })
    }

    pub fn start(args: &[String]) -> Boot {
        let dir = data_dir();
        let mut opts = InstanceOptions::new(dir.clone(), channel_id(), VERSION, args.to_vec(), legacy());
        opts.no_single = no_single();
        match instance_acquire(&opts, &|h| ask_switch(&h.channel)) {
            Err(e) => {
                eprintln!("orrery-win: instance lock {}: {e}", dir.display());
                Boot::Run
            }
            Ok(InstanceStart::Owner(instance)) => {
                if let Ok(mut g) = held().lock() {
                    *g = Some(instance);
                }
                Boot::Run
            }
            Ok(InstanceStart::Done) => Boot::Exit,
            Ok(InstanceStart::Declined) => exit_with("instance.notQuit"),
            Ok(InstanceStart::NotResponding) => exit_with("instance.notResponding"),
            Ok(InstanceStart::LegacyRunning) => exit_with("instance.legacy"),
            Ok(InstanceStart::InUse) => {
                eprintln!("orrery-win: data dir {} already in use", dir.display());
                Boot::Exit
            }
        }
    }

    pub fn publish(slot: &Arc<CoreSlot>) {
        if let Ok(mut g) = quit_slot().lock() {
            *g = Some(slot.clone());
        }
        if no_single() {
            return;
        }
        let slot = slot.clone();
        let spawned = std::thread::Builder::new().name("instance-publish".into()).spawn(move || {
            if let Some(Err(e)) = held().lock().ok().and_then(|g| g.as_ref().map(|i| i.publish_headless(slot_sink(&slot), Some(quit_ask(&slot))))) {
                eprintln!("orrery-win: instance ctl: {e}");
            }
            if tauri_compat::enabled() {
                let links = slot.clone();
                tauri_compat::hold(sender(), Arc::new(move |url| core_link(&links, url.to_owned(), || {})));
            }
            if slot.wait_ready(PUBLISH_WAIT).is_none() {
                eprintln!("orrery-win: startup links: core not ready");
            }
            for url in crate::os::deeplink::deliver_os(crate::os::deeplink::take_startup(), &sender()) {
                core_link(&slot, url, || {});
            }
        });
        if let Err(e) = spawned {
            eprintln!("orrery-win: instance publish thread: {e}");
        }
    }

    fn core_link(slot: &Arc<CoreSlot>, url: String, then: impl FnOnce() + Send + 'static) {
        let slot = slot.clone();
        let spawned = std::thread::Builder::new().name("instance-link".into()).spawn(move || {
            match slot.wait_ready(PUBLISH_WAIT) {
                Some(core) => host_core::links::handle(core, &url),
                None => eprintln!("orrery-win: link dropped: core not ready"),
            }
            then();
        });
        if let Err(e) = spawned {
            eprintln!("orrery-win: instance link thread: {e}");
        }
    }

    pub fn slot_sink(slot: &Arc<CoreSlot>) -> CtlSink {
        let (slot, next) = (slot.clone(), sink());
        Arc::new(move |ev| match ev {
            CtlEvent::Link(url) => {
                let next = next.clone();
                core_link(&slot, url.clone(), move || next(CtlEvent::Link(url)));
            }
            other => next(other),
        })
    }

    pub fn quit_ask(slot: &Arc<CoreSlot>) -> QuitAsk {
        let slot = slot.clone();
        Arc::new(move |max| {
            let Some(core) = slot.core().filter(|c| !slot.stopped() && !c.quitting.load(Ordering::SeqCst)) else { return true };
            let (tx, rx) = std::sync::mpsc::channel();
            let asked = core.confirm_quit(move |ok| {
                if tx.send(ok).is_err() && ok {
                    let _ = sender().try_send(OsEvent::Quit);
                }
            });
            asked && rx.recv_timeout(max).unwrap_or(false)
        })
    }

    pub fn release() {
        tauri_compat::release();
        if let Ok(mut g) = held().lock() {
            g.take();
        }
    }
}

#[cfg(not(feature = "host"))]
#[path = "single/plain.rs"]
mod backend;

#[cfg(feature = "host")]
pub use backend::publish_headless;
pub use backend::{publish, release, request_quit};

pub fn start(args: &[String]) -> Boot {
    backend::start(args)
}

#[cfg(test)]
mod tests;
