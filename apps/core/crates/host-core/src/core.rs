use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use core_desk::Desk;
use core_serve::config::ServeConfig;
use serde_json::Value;

use crate::appearance;
use crate::ask::AskTable;
use crate::desk_wire::{goes_to_remote, goes_to_serve, EmitHook, HostCall, RUN_EVENT};
use crate::effects::{NullEffects, UiEffects};
use crate::episodes::EpisodeQueue;
use crate::hosts::{HostBridge, HostsState, NullBridge};
use crate::mcp::McpSlot;
use crate::pty::{app_origins, PtyHost};
use crate::serve::Serve;
use crate::strings::{strings, Strings};
use crate::sync::lock;
use crate::ui::{HostUi, NullUi, Target};
use crate::workspace::{NullWorkspace, PageWorkspace, RoutedWorkspace, WorkspaceHost};

pub const APPEARANCE_FILE: &str = "shell-appearance.json";
pub const PTY_LOG: &str = "pty.log";
const LINKS_PER_WINDOW: usize = 10;
const LINK_WINDOW: Duration = Duration::from_secs(60);
const DESK_CLOSE_MAX: Duration = Duration::from_secs(5);

type Hook = Box<dyn FnOnce() + Send>;

pub struct HostConfig {
    pub version: String,
    pub serve: ServeConfig,
    pub data_dir: PathBuf,
    pub core_bin: PathBuf,
    pub port: u16,
    pub app_key: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BootError {
    PortInUse,
    Start(String),
}

impl std::fmt::Display for BootError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BootError::PortInUse => f.write_str("port in use"),
            BootError::Start(why) => write!(f, "start failed: {why}"),
        }
    }
}

impl std::error::Error for BootError {}

pub enum ShellKind {
    Page(Arc<dyn WorkspaceHost>),
    Native(Arc<dyn UiEffects>),
}

pub struct HostCore {
    pub version: String,
    pub serve_cfg: ServeConfig,
    pub data_dir: PathBuf,
    pub core_bin: PathBuf,
    pub port: u16,
    pub key: String,
    pub origin: String,
    pub look: Mutex<appearance::Store>,
    pub quitting: AtomicBool,
    pub stopped: AtomicBool,
    native: AtomicBool,
    asks: AskTable,
    link_times: Mutex<Vec<Instant>>,
    ui: OnceLock<Arc<dyn HostUi>>,
    workspace: OnceLock<Arc<dyn WorkspaceHost>>,
    effects: OnceLock<Arc<dyn UiEffects>>,
    desk: OnceLock<Desk>,
    host: OnceLock<HostCall>,
    on_emit: OnceLock<EmitHook>,
    pub(crate) mcp: McpSlot,
    pub(crate) mcp_on: AtomicBool,
    pub pty: PtyHost,
    pub serve: Mutex<Option<Serve>>,
    pub(crate) episodes: EpisodeQueue,
    pub(crate) hosts: HostsState,
    me: Weak<HostCore>,
    bridge: OnceLock<Arc<dyn HostBridge>>,
    page: OnceLock<Arc<PageWorkspace>>,
    pub(crate) service: OnceLock<Arc<crate::workspace::WorkspaceService>>,
    pub(crate) services: OnceLock<Arc<crate::services::Services>>,
    pub(crate) adopt: OnceLock<Arc<crate::adopt::Adopter>>,
    pub(crate) life: crate::lifecycle::LifeState,
    pub(crate) attention: Mutex<crate::attention::Attention>,
    pub(crate) menu_toasts: OnceLock<crate::menu_toast::MenuToasts>,
    pub(crate) links: crate::links::LinkGate,
    pub tray_waiting: crate::tray_waiting::TrayWaiting,
    pub(crate) remote: OnceLock<crate::remote::Remote>,
    pub(crate) preview: OnceLock<crate::preview::Preview>,
    pub(crate) disk: crate::disk::DiskSlots,
    prefs: OnceLock<Arc<core_prefs::Prefs>>,
    web_token: OnceLock<String>,
    vm: OnceLock<Arc<crate::frames::VmHandle>>,
    pub(crate) term_board: Arc<crate::term_hub::TermBoard>,
    pub(crate) term_hub: OnceLock<Arc<crate::term_hub::TermHub>>,
    before_stop: Mutex<Vec<Hook>>,
    at_stop: Mutex<Vec<Hook>>,
}

