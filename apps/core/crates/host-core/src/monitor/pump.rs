use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use core_http::ClientMessage;
use core_serve::TrustedTap;
use core_store::ServerMessage;
use core_vm::client::{Client, Focus, Received};
use core_vm::entities::terminal_order;
use core_vm::derive::inbox::InboxItem;
use core_vm::derive::usage::UsageView;
use core_vm::frame::{Changes, DerivedView, Frame, FrameSink, Rev, SliceMask, VmSnapshot};

use super::derived::{Derived, DerivedOut, Trigger};
use super::inputs::VmInputs;
use super::rail_feed::RailFrame;
use super::source::{Listener, PumpSource, VmError};
use crate::sync::lock;

pub const CHANNEL_CAPACITY: usize = 4096;
const IDLE_WAIT_MS: u64 = 1_000;

#[derive(Clone)]
pub struct PumpConfig {
    pub capacity: usize,
    pub inputs: Arc<VmInputs>,
}

impl Default for PumpConfig {
    fn default() -> Self {
        PumpConfig { capacity: CHANNEL_CAPACITY, inputs: Arc::default() }
    }
}

#[derive(Debug, Clone)]
pub struct VmFrame {
    pub frame: Frame,
    pub rail: Option<RailFrame>,
    pub tree: Option<Arc<core_vm::derive::rail_tree::RailTree>>,
    pub status_bar: Option<Arc<Vec<core_vm::derive::statusbar::Cell>>>,
    pub inbox: Option<Arc<Vec<InboxItem>>>,
    pub usage: Option<Arc<UsageView>>,
    pub snapshot: Arc<VmSnapshot>,
}

impl PartialEq for VmFrame {
    fn eq(&self, other: &VmFrame) -> bool {
        self.frame == other.frame && self.rail == other.rail && self.tree == other.tree && self.status_bar == other.status_bar && self.inbox == other.inbox && self.usage == other.usage && Arc::ptr_eq(&self.snapshot, &other.snapshot)
    }
}

pub trait VmSink: Send + Sync {
    fn on_vm_frame(&self, frame: VmFrame);
}

impl<T: FrameSink + ?Sized> VmSink for T {
    fn on_vm_frame(&self, frame: VmFrame) {
        self.on_frame(frame.frame);
    }
}

enum Input {
    Msg(Arc<ServerMessage>),
    Wake,
}

#[derive(Default)]
struct Control {
    focus: Option<Focus>,
    visible: Option<bool>,
    resync: bool,
}

struct Shared {
    snapshot: RwLock<Arc<VmSnapshot>>,
    control: Mutex<Control>,
    inputs: Arc<VmInputs>,
    lost: AtomicU64,
    stop: AtomicBool,
    frames: AtomicU64,
}

fn wall_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn listener(tx: SyncSender<Input>, shared: Arc<Shared>) -> Listener {
    Arc::new(move |m| {
        if tx.try_send(Input::Msg(m)).is_err() {
            shared.lost.fetch_add(1, Ordering::SeqCst);
        }
    })
}

pub struct ObserveGuard {
    inputs: Arc<VmInputs>,
    view: DerivedView,
}

impl ObserveGuard {
    pub fn new(inputs: Arc<VmInputs>, view: DerivedView) -> ObserveGuard {
        inputs.observe(view);
        ObserveGuard { inputs, view }
    }
}

impl Drop for ObserveGuard {
    fn drop(&mut self) {
        self.inputs.unobserve(self.view);
    }
}

pub struct Pump {
    shared: Arc<Shared>,
    tx: SyncSender<Input>,
    source: Arc<dyn PumpSource>,
    thread: Option<JoinHandle<()>>,
    guard: Option<Box<dyn Send>>,
}

impl Pump {
    pub fn start(tap: TrustedTap, sink: Arc<dyn VmSink>, config: PumpConfig) -> Pump {
        Pump::with_source(Arc::new(tap), sink, config)
    }

