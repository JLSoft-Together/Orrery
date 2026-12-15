use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use core_http::ClientMessage;
use core_store::{MonitorEvent, ServerMessage, TerminalSession};
use core_vm::frame::{DerivedView, Frame, FrameSink, SliceMask};
use serde_json::{json, Value};

use super::{Listener, Pump, PumpConfig, PumpSource, VmError};
use crate::sync::lock;

pub(super) fn terminal(id: &str, status: &str) -> TerminalSession {
    serde_json::from_value(json!({ "id": id, "title": id, "status": status, "startedAt": "2026-10-07T10:00:00.000Z" })).unwrap()
}

fn snapshot_event(terminals: &[TerminalSession]) -> MonitorEvent {
    serde_json::from_value(json!({ "type": "snapshot", "payload": {
        "protocolVersion": 1, "collectorStartedAt": "2026-10-07T10:00:00.000Z", "supportedClaudeVersion": "2.1.289",
        "terminals": terminals, "agents": [], "activity": []
    } }))
    .unwrap()
}

#[derive(Default)]
pub(super) struct Fake {
    listener: Mutex<Option<Listener>>,
    pub(super) seq: Mutex<i64>,
    pub(super) terminals: Mutex<Vec<TerminalSession>>,
    resyncs: AtomicUsize,
    resync_gate: Mutex<Option<Receiver<()>>>,
    sent: Mutex<Vec<Value>>,
}

impl Fake {
    fn snapshot(&self) -> ServerMessage {
        ServerMessage::broadcast(*lock(&self.seq), vec![snapshot_event(&lock(&self.terminals))])
    }

    fn emit_at(&self, seq: i64, events: Vec<MonitorEvent>) {
        for e in &events {
            if let MonitorEvent::TerminalCreated(t) = e {
                lock(&self.terminals).push((**t).clone());
            }
        }
        *lock(&self.seq) = seq;
        let f = lock(&self.listener).clone().expect("attached");
        f(Arc::new(ServerMessage::broadcast(seq, events)));
    }

    pub(super) fn emit(&self, events: Vec<MonitorEvent>) {
        let next = *lock(&self.seq) + 1;
        self.emit_at(next, events);
    }

    pub(super) fn created(&self, id: &str, status: &str) {
        self.emit(vec![MonitorEvent::TerminalCreated(Box::new(terminal(id, status)))]);
    }
}

impl PumpSource for Fake {
    fn attach(&self, listener: Listener) -> (ServerMessage, Box<dyn Send>) {
        *lock(&self.listener) = Some(listener);
        (self.snapshot(), Box::new(()))
    }

    fn resync(&self) -> Option<ServerMessage> {
        self.resyncs.fetch_add(1, Ordering::SeqCst);
        let gate = lock(&self.resync_gate).take();
        if let Some(gate) = gate {
            let _ = gate.recv_timeout(Duration::from_secs(5));
        }
        Some(self.snapshot())
    }

    fn send(&self, msg: Value, reply: Listener) -> Result<(), VmError> {
        if msg["type"] == "terminal.focusWindow" {
            return Err(VmError::Denied);
        }
        lock(&self.sent).push(msg);
        reply(Arc::new(ServerMessage::direct(MonitorEvent::TerminalCreated(Box::new(terminal("direct", "idle"))))));
        Ok(())
    }
}

#[derive(Default)]
struct Recorder {
    frames: Mutex<Vec<Frame>>,
    block: Mutex<Option<Receiver<()>>>,
}

impl FrameSink for Recorder {
    fn on_frame(&self, frame: Frame) {
        lock(&self.frames).push(frame);
        let gate = lock(&self.block).take();
        if let Some(gate) = gate {
            let _ = gate.recv_timeout(Duration::from_secs(5));
        }
    }
}

pub(super) fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn gate() -> (Sender<()>, Receiver<()>) {
    channel()
}

fn rig(capacity: usize, seed: &[TerminalSession]) -> (Arc<Fake>, Arc<Recorder>, Pump) {
    let fake = Arc::new(Fake::default());
    *lock(&fake.terminals) = seed.to_vec();
    *lock(&fake.seq) = 1;
    let rec = Arc::new(Recorder::default());
    let pump = Pump::with_source(fake.clone(), rec.clone(), PumpConfig { capacity, ..PumpConfig::default() });
    wait_until("first frame", || pump.snapshot().rev.0 >= 1);
    (fake, rec, pump)
}

fn has(pump: &Pump, id: &str) -> bool {
    pump.snapshot().state.terminals.contains(id)
}

#[test]
fn the_first_frame_is_full_and_live_batches_follow_with_deltas() {
    let (fake, rec, pump) = rig(64, &[terminal("t1", "working")]);
    let first = lock(&rec.frames)[0].clone();
    assert!(first.full);
    assert_eq!(first.terminal_order.as_deref().map(|o| o.iter().map(|s| s.to_string()).collect::<Vec<_>>()), Some(vec!["t1".to_string()]));
    fake.created("t2", "working");
    wait_until("t2", || has(&pump, "t2"));
    let frames = lock(&rec.frames).clone();
    let last = frames.last().unwrap();
    assert!(!last.full);
    assert_eq!(last.base_rev, frames[frames.len() - 2].rev);
    assert_eq!(last.changes.terminals.upserted.iter().map(|s| s.to_string()).collect::<Vec<_>>(), vec!["t2"]);
    assert!(last.order_changed);
    assert!(!pump.snapshot().stale);
}

