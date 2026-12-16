#![cfg(unix)]

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use core_store::{MonitorEvent, ServerMessage};
use ffi_swift::{CancelToken, FrameDto, VmObserver, VmViewDto};
use host_core::facade::HostZone;
use host_core::monitor::{Listener, Pump, PumpConfig, PumpSource, VmError, VmFrame, VmInputs, VmSink};
use host_core::term_hub::TermBoard;
use serde_json::{json, Value};

const TERMINALS: usize = 300;
const AGENTS: usize = 50;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn terminal(i: usize) -> Value {
    json!({ "id": format!("t{i}"), "title": format!("t{i}"), "status": "working", "startedAt": "2026-10-07T10:00:00.000Z" })
}

fn agent(i: usize) -> Value {
    json!({ "id": format!("a{i}"), "terminalId": format!("t{}", i % TERMINALS), "role": "main", "status": "working" })
}

struct Source {
    listener: Mutex<Option<Listener>>,
    seq: Mutex<i64>,
    snapshots: AtomicUsize,
}

impl Source {
    fn new() -> Arc<Source> {
        Arc::new(Source { listener: Mutex::new(None), seq: Mutex::new(1), snapshots: AtomicUsize::new(0) })
    }

    fn snapshot(&self) -> ServerMessage {
        self.snapshots.fetch_add(1, Ordering::SeqCst);
        let terminals: Vec<Value> = (0..TERMINALS).map(terminal).collect();
        let agents: Vec<Value> = (0..AGENTS).map(agent).collect();
        let event: MonitorEvent = serde_json::from_value(json!({ "type": "snapshot", "payload": {
            "protocolVersion": 1, "collectorStartedAt": "2026-10-07T10:00:00.000Z", "supportedClaudeVersion": "2.1.289",
            "terminals": terminals, "agents": agents, "activity": []
        } }))
        .unwrap();
        ServerMessage::broadcast(*lock(&self.seq), vec![event])
    }

    fn emit(&self, n: usize) {
        let seq = {
            let mut s = lock(&self.seq);
            *s += 1;
            *s
        };
        let status = if (n / TERMINALS).is_multiple_of(2) { "waiting" } else { "working" };
        let patch = serde_json::from_value(json!({ "id": format!("t{}", n % TERMINALS), "status": status })).unwrap();
        let f = lock(&self.listener).clone().expect("attached");
        f(Arc::new(ServerMessage::broadcast(seq, vec![MonitorEvent::TerminalUpdated(Box::new(patch))])));
    }
}

impl PumpSource for Source {
    fn attach(&self, listener: Listener) -> (ServerMessage, Box<dyn Send>) {
        *lock(&self.listener) = Some(listener);
        (self.snapshot(), Box::new(()))
    }

    fn resync(&self) -> Option<ServerMessage> {
        Some(self.snapshot())
    }

    fn send(&self, _msg: Value, _reply: Listener) -> Result<(), VmError> {
        Ok(())
    }
}

#[derive(Default)]
struct Observer {
    frames: Mutex<Vec<FrameDto>>,
    micros: Mutex<Vec<u64>>,
}

impl VmObserver for Observer {
    fn on_frame(&self, frame: FrameDto) {
        lock(&self.frames).push(frame);
    }
}

struct Bridge {
    observer: Arc<Observer>,
}

impl VmSink for Bridge {
    fn on_vm_frame(&self, frame: VmFrame) {
        let t0 = Instant::now();
        let dto = FrameDto::from(frame);
        lock(&self.observer.micros).push(t0.elapsed().as_micros() as u64);
        self.observer.on_frame(dto);
    }
}

struct Rig {
    source: Arc<Source>,
    observer: Arc<Observer>,
    pump: Pump,
    inputs: Arc<VmInputs>,
}

fn rig() -> Rig {
    let source = Source::new();
    let observer = Arc::new(Observer::default());
    let inputs = Arc::new(VmInputs::new(Arc::new(TermBoard::default()), HostZone::fixed(0), 60_000));
    let pump = Pump::with_source(source.clone(), Arc::new(Bridge { observer: observer.clone() }), PumpConfig { inputs: inputs.clone(), ..PumpConfig::default() });
    wait("first frame", || !lock(&observer.frames).is_empty());
    Rig { source, observer, pump, inputs }
}

fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn cpu_seconds() -> f64 {
    let mut u: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
    let t = |v: libc::timeval| v.tv_sec as f64 + v.tv_usec as f64 / 1e6;
    t(u.ru_utime) + t(u.ru_stime)
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    sorted[((sorted.len() - 1) as f64 * p) as usize]
}