    pub fn with_source(source: Arc<dyn PumpSource>, sink: Arc<dyn VmSink>, config: PumpConfig) -> Pump {
        let (tx, rx) = sync_channel(config.capacity.max(1));
        let inputs = config.inputs.clone();
        let waker_tx = tx.clone();
        inputs.set_waker(Some(Arc::new(move || {
            let _ = waker_tx.try_send(Input::Wake);
        })));
        let shared = Arc::new(Shared {
            snapshot: RwLock::new(Arc::new(VmSnapshot::default())),
            control: Mutex::new(Control::default()),
            inputs,
            lost: AtomicU64::new(0),
            stop: AtomicBool::new(false),
            frames: AtomicU64::new(0),
        });
        let (initial, guard) = source.attach(listener(tx.clone(), shared.clone()));
        let worker = Worker {
            client: Client::default(),
            source: source.clone(),
            sink,
            shared: shared.clone(),
            started: Instant::now(),
            rev: 0,
            stale: false,
            order: Vec::new(),
            derived: Derived::default(),
        };
        let thread = std::thread::Builder::new().name("orrery-vm-pump".into()).spawn(move || worker.run(initial, rx)).ok();
        Pump { shared, tx, source, thread, guard: Some(guard) }
    }

    pub fn snapshot(&self) -> Arc<VmSnapshot> {
        self.shared.snapshot.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn frames(&self) -> u64 {
        self.shared.frames.load(Ordering::SeqCst)
    }

    fn wake(&self) {
        let _ = self.tx.try_send(Input::Wake);
    }

    pub fn set_focus(&self, terminal: Option<&str>, agent: Option<&str>) {
        lock(&self.shared.control).focus = Some(Focus { terminal: terminal.map(str::to_string), agent: agent.map(str::to_string) });
        self.wake();
    }

    pub fn set_visible(&self, visible: bool) {
        lock(&self.shared.control).visible = Some(visible);
        self.wake();
    }

    pub fn observe(&self, view: DerivedView) -> ObserveGuard {
        ObserveGuard::new(self.shared.inputs.clone(), view)
    }

    pub fn observed(&self, view: DerivedView) -> bool {
        self.shared.inputs.observed(view)
    }

    pub fn inputs(&self) -> &Arc<VmInputs> {
        &self.shared.inputs
    }

    pub fn send(&self, m: ClientMessage) -> Result<(), VmError> {
        if self.shared.stop.load(Ordering::SeqCst) || self.thread.is_none() {
            return Err(VmError::Stopped);
        }
        if m == ClientMessage::Resync {
            lock(&self.shared.control).resync = true;
            self.wake();
            return Ok(());
        }
        let value = serde_json::to_value(&m).map_err(|_| VmError::Invalid)?;
        self.source.send(value, listener(self.tx.clone(), self.shared.clone()))
    }

    pub fn stop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.inputs.set_waker(None);
        self.wake();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.guard = None;
    }
}