impl HostCore {
    pub fn prepare(cfg: HostConfig) -> Result<Arc<HostCore>, BootError> {
        let _ = std::fs::create_dir_all(&cfg.data_dir);
        crate::log::install(&cfg.data_dir, &cfg.version);
        let look = appearance::Store::open(cfg.data_dir.join(APPEARANCE_FILE));
        let origin = format!("http://127.0.0.1:{}", cfg.port);
        let pty_log = cfg.data_dir.join(PTY_LOG);
        Ok(Arc::new_cyclic(|me| HostCore {
            pty: PtyHost::new(me.clone(), cfg.core_bin.clone(), app_origins(&origin), cfg.version.clone(), pty_log),
            serve: Mutex::new(None),
            episodes: EpisodeQueue::default(),
            hosts: HostsState::default(),
            me: me.clone(),
            bridge: OnceLock::new(),
            page: OnceLock::new(),
            life: Default::default(),
            attention: Mutex::default(),
            menu_toasts: OnceLock::new(),
            links: Default::default(),
            tray_waiting: Default::default(),
            remote: OnceLock::new(),
            preview: OnceLock::new(),
            disk: Default::default(),
            term_board: Default::default(),
            term_hub: OnceLock::new(),
            origin,
            version: cfg.version,
            serve_cfg: cfg.serve,
            data_dir: cfg.data_dir,
            core_bin: cfg.core_bin,
            port: cfg.port,
            key: cfg.app_key,
            look: Mutex::new(look),
            quitting: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            native: AtomicBool::new(false),
            asks: AskTable::default(),
            link_times: Mutex::new(Vec::new()),
            ui: OnceLock::new(),
            workspace: OnceLock::new(),
            service: OnceLock::new(),
            services: OnceLock::new(),
            adopt: OnceLock::new(),
            effects: OnceLock::new(),
            desk: OnceLock::new(),
            host: OnceLock::new(),
            on_emit: OnceLock::new(),
            mcp: McpSlot::default(),
            mcp_on: AtomicBool::new(false),
            prefs: OnceLock::new(),
            web_token: OnceLock::new(),
            vm: OnceLock::new(),
            before_stop: Mutex::new(Vec::new()),
            at_stop: Mutex::new(Vec::new()),
        }))
    }

    pub fn attach(self: &Arc<Self>, ui: Arc<dyn HostUi>, shell: ShellKind) {
        if self.ui.set(ui).is_err() {
            eprintln!("[host] attach: ui already attached");
            return;
        }
        match shell {
            ShellKind::Page(workspace) => {
                let _ = self.workspace.set(workspace);
                let _ = self.effects.set(Arc::new(NullEffects));
            }
            ShellKind::Native(effects) => {
                let _ = self.effects.set(effects);
                let _ = self.workspace.set(Arc::new(RoutedWorkspace::for_core(Arc::downgrade(self))));
                self.native.store(true, Ordering::SeqCst);
            }
        }
    }

    pub fn ui(&self) -> Arc<dyn HostUi> {
        self.ui.get().cloned().unwrap_or_else(|| Arc::new(NullUi))
    }

    pub fn workspace(&self) -> Arc<dyn WorkspaceHost> {
        self.workspace.get().cloned().unwrap_or_else(|| Arc::new(NullWorkspace))
    }

    pub fn effects(&self) -> Arc<dyn UiEffects> {
        self.effects.get().cloned().unwrap_or_else(|| Arc::new(NullEffects))
    }

    pub fn is_native(&self) -> bool {
        self.native.load(Ordering::SeqCst)
    }

    pub fn set_bridge(&self, bridge: Arc<dyn HostBridge>) {
        if self.bridge.set(bridge).is_err() {
            eprintln!("[host] bridge already set");
        }
    }

    pub fn bridge(&self) -> Arc<dyn HostBridge> {
        self.bridge.get().cloned().unwrap_or_else(|| Arc::new(NullBridge))
    }

    pub fn use_page(&self, page: Arc<PageWorkspace>) {
        let _ = self.page.set(page);
    }

    pub fn page(&self) -> Option<Arc<PageWorkspace>> {
        self.page.get().cloned()
    }

    pub fn use_prefs(&self, prefs: Arc<core_prefs::Prefs>) {
        let _ = self.prefs.set(prefs.clone());
        self.vm().bind_tree_prefs(prefs);
    }

