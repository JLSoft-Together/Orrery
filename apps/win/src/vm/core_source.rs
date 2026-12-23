use super::channels::{ChannelError, Channels, Reply};
use super::commands::CoreCommand;
use super::core_feed::Feeder;
use super::dev_core::{backoff, spans_since};
use super::sequencer::{FrameSequencer, Verdict};
use super::touched::Touched;
use super::source::{Conn, SessionSource, SourceMsg};
use async_channel::{Receiver, Sender};
use host_core::facade::{self, BootError, BootOptions, Frame, HostConfig, HostCore, HostUi, ObserveGuard, TermHub, UiEffects, VmHandle, VmView};
use parking_lot::{Condvar, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct CoreSlot {
    core: OnceLock<Arc<HostCore>>,
    hub: OnceLock<Arc<TermHub>>,
    guards: Mutex<Vec<ObserveGuard>>,
    flags: Mutex<super::notify_sync::Flags>,
    stopped: AtomicBool,
    ready: Mutex<bool>,
    wake: Condvar,
}

impl CoreSlot {
    pub fn new() -> Arc<CoreSlot> {
        Arc::new(CoreSlot::default())
    }

    pub fn core(&self) -> Option<&Arc<HostCore>> {
        self.core.get()
    }

    pub fn hub(&self) -> Option<Arc<TermHub>> {
        let core = self.core.get().filter(|_| !self.stopped())?;
        Some(self.hub.get_or_init(|| facade::term_hub(core)).clone())
    }

    pub fn wait_hub(&self, max: Duration) -> Option<Arc<TermHub>> {
        self.wait_ready(max);
        self.hub()
    }

    pub fn wait_ready(&self, max: Duration) -> Option<&Arc<HostCore>> {
        let deadline = Instant::now() + max;
        let mut ready = self.ready.lock();
        while !*ready && !self.stopped() {
            if self.wake.wait_until(&mut ready, deadline).timed_out() {
                break;
            }
        }
        drop(ready);
        self.core.get().filter(|_| !self.stopped())
    }

    pub fn set_flags(&self, flags: super::notify_sync::Flags) {
        let mut held = self.flags.lock();
        *held = flags;
        self.write_flags(&held);
    }

    fn write_flags(&self, flags: &[(String, bool)]) {
        if let Some(core) = self.core.get().filter(|_| !self.stopped())
            && !facade::app_flags_set(core, flags)
        {
            eprintln!("orrery-win: settings switches not stored in the core");
        }
    }

    fn mark_ready(&self) {
        *self.ready.lock() = true;
        self.wake.notify_all();
    }

    pub fn stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    pub fn shutdown(&self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        self.guards.lock().clear();
        if let Some(core) = self.core.get() {
            facade::vm(core).stop();
            host_core::disk::stop(core);
            facade::shutdown(core);
        }
        self.mark_ready();
    }
}

pub struct CoreChannels {
    slot: Arc<CoreSlot>,
}

impl CoreChannels {
    pub fn new(slot: Arc<CoreSlot>) -> CoreChannels {
        CoreChannels { slot }
    }
}

impl Channels for CoreChannels {
    fn call(&self, channel: &str, args: &[serde_json::Value]) -> Reply {
        let core = self.slot.wait_ready(Duration::from_secs(5)).ok_or(ChannelError::Offline)?;
        host_core::ipc::dispatch(core, host_core::ipc::CallerPage::Main, channel, args).map_err(ChannelError::from_text)
    }
}

pub struct CoreSource {
    slot: Arc<CoreSlot>,
    ui: Arc<dyn HostUi>,
    fx: Arc<dyn UiEffects>,
    commands: Option<Receiver<CoreCommand>>,
    options: BootOptions,
    lookup: Option<Lookup>,
    locale: Option<String>,
}

pub type Lookup = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

pub fn host_config() -> Result<HostConfig, String> {
    host_config_with(&super::core_env::lookup)
}

pub fn host_config_with(get: &dyn Fn(&str) -> Option<String>) -> Result<HostConfig, String> {
    use super::core_env::{app_support, current, is_release, shield, shield_keyring};
    let (id, release, base) = (current(), is_release(), app_support());
    if let Some(service) = shield_keyring(id, release, get) {
        host_core::legacy::isolate_keyring(&service);
    }
    facade::config_from(host_core::channel::version(), &[], &|k| shield(id, release, get, &base, k))
}

pub type Resync = Arc<dyn Fn() + Send + Sync>;

pub fn sink(tx: Sender<SourceMsg>, resync: Resync) -> Box<dyn Fn(Frame) + Send + Sync> {
    let state = Mutex::new((Feeder::default(), FrameSequencer::default()));
    Box::new(move |frame| {
        let mut guard = state.lock();
        let f = &frame.frame;
        match guard.1.check(f.full, f.rev.0, f.base_rev.0) {
            Verdict::Drop => return,
            Verdict::Gap => {
                drop(guard);
                resync();
                return;
            }
            Verdict::Apply => {}
        }
        let touched = Touched::of(&f.changes, f.full);
        let out = guard.0.convert(&frame);
        drop(guard);
        if !out.events.is_empty() {
            let _ = tx.try_send(SourceMsg::Events(out.events));
        }
        if !out.host.is_empty() {
            let _ = tx.try_send(SourceMsg::Host(Box::new(out.host)));
        }
        if !touched.is_empty() {
            let _ = tx.try_send(SourceMsg::Touched(touched));
        }
    })
}

pub fn resync_of(vm: &Arc<VmHandle>) -> Resync {
    let vm = vm.clone();
    Arc::new(move || {
        let vm = vm.clone();
        let _ = std::thread::Builder::new().name("orrery-vm-resync".into()).spawn(move || {
            if let Err(e) = vm.send(r#"{"type":"resync"}"#) {
                eprintln!("orrery-win: resync: {e}");
            }
        });
    })
}

fn send(vm: &VmHandle, cmd: &CoreCommand) {
    if let Err(e) = vm.send(&cmd.to_json()) {
        eprintln!("orrery-win: core command: {e}");
    }
}

impl CoreSource {
    pub fn new(slot: Arc<CoreSlot>, ui: Arc<dyn HostUi>, fx: Arc<dyn UiEffects>) -> CoreSource {
        CoreSource { slot, ui, fx, commands: None, options: BootOptions::default(), lookup: None, locale: None }
    }

    pub fn with_commands(mut self, rx: Receiver<CoreCommand>) -> CoreSource {
        self.commands = Some(rx);
        self
    }

    pub fn with_lookup(mut self, lookup: Lookup) -> CoreSource {
        self.lookup = Some(lookup);
        self
    }

    pub fn with_locale(mut self, locale: &str) -> CoreSource {
        self.locale = Some(locale.to_owned());
        self
    }

    pub fn with_options(mut self, options: BootOptions) -> CoreSource {
        self.options = options;
        self
    }

    pub fn headless(mut self) -> CoreSource {
        self.options = BootOptions::headless();
        self
    }

    fn boot(&self, tx: &Sender<SourceMsg>) -> Option<Arc<HostCore>> {
        let cfg = match &self.lookup {
            Some(get) => host_config_with(&**get),
            None => host_config(),
        };
        let core = match cfg.and_then(|cfg| facade::prepare(cfg).map_err(|e| e.to_string())) {
            Ok(core) => core,
            Err(e) => {
                eprintln!("orrery-win: core prepare: {e}");
                self.slot.mark_ready();
                let _ = tx.send_blocking(SourceMsg::Conn(Conn::Offline { retry_secs: 0 }));
                return None;
            }
        };
        crate::host::keychain::install_os(&core);
        crate::boot::first_run::import_prefs_on_start(&core);
        let _ = self.slot.core.set(core.clone());
        self.slot.write_flags(&self.slot.flags.lock());
        facade::attach(&core, self.ui.clone(), self.fx.clone());
        host_core::preview::ipc::install(&core);
        if let Some(locale) = &self.locale {
            let _ = host_core::ipc::dispatch(&core, host_core::ipc::CallerPage::Main, "ccm:locale", &[serde_json::json!(locale)]);
        }
        let mut attempt = 0u32;
        while !self.slot.stopped() {
            match facade::boot_with(&core, self.options) {
                Ok(()) => {
                    host_core::disk::start(&core);
                    if crate::vm::core_env::current() == crate::vm::core_env::Identity::Real && self.lookup.is_none() {
                        core.migrate_bridges();
                    }
                    self.slot.mark_ready();
                    return Some(core);
                }
                Err(e) => {
                    let wait = if e == BootError::PortInUse { backoff(attempt) } else { backoff(4) };
                    eprintln!("orrery-win: core boot: {e}");
                    attempt = attempt.saturating_add(1);
                    if tx.send_blocking(SourceMsg::Conn(Conn::Offline { retry_secs: wait })).is_err() {
                        return None;
                    }
                    std::thread::sleep(Duration::from_secs(wait));
                }
            }
        }
        None
    }

    fn run(self, tx: Sender<SourceMsg>) {
        if tx.send_blocking(SourceMsg::Conn(Conn::Connecting)).is_err() {
            return;
        }
        let Some(core) = self.boot(&tx) else { return };
        let vm = facade::vm(&core);
        if tx.send_blocking(SourceMsg::Conn(Conn::Live)).is_err() {
            return;
        }
        vm.start(sink(tx.clone(), resync_of(&vm)));
        *self.slot.guards.lock() = [VmView::Header, VmView::Rail, VmView::Inbox].into_iter().map(|v| vm.observe(v)).collect();
        send(&vm, &CoreCommand::ToolSpans { since: spans_since() });
        let Some(rx) = &self.commands else { return };
        while let Ok(cmd) = rx.recv_blocking() {
            if self.slot.stopped() {
                break;
            }
            send(&vm, &cmd);
        }
    }
}

impl SessionSource for CoreSource {
    fn start(self: Box<Self>, tx: Sender<SourceMsg>) {
        let spawned = std::thread::Builder::new().name("orrery-core-host".into()).spawn(move || self.run(tx));
        if let Err(e) = spawned {
            eprintln!("orrery-win: core thread: {e}");
        }
    }
}