#[test]
fn a_seq_gap_resyncs_and_drops_the_event_until_the_snapshot() {
    let (fake, _rec, pump) = rig(64, &[terminal("t1", "working")]);
    let at = *lock(&fake.seq);
    fake.emit_at(at + 5, vec![MonitorEvent::TerminalCreated(Box::new(terminal("gap", "waiting")))]);
    wait_until("resync", || fake.resyncs.load(Ordering::SeqCst) == 1);
    wait_until("snapshot with gap", || has(&pump, "gap"));
    fake.created("after", "waiting");
    wait_until("after", || has(&pump, "after"));
}

#[test]
fn a_full_channel_marks_the_snapshot_stale_until_the_resync_snapshot_lands() {
    let (fake, rec, pump) = rig(2, &[terminal("t1", "working")]);
    let (release_sink, sink_gate) = gate();
    *lock(&rec.block) = Some(sink_gate);
    fake.created("w0", "waiting");
    wait_until("blocked frame", || lock(&rec.block).is_none());
    for i in 0..12 {
        fake.created(&format!("x{i}"), "waiting");
    }
    let (release_resync, resync_gate) = gate();
    *lock(&fake.resync_gate) = Some(resync_gate);
    release_sink.send(()).unwrap();
    wait_until("stale", || pump.snapshot().stale);
    assert!(lock(&rec.frames).iter().any(|f| f.changes.slices.contains(SliceMask::STALE) && !f.full));
    release_resync.send(()).unwrap();
    wait_until("fresh", || !pump.snapshot().stale);
    let snap = pump.snapshot();
    for i in 0..12 {
        assert!(snap.state.terminals.contains(&format!("x{i}")), "x{i}");
    }
    let last = lock(&rec.frames).last().cloned().unwrap();
    assert!(last.full && last.changes.slices.contains(SliceMask::STALE));
}

#[test]
fn a_hidden_pump_holds_quiet_events_for_a_second_but_not_attention() {
    let (fake, _rec, pump) = rig(64, &[terminal("t1", "working")]);
    pump.set_visible(false);
    std::thread::sleep(Duration::from_millis(30));
    let sent = Instant::now();
    fake.created("quiet", "working");
    std::thread::sleep(Duration::from_millis(400));
    assert!(!has(&pump, "quiet"));
    wait_until("quiet", || has(&pump, "quiet"));
    assert!(sent.elapsed() >= Duration::from_millis(900));
    let sent = Instant::now();
    fake.created("loud", "waiting");
    wait_until("loud", || has(&pump, "loud"));
    assert!(sent.elapsed() < Duration::from_millis(500));
    pump.set_visible(true);
}

#[test]
fn send_routes_resync_and_client_messages_through_the_source() {
    let (fake, _rec, pump) = rig(64, &[terminal("t1", "working")]);
    pump.send(ClientMessage::Resync).unwrap();
    wait_until("resync", || fake.resyncs.load(Ordering::SeqCst) == 1);
    pump.send(ClientMessage::TerminalAlias { terminal_id: "t1".into(), alias: Some("x".into()) }).unwrap();
    assert_eq!(lock(&fake.sent)[0]["type"], "terminal.alias");
    wait_until("direct reply", || has(&pump, "direct"));
    assert_eq!(pump.send(ClientMessage::TerminalFocusWindow { terminal_id: "t1".into() }), Err(VmError::Denied));
    let guard = pump.observe(DerivedView::Rail);
    assert!(pump.observed(DerivedView::Rail));
    drop(guard);
    assert!(!pump.observed(DerivedView::Rail));
}

#[test]
fn focus_on_a_terminal_makes_its_quiet_updates_urgent_while_hidden() {
    let (fake, _rec, pump) = rig(64, &[terminal("t1", "working")]);
    pump.set_visible(false);
    pump.set_focus(Some("focus"), None);
    std::thread::sleep(Duration::from_millis(30));
    let sent = Instant::now();
    fake.created("focus", "working");
    wait_until("focus", || has(&pump, "focus"));
    assert!(sent.elapsed() < Duration::from_millis(500));
}

#[test]
fn a_real_trusted_tap_feeds_the_pump() {
    let dir = std::env::temp_dir().join(format!("orrery-pump-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("index.html"), "ok").unwrap();
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
    let store = core_http::StoreHandle::new(core_store::Store::new(core_store::StoreOptions { activity_limit: 10, batch_ms: 10 }));
    let server = rt.block_on(core_http::start(core_http::Config::new(0, dir.clone()), store.clone(), core_http::Hooks::default())).unwrap();
    let tap = server.take_trusted_tap().expect("trusted");
    let rec = Arc::new(Recorder::default());
    let pump = Pump::start(tap, rec.clone(), PumpConfig::default());
    wait_until("first frame", || pump.snapshot().rev.0 >= 1);
    store.with(|s| s.upsert_terminal(terminal("t1", "working")));
    wait_until("t1", || has(&pump, "t1"));
    let before = pump.frames();
    pump.send(ClientMessage::Resync).unwrap();
    wait_until("resync frame", || pump.frames() > before);
    assert!(lock(&rec.frames).last().unwrap().full);
    drop(pump);
    rt.block_on(server.shutdown());
    let _ = std::fs::remove_dir_all(dir);
}