#[test]
fn first_frame_is_the_only_snapshot_until_resync() {
    let r = rig();
    let frames = lock(&r.observer.frames).clone();
    assert_eq!(frames.len(), 1);
    assert!(frames[0].full);
    assert_eq!(frames[0].terminal_order.as_ref().map(Vec::len), Some(TERMINALS));
    for n in 0..20 {
        r.source.emit(n);
    }
    wait("deltas", || lock(&r.observer.frames).iter().any(|f| f.terminals.iter().any(|t| t == "t19")));
    assert!(lock(&r.observer.frames).iter().skip(1).all(|f| !f.full));
    assert_eq!(r.source.snapshots.load(Ordering::SeqCst), 1);
    let before = lock(&r.observer.frames).len();
    r.pump.send(core_http::ClientMessage::Resync).unwrap();
    wait("resync frame", || lock(&r.observer.frames).iter().skip(before).any(|f| f.full));
    assert_eq!(r.source.snapshots.load(Ordering::SeqCst), 2);
    assert_eq!(lock(&r.observer.frames).iter().filter(|f| f.full).count(), 2);
}

#[test]
fn derived_slices_only_ride_frames_of_observed_views() {
    let r = rig();
    assert!(lock(&r.observer.frames).iter().all(|f| f.inbox.is_none() && f.usage.is_none()));
    let guard = r.pump.observe(VmViewDto::Inbox.into());
    assert!(r.pump.observed(VmViewDto::Inbox.into()));
    let before = lock(&r.observer.frames).len();
    r.source.emit(1);
    wait("inbox slice", || lock(&r.observer.frames).iter().skip(before).any(|f| f.inbox.is_some()));
    drop(guard);
    assert!(!r.pump.observed(VmViewDto::Inbox.into()));
    let _ = &r.inputs;
}

#[test]
fn cancel_token_flips_once_and_stays() {
    let token = CancelToken::new();
    assert!(!token.is_cancelled());
    token.cancel();
    token.cancel();
    assert!(token.is_cancelled());
}

#[test]
fn stream_200_events_per_second_stays_under_5_percent_cpu() {
    let secs: u64 = std::env::var("ORRERY_S6_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
    let r = rig();
    let _header = r.pump.observe(VmViewDto::Header.into());
    let _rail = r.pump.observe(VmViewDto::Rail.into());
    let _inbox = r.pump.observe(VmViewDto::Inbox.into());
    let stop = Arc::new(AtomicBool::new(false));
    let cpu0 = cpu_seconds();
    let wall0 = Instant::now();
    let emitter = {
        let (source, stop) = (r.source.clone(), stop.clone());
        std::thread::spawn(move || {
            let tick = Duration::from_micros(5_000);
            let started = Instant::now();
            let mut n = 0usize;
            while !stop.load(Ordering::Acquire) {
                source.emit(n);
                n += 1;
                let due = started + tick * n as u32;
                if let Some(wait) = due.checked_duration_since(Instant::now()) {
                    std::thread::sleep(wait);
                }
            }
            n
        })
    };
    std::thread::sleep(Duration::from_secs(secs));
    stop.store(true, Ordering::Release);
    let events = emitter.join().unwrap();
    let wall = wall0.elapsed().as_secs_f64();
    let cpu = (cpu_seconds() - cpu0) / wall * 100.0;
    std::thread::sleep(Duration::from_millis(300));
    let frames = lock(&r.observer.frames).clone();
    let mut micros = lock(&r.observer.micros).clone();
    micros.sort_unstable();
    let full = frames.iter().filter(|f| f.full).count();
    println!(
        "s6-real: secs={wall:.1} events={events} ({:.0}/s) frames={} ({:.1}/s) full={full} snapshots={} cpu={cpu:.2}% dto_us p50={} p95={} p99={} max={}",
        events as f64 / wall,
        frames.len(),
        frames.len() as f64 / wall,
        r.source.snapshots.load(Ordering::SeqCst),
        percentile(&micros, 0.5),
        percentile(&micros, 0.95),
        percentile(&micros, 0.99),
        micros.last().copied().unwrap_or(0),
    );
    assert_eq!(full, 1, "only the first frame may be a snapshot");
    assert_eq!(r.source.snapshots.load(Ordering::SeqCst), 1);
    let max_cpu = if cfg!(debug_assertions) { 20.0 } else { 5.0 };
    assert!(cpu < max_cpu, "cpu {cpu:.2}% (includes the emitter thread and test harness)");
    let revs: Vec<u64> = frames.iter().map(|f| f.rev).collect();
    assert!(revs.windows(2).all(|w| w[1] == w[0] + 1), "rev gap");
    assert!(frames.iter().skip(1).all(|f| f.base_rev + 1 == f.rev));
}
