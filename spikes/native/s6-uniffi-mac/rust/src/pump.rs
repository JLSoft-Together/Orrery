use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::clock::now_ns;
use crate::dto::{FrameDto, PumpConfig, PumpStats, SpikeError};
use crate::fakevm::FakeVm;

#[uniffi::export(with_foreign)]
pub trait VmObserver: Send + Sync {
    fn on_frame(&self, frame: FrameDto);
}

const GEN_TICK: Duration = Duration::from_millis(10);

struct Shared {
    cfg: PumpConfig,
    vm: Mutex<FakeVm>,
    stop: AtomicBool,
    visible: AtomicBool,
    inject_panic: AtomicBool,
    measure_bytes: AtomicBool,
    heavy: AtomicBool,
    stats: Mutex<PumpStats>,
    observer: Mutex<Option<Arc<dyn VmObserver>>>,
    park: Mutex<()>,
    wake: Condvar,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

#[derive(uniffi::Object)]
pub struct VmHandleFfi {
    shared: Arc<Shared>,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

#[uniffi::export]
impl VmHandleFfi {
    #[uniffi::constructor]
    pub fn new(cfg: PumpConfig) -> Result<Arc<Self>, SpikeError> {
        if cfg.coalesce_ms == 0 || cfg.heavy_flush_ms == 0 || cfg.hidden_flush_ms == 0 {
            return Err(SpikeError::Invalid("flush interval 0".into()));
        }
        let shared = Arc::new(Shared {
            cfg,
            vm: Mutex::new(FakeVm::new(cfg.terminals, cfg.agents, cfg.seed)),
            stop: AtomicBool::new(false),
            visible: AtomicBool::new(true),
            inject_panic: AtomicBool::new(false),
            measure_bytes: AtomicBool::new(false),
            heavy: AtomicBool::new(false),
            stats: Mutex::new(PumpStats::default()),
            observer: Mutex::new(None),
            park: Mutex::new(()),
            wake: Condvar::new(),
        });
        Ok(Arc::new(VmHandleFfi { shared, threads: Mutex::new(Vec::new()) }))
    }

    pub fn start(&self, observer: Arc<dyn VmObserver>) -> Result<(), SpikeError> {
        *lock(&self.shared.observer) = Some(observer);
        self.spawn(true)
    }

    pub fn start_pull(&self) -> Result<(), SpikeError> {
        self.spawn(false)
    }

    pub fn read_rows(&self, since_rev: u64) -> FrameDto {
        let mut vm = lock(&self.shared.vm);
        if since_rev != vm.rev() {
            vm.request_full();
        }
        let rev = vm.rev();
        let frame = vm.take_frame(now_ns()).unwrap_or_else(|| empty_frame(rev));
        drop(vm);
        let bytes = self.shared.bytes_of(&frame);
        self.shared.record(frame.events, bytes, 0);
        frame
    }

    pub fn set_visible(&self, visible: bool) {
        self.shared.visible.store(visible, Ordering::Release);
        self.shared.wake.notify_all();
    }

    pub fn resync(&self) {
        lock(&self.shared.vm).request_full();
        lock(&self.shared.stats).resyncs += 1;
    }

    pub fn inject_panic(&self) {
        self.shared.inject_panic.store(true, Ordering::Release);
    }

    pub fn measure_bytes(&self, on: bool) {
        self.shared.measure_bytes.store(on, Ordering::Release);
    }

    pub fn stats(&self) -> PumpStats {
        let mut s = *lock(&self.shared.stats);
        s.heavy = self.shared.heavy.load(Ordering::Acquire);
        s
    }

    pub fn observer_attached(&self) -> bool {
        lock(&self.shared.observer).is_some()
    }

