use std::collections::HashMap;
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
use core_vm::frame::{Changes, DerivedView, Frame, FrameSink, Rev, SliceMask, VmSnapshot};

use super::source::{Listener, PumpSource, VmError};
use crate::sync::lock;

pub const CHANNEL_CAPACITY: usize = 4096;
const IDLE_WAIT_MS: u64 = 1_000;

#[derive(Debug, Clone, Copy)]
pub struct PumpConfig {
    pub capacity: usize,
}

impl Default for PumpConfig {
    fn default() -> Self {
        PumpConfig { capacity: CHANNEL_CAPACITY }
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
    observers: Mutex<HashMap<DerivedView, usize>>,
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
    shared: Arc<Shared>,
    view: DerivedView,
}

impl Drop for ObserveGuard {
    fn drop(&mut self) {
        let mut map = lock(&self.shared.observers);
        if let Some(n) = map.get_mut(&self.view) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                map.remove(&self.view);
            }
        }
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
    pub fn start(tap: TrustedTap, sink: Arc<dyn FrameSink>) -> Pump {
        Pump::with_source(Arc::new(tap), sink, PumpConfig::default())
    }

    pub fn with_source(source: Arc<dyn PumpSource>, sink: Arc<dyn FrameSink>, config: PumpConfig) -> Pump {
        let (tx, rx) = sync_channel(config.capacity.max(1));
        let shared = Arc::new(Shared {
            snapshot: RwLock::new(Arc::new(VmSnapshot::default())),
            control: Mutex::new(Control::default()),
            observers: Mutex::new(HashMap::new()),
            lost: AtomicU64::new(0),
            stop: AtomicBool::new(false),
            frames: AtomicU64::new(0),
        });
        let (initial, guard) = source.attach(listener(tx.clone(), shared.clone()));
        let worker = Worker { client: Client::default(), source: source.clone(), sink, shared: shared.clone(), started: Instant::now(), rev: 0, stale: false, order: Vec::new() };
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
        *lock(&self.shared.observers).entry(view).or_insert(0) += 1;
        ObserveGuard { shared: self.shared.clone(), view }
    }

    pub fn observed(&self, view: DerivedView) -> bool {
        lock(&self.shared.observers).get(&view).is_some_and(|n| *n > 0)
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
    sink: Arc<dyn FrameSink>,
    shared: Arc<Shared>,
    started: Instant,
    rev: u64,
    stale: bool,
    order: Vec<Arc<str>>,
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

    fn publish(&mut self, mut changes: Changes, urgent: bool) {
        let full = changes.slices.contains(SliceMask::SNAPSHOT);
        if full && self.stale {
            self.stale = false;
            changes.slices.insert(SliceMask::STALE);
        }
        if changes.is_empty() && !full {
            return;
        }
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
        *self.shared.snapshot.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(VmSnapshot { rev, stale: self.stale, state });
        self.shared.frames.fetch_add(1, Ordering::SeqCst);
        self.sink.on_frame(Frame { rev, base_rev, full, changes, terminal_order: terminal_order_out, order_changed, header: None, urgent });
    }
}