impl Drop for Pump {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Worker {
    client: Client,
    source: Arc<dyn PumpSource>,
    sink: Arc<dyn VmSink>,
    shared: Arc<Shared>,
    started: Instant,
    rev: u64,
    stale: bool,
    order: Vec<Arc<str>>,
    derived: Derived,
}

impl Worker {
    fn now(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    fn run(mut self, initial: ServerMessage, rx: Receiver<Input>) {
        self.handle(&initial);
        while !self.shared.stop.load(Ordering::SeqCst) {
            self.take_control();
            if self.shared.lost.swap(0, Ordering::SeqCst) > 0 {
                self.on_lost();
            }
            if self.client.due().is_some_and(|due| due <= self.now()) {
                self.flush();
                continue;
            }
            self.refresh();
            let wait = self.client.due().map_or(IDLE_WAIT_MS, |due| due.saturating_sub(self.now()).max(1));
            match rx.recv_timeout(Duration::from_millis(wait)) {
                Ok(Input::Msg(m)) => self.handle(&m),
                Ok(Input::Wake) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    fn take_control(&mut self) {
        let control = std::mem::take(&mut *lock(&self.shared.control));
        if let Some(focus) = control.focus {
            self.client.set_focus(focus);
        }
        if let Some(visible) = control.visible {
            if let Some((changes, urgent)) = self.client.set_visible(visible, wall_ms()) {
                self.publish(changes, urgent);
            }
        }
        if control.resync {
            self.resync();
        }
    }

    fn handle(&mut self, m: &ServerMessage) {
        match self.client.receive(m, self.now(), wall_ms()) {
            Received::Applied(changes) => self.publish(changes, true),
            Received::Resync => self.resync(),
            Received::Queued { .. } | Received::Dropped => {}
        }
    }

    fn flush(&mut self) {
        if let Some((changes, urgent)) = self.client.flush(wall_ms()) {
            self.publish(changes, urgent);
        }
    }

    fn on_lost(&mut self) {
        if !self.stale {
            self.stale = true;
            self.publish(Changes { slices: SliceMask::STALE, ..Changes::default() }, true);
        }
        self.client.lost();
        self.resync();
    }

    fn resync(&mut self) {
        if let Some(snapshot) = self.source.resync() {
            self.handle(&snapshot);
        }
    }

    fn derive(&mut self, slices: SliceMask, full: bool) -> DerivedOut {
        let wall = wall_ms();
        let inputs = self.shared.inputs.clone();
        let tick = self.derived.tick_due(wall, inputs.header_every_ms);
        let dirty = inputs.take();
        let state = self.client.state().clone();
        self.derived.compute(&state, &inputs, wall, Trigger { slices, full, dirty, tick })
    }

    fn refresh(&mut self) {
        if !self.client.state().has_data {
            return;
        }
        let out = self.derive(SliceMask::default(), false);
        if out.is_empty() {
            return;
        }
        let base_rev = Rev(self.rev);
        self.rev += 1;
        let rev = Rev(self.rev);
        let state = self.client.state().clone();
        let snapshot = Arc::new(VmSnapshot { rev, stale: self.stale, state });
        *self.shared.snapshot.write().unwrap_or_else(|e| e.into_inner()) = snapshot.clone();
        self.shared.frames.fetch_add(1, Ordering::SeqCst);
        let frame = Frame { rev, base_rev, full: false, changes: Changes::default(), terminal_order: None, order_changed: false, header: out.header, urgent: false };
        self.sink.on_vm_frame(VmFrame { frame, rail: out.rail, tree: out.tree, status_bar: out.status_bar, inbox: out.inbox, usage: out.usage, snapshot });
    }

    fn publish(&mut self, mut changes: Changes, urgent: bool) {
        let full = changes.slices.contains(SliceMask::SNAPSHOT);
        if full && self.stale {
            self.stale = false;
            changes.slices.insert(SliceMask::STALE);
        }
        if changes.is_empty() && !full {
            return;
        }
        let out = self.derive(changes.slices, full);
        let base_rev = Rev(self.rev);
        self.rev += 1;
        let rev = Rev(self.rev);
        let state = self.client.state().clone();
        let mut terminal_order_out = None;
        let mut order_changed = false;
        if full || !changes.terminals.is_empty() {
            let order = terminal_order(&state.terminals);
            order_changed = order != self.order;
            if order_changed || full {
                self.order = order.clone();
                terminal_order_out = Some(order);
            }
        }
        let snapshot = Arc::new(VmSnapshot { rev, stale: self.stale, state });
        *self.shared.snapshot.write().unwrap_or_else(|e| e.into_inner()) = snapshot.clone();
        self.shared.frames.fetch_add(1, Ordering::SeqCst);
        let frame = Frame { rev, base_rev, full, changes, terminal_order: terminal_order_out, order_changed, header: out.header, urgent };
        self.sink.on_vm_frame(VmFrame { frame, rail: out.rail, tree: out.tree, status_bar: out.status_bar, inbox: out.inbox, usage: out.usage, snapshot });
    }
}