    pub fn stop(&self) {
        self.shared.stop.store(true, Ordering::Release);
        self.shared.wake.notify_all();
        let handles: Vec<JoinHandle<()>> = lock(&self.threads).drain(..).collect();
        for h in handles {
            let _ = h.join();
        }
        *lock(&self.shared.observer) = None;
    }
}

impl VmHandleFfi {
    fn spawn(&self, push: bool) -> Result<(), SpikeError> {
        let mut threads = lock(&self.threads);
        if !threads.is_empty() {
            return Err(SpikeError::Invalid("already started".into()));
        }
        let gen_shared = self.shared.clone();
        let g = std::thread::Builder::new()
            .name("s6-gen".into())
            .spawn(move || generator(gen_shared))
            .map_err(|e| SpikeError::Internal(e.to_string()))?;
        threads.push(g);
        if push {
            let pump_shared = self.shared.clone();
            let p = std::thread::Builder::new()
                .name("s6-pump".into())
                .spawn(move || pump(pump_shared))
                .map_err(|e| SpikeError::Internal(e.to_string()))?;
            threads.push(p);
        }
        Ok(())
    }
}

impl Drop for VmHandleFfi {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Shared {
    fn sleep(&self, d: Duration) {
        let guard = lock(&self.park);
        if self.stop.load(Ordering::Acquire) {
            return;
        }
        let _ = self.wake.wait_timeout(guard, d);
    }

    fn interval(&self) -> Duration {
        let ms = if !self.visible.load(Ordering::Acquire) {
            self.cfg.hidden_flush_ms
        } else if self.heavy.load(Ordering::Acquire) {
            self.cfg.heavy_flush_ms
        } else {
            self.cfg.coalesce_ms
        };
        Duration::from_millis(ms as u64)
    }

    fn bytes_of(&self, frame: &FrameDto) -> u64 {
        if self.measure_bytes.load(Ordering::Acquire) { crate::frame_bytes(frame) } else { 0 }
    }

    fn record(&self, events: u32, bytes: u64, callback_ns: u64) {
        let mut s = lock(&self.stats);
        s.frames += 1;
        s.events += events as u64;
        s.ffi_bytes += bytes;
        s.callback_ns_total += callback_ns;
        s.callback_ns_max = s.callback_ns_max.max(callback_ns);
    }
}

fn generator(shared: Arc<Shared>) {
    let start = Instant::now();
    let mut sent: u64 = 0;
    let mut window_start = Instant::now();
    let mut window_events: u64 = 0;
    let rate = shared.cfg.events_per_sec as u64;
    while !shared.stop.load(Ordering::Acquire) {
        let elapsed = start.elapsed();
        let due = (elapsed.as_micros() as u64 * rate / 1_000_000).saturating_sub(sent);
        if due > 0 {
            let now_ms = elapsed.as_millis() as u64;
            lock(&shared.vm).apply_events(due as u32, now_ms);
            sent += due;
            window_events += due;
        }
        if window_start.elapsed() >= Duration::from_secs(1) {
            let heavy = window_events >= shared.cfg.heavy_threshold as u64;
            shared.heavy.store(heavy, Ordering::Release);
            window_events = 0;
            window_start = Instant::now();
        }
        shared.sleep(GEN_TICK);
    }
}

fn pump(shared: Arc<Shared>) {
    while !shared.stop.load(Ordering::Acquire) {
        shared.sleep(shared.interval());
        if shared.stop.load(Ordering::Acquire) {
            break;
        }
        let built = catch_unwind(AssertUnwindSafe(|| build(&shared)));
        let frame = match built {
            Ok(Some(f)) => f,
            Ok(None) => continue,
            Err(_) => {
                lock(&shared.stats).panics_caught += 1;
                lock(&shared.vm).request_full();
                continue;
            }
        };
        let observer = lock(&shared.observer).clone();
        let Some(observer) = observer else { continue };
        let events = frame.events;
        let bytes = shared.bytes_of(&frame);
        let t0 = now_ns();
        let out = catch_unwind(AssertUnwindSafe(|| observer.on_frame(frame)));
        let dt = now_ns().saturating_sub(t0);
        if out.is_err() {
            lock(&shared.stats).panics_caught += 1;
        }
        shared.record(events, bytes, dt);
    }
}

fn build(shared: &Shared) -> Option<FrameDto> {
    if shared.inject_panic.swap(false, Ordering::AcqRel) {
        panic!("s6 injected panic in pump");
    }
    lock(&shared.vm).take_frame(now_ns())
}

fn empty_frame(rev: u64) -> FrameDto {
    FrameDto {
        rev,
        base_rev: rev,
        full: false,
        changes: Default::default(),
        terminal_order: None,
        order_changed: false,
        header: None,
        urgent: false,
        emit_ns: now_ns(),
        events: 0,
    }
}
