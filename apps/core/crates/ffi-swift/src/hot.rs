use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, RwLock};
use std::time::{Duration, Instant};

pub type ByteCb = extern "C" fn(ctx: *mut c_void, pane: u64, ptr: *const u8, len: usize);

pub const PAUSE_WAIT_MAX: Duration = Duration::from_secs(5);

#[derive(Clone, Copy)]
struct Sink {
    ctx: usize,
    cb: ByteCb,
}

struct Gate {
    paused: Mutex<bool>,
    wake: Condvar,
    closed: AtomicBool,
    flight: Mutex<()>,
}

struct Registry {
    sink: RwLock<Option<Sink>>,
    deferred: Mutex<Option<Option<Sink>>>,
    panes: Mutex<HashMap<u64, Arc<Gate>>>,
}

thread_local! {
    static IN_CB: Cell<bool> = const { Cell::new(false) };
}

fn reg() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(|| Registry { sink: RwLock::new(None), deferred: Mutex::new(None), panes: Mutex::new(HashMap::new()) })
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Gate {
    fn new() -> Gate {
        Gate { paused: Mutex::new(false), wake: Condvar::new(), closed: AtomicBool::new(false), flight: Mutex::new(()) }
    }

    fn wait_resumed(&self) {
        let deadline = Instant::now() + PAUSE_WAIT_MAX;
        let mut paused = lock(&self.paused);
        while *paused && !self.closed.load(Ordering::Acquire) {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                *paused = false;
                break;
            }
            paused = self.wake.wait_timeout(paused, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

fn replace_sink(next: Option<Sink>) {
    let r = reg();
    if IN_CB.with(Cell::get) {
        *lock(&r.deferred) = Some(next);
        return;
    }
    *r.sink.write().unwrap_or_else(|e| e.into_inner()) = next;
}

fn apply_deferred() {
    let r = reg();
    let next = lock(&r.deferred).take();
    if let Some(next) = next {
        *r.sink.write().unwrap_or_else(|e| e.into_inner()) = next;
    }
}

pub fn register(pane: u64) -> bool {
    let mut panes = lock(&reg().panes);
    if panes.contains_key(&pane) {
        return false;
    }
    panes.insert(pane, Arc::new(Gate::new()));
    true
}

pub fn unregister(pane: u64) {
    let gate = lock(&reg().panes).remove(&pane);
    let Some(gate) = gate else { return };
    gate.closed.store(true, Ordering::Release);
    drop(lock(&gate.paused));
    gate.wake.notify_all();
    if !IN_CB.with(Cell::get) {
        drop(lock(&gate.flight));
    }
}

pub fn is_registered(pane: u64) -> bool {
    lock(&reg().panes).contains_key(&pane)
}

pub fn set_paused(pane: u64, paused: bool) {
    let gate = lock(&reg().panes).get(&pane).cloned();
    if let Some(gate) = gate {
        *lock(&gate.paused) = paused;
        gate.wake.notify_all();
    }
}

pub fn deliver(pane: u64, data: &[u8]) -> bool {
    if data.is_empty() {
        return true;
    }
    let gate = lock(&reg().panes).get(&pane).cloned();
    let Some(gate) = gate else { return false };
    gate.wait_resumed();
    let flight = lock(&gate.flight);
    if gate.closed.load(Ordering::Acquire) {
        return false;
    }
    let sink = reg().sink.read().unwrap_or_else(|e| e.into_inner());
    let Some(s) = *sink else { return false };
    IN_CB.with(|c| c.set(true));
    let ok = catch_unwind(AssertUnwindSafe(|| (s.cb)(s.ctx as *mut c_void, pane, data.as_ptr(), data.len()))).is_ok();
    IN_CB.with(|c| c.set(false));
    drop(sink);
    drop(flight);
    apply_deferred();
    ok
}

#[no_mangle]
pub extern "C" fn orrery_term_set_byte_cb(ctx: *mut c_void, cb: Option<ByteCb>) {
    let _ = catch_unwind(|| replace_sink(cb.map(|cb| Sink { ctx: ctx as usize, cb })));
}

#[no_mangle]
pub extern "C" fn orrery_term_clear_byte_cb() {
    let _ = catch_unwind(|| replace_sink(None));
}

#[no_mangle]
pub extern "C" fn orrery_term_pause_read(pane: u64) {
    let _ = catch_unwind(|| set_paused(pane, true));
}

#[no_mangle]
pub extern "C" fn orrery_term_resume_read(pane: u64) {
    let _ = catch_unwind(|| set_paused(pane, false));
}