    pub fn prefs(&self) -> Option<Arc<core_prefs::Prefs>> {
        self.prefs.get().cloned()
    }

    pub fn web_token(&self) -> &str {
        self.web_token.get_or_init(|| crate::config::random_hex(32))
    }

    pub fn vm(&self) -> Arc<crate::frames::VmHandle> {
        self.vm.get_or_init(|| Arc::new(crate::frames::VmHandle::new(self.term_board.clone()))).clone()
    }

    pub(crate) fn arc(&self) -> Option<Arc<HostCore>> {
        self.me.upgrade()
    }

    pub(crate) fn weak(&self) -> Weak<HostCore> {
        self.me.clone()
    }

    pub fn disk_map(&self) -> Option<Arc<crate::disk::map::DiskMap>> {
        self.disk.map.get().cloned()
    }

    pub fn remote(&self) -> Option<&crate::remote::Remote> {
        self.remote.get()
    }

    pub fn preview(&self) -> Option<&crate::preview::Preview> {
        self.preview.get()
    }

    pub fn locale(&self) -> String {
        lock(&self.look).locale().to_owned()
    }

    pub(crate) fn install_desk(&self, desk: Desk, host: HostCall, on_emit: EmitHook) {
        if self.desk.set(desk).is_err() {
            eprintln!("[host] desk already wired");
            return;
        }
        let _ = self.host.set(host);
        let _ = self.on_emit.set(on_emit);
    }

    pub fn desk(&self) -> Option<&Desk> {
        self.desk.get()
    }

    pub fn host_call(&self, caller: Option<&str>, method: &str, params: &Value) -> Result<Value, String> {
        match self.host.get() {
            Some(host) => host(caller, method, params),
            None => Err(format!("no host for {method}")),
        }
    }

    pub fn emit(&self, event: &str, payload: Value) {
        if goes_to_remote(event) {
            if let Some(hook) = self.on_emit.get() {
                hook(event, &payload);
            }
            if event == RUN_EVENT {
                crate::hosts::telegram::on_run_event(self, &payload);
                self.run_event_to_service(&payload);
            }
        }
        if goes_to_serve(event, &payload, self.serve_cfg.toast_native()) {
            self.post_to_serve(&payload);
        }
        if event == core_desk::agent_status::watch::EVENT {
            self.status_event_to_service(&payload);
        }
        if event == crate::services::ci::EVENT && self.is_native() {
            if let Some(me) = self.arc() {
                crate::services::ci::on_event(&me, &payload);
            }
        }
        self.ui().emit(Target::Pages, event, payload);
    }

    pub fn asks(&self) -> &AskTable {
        &self.asks
    }

    pub fn t(&self) -> &'static Strings {
        strings(lock(&self.look).locale())
    }

    pub fn take_link_slot(&self, now: Instant) -> bool {
        take_slot(&mut lock(&self.link_times), now, LINKS_PER_WINDOW, LINK_WINDOW)
    }

    pub fn before_stop(&self, hook: impl FnOnce() + Send + 'static) {
        lock(&self.before_stop).push(Box::new(hook));
    }

    pub fn at_stop(&self, step: impl FnOnce() + Send + 'static) {
        lock(&self.at_stop).push(Box::new(step));
    }

    fn close_desk(&self) {
        let Some(me) = self.arc().filter(|c| c.desk.get().is_some()) else { return };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if let Some(desk) = me.desk.get() {
                desk.close();
            }
            drop(me);
            let _ = tx.send(());
        });
        if rx.recv_timeout(DESK_CLOSE_MAX).is_err() {
            eprintln!("[host] desk close did not finish in {DESK_CLOSE_MAX:?}");
        }
    }

    pub fn shutdown(&self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        let hooks = std::mem::take(&mut *lock(&self.before_stop));
        for hook in hooks {
            hook();
        }
        self.close_desk();
        let steps = std::mem::take(&mut *lock(&self.at_stop));
        for step in steps {
            step();
        }
        self.pty.stop();
        self.stop_serve();
    }
}

pub fn take_slot(times: &mut Vec<Instant>, now: Instant, max: usize, window: Duration) -> bool {
    times.retain(|t| now.duration_since(*t) < window);
    if times.len() >= max {
        return false;
    }
    times.push(now);
    true
}

#[cfg(test)]
mod tests;
