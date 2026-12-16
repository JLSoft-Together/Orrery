#![cfg(feature = "host")]

use async_channel::Sender;
use core_vm::client::{Client, FRAME_MS, HIDDEN_FLUSH_MS, Received};
use core_vm::frame::{Changes, Frame as CoreFrame, Rev};
use core_vm::state::MonitorState;
use gpui::{AppContext, Entity, TestAppContext};
use host_core::facade::{Frame, VmSnapshot};
use orrery_win::vm::core_source::{Resync, sink};
use orrery_win::vm::model::VmModel;
use orrery_win::vm::source::{SessionSource, SourceMsg};
use orrery_win::vm::touched::VmChanged;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct TapSource(std::sync::mpsc::Sender<Sender<SourceMsg>>);

impl SessionSource for TapSource {
    fn start(self: Box<Self>, tx: Sender<SourceMsg>) {
        let _ = self.0.send(tx);
    }
}

fn terminal(id: &str, status: &str) -> Value {
    json!({ "id": id, "title": id, "status": status, "startedAt": "2026-10-07T10:00:00.000Z" })
}

fn snapshot_event(ids: &[&str]) -> Value {
    let terminals: Vec<Value> = ids.iter().map(|id| terminal(id, "working")).collect();
    json!({ "type": "snapshot", "payload": {
        "protocolVersion": 1, "collectorStartedAt": "2026-10-07T10:00:00.000Z", "supportedClaudeVersion": "2.1.289",
        "terminals": terminals, "agents": [], "activity": []
    } })
}

fn status_event(id: &str, status: &str) -> Value {
    json!({ "type": "terminal.updated", "payload": { "id": id, "status": status } })
}

#[derive(Default)]
struct Rig {
    state: MonitorState,
    rev: u64,
}

impl Rig {
    fn events(&mut self, events: Vec<Value>) -> Changes {
        let events: Vec<_> = serde_json::from_value(Value::Array(events)).unwrap();
        self.state.apply(&events, 0)
    }

    fn full(&mut self, ids: &[&str]) -> Frame {
        let changes = self.events(vec![snapshot_event(ids)]);
        self.frame(true, changes)
    }

    fn delta(&mut self, events: Vec<Value>) -> Frame {
        let changes = self.events(events);
        self.frame(false, changes)
    }

    fn frame(&mut self, full: bool, changes: Changes) -> Frame {
        let state = self.state.clone();
        self.frame_of(state, full, changes)
    }

    fn frame_of(&mut self, state: MonitorState, full: bool, changes: Changes) -> Frame {
        let base = if full { self.rev + 1 } else { self.rev };
        self.rev += 1;
        let core = CoreFrame { rev: Rev(self.rev), base_rev: Rev(base), full, changes, terminal_order: None, order_changed: false, header: None, urgent: false };
        let snapshot = Arc::new(VmSnapshot { rev: Rev(self.rev), stale: false, state: Arc::new(state) });
        Frame { frame: core, rail: None, tree: None, status_bar: None, inbox: None, usage: None, snapshot }
    }
}

fn counter() -> (Resync, Arc<AtomicUsize>) {
    let n = Arc::new(AtomicUsize::new(0));
    let c = n.clone();
    (
        Arc::new(move || {
            c.fetch_add(1, Ordering::SeqCst);
        }),
        n,
    )
}

struct Probe {
    vm: Entity<VmModel>,
    tx: Sender<SourceMsg>,
    notified: Rc<Cell<usize>>,
    changed: Rc<RefCell<Vec<VmChanged>>>,
    _subs: Vec<gpui::Subscription>,
}

fn probe(cx: &mut TestAppContext) -> Probe {
    let (ttx, trx) = std::sync::mpsc::channel();
    let vm = cx.new(|cx| VmModel::start(Box::new(TapSource(ttx)), false, cx));
    let tx = trx.recv().expect("source started");
    let notified = Rc::new(Cell::new(0));
    let changed = Rc::new(RefCell::new(Vec::new()));
    let (n, c) = (notified.clone(), changed.clone());
    let subs = cx.update(|cx| {
        vec![cx.observe(&vm, move |_, _| n.set(n.get() + 1)), cx.subscribe(&vm, move |_, ev: &VmChanged, _| c.borrow_mut().push(ev.clone()))]
    });
    Probe { vm, tx, notified, changed, _subs: subs }
}

fn rows(changed: &RefCell<Vec<VmChanged>>) -> BTreeSet<String> {
    changed
        .borrow()
        .iter()
        .filter_map(|c| match c {
            VmChanged::Rows(r) => Some(r.iter().cloned()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn status_of(p: &Probe, cx: &TestAppContext, id: &str) -> Option<String> {
    p.vm.read_with(cx, |m, _| m.state.terminal(id).map(|t| t.status.clone()))
}

#[gpui::test]
fn burst_of_two_thousand_frames_coalesces_and_never_blocks_the_producer(cx: &mut TestAppContext) {
    let p = probe(cx);
    let ids: Vec<String> = (0..10).map(|i| format!("t{i}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut rig = Rig::default();
    let mut frames = vec![rig.full(&refs)];
    for i in 0..2000usize {
        let status = if (i / 10) % 2 == 0 { "idle" } else { "working" };
        frames.push(rig.delta(vec![status_event(&ids[i % 10], status)]));
    }
    let (resync, resyncs) = counter();
    let on_frame = sink(p.tx.clone(), resync);
    let started = Instant::now();
    std::thread::spawn(move || frames.into_iter().for_each(on_frame)).join().expect("producer");
    assert!(started.elapsed() < Duration::from_secs(5), "producer waited on the UI");
    cx.run_until_parked();
    assert_eq!(resyncs.load(Ordering::SeqCst), 0);
    assert!(p.notified.get() <= 20, "notified {} times for 2001 frames", p.notified.get());
    assert_eq!(rows(&p.changed), ids.iter().cloned().collect::<BTreeSet<_>>());
    for (k, id) in ids.iter().enumerate() {
        let last = (0..2000usize).rev().find(|i| i % 10 == k).expect("touched");
        let want = if (last / 10) % 2 == 0 { "idle" } else { "working" };
        assert_eq!(status_of(&p, cx, id).as_deref(), Some(want), "{id}");
    }
}

#[gpui::test]
fn row_change_names_only_the_touched_id(cx: &mut TestAppContext) {
    let p = probe(cx);
    let mut rig = Rig::default();
    let (resync, _) = counter();
    let on_frame = sink(p.tx.clone(), resync);
    on_frame(rig.full(&["t0", "t1", "t2"]));
    cx.run_until_parked();
    p.changed.borrow_mut().clear();
    on_frame(rig.delta(vec![status_event("t1", "idle")]));
    cx.run_until_parked();
    let seen = p.changed.borrow().clone();
    assert_eq!(rows(&p.changed), BTreeSet::from(["t1".to_owned()]));
    assert!(seen.iter().all(|c| matches!(c, VmChanged::Rows(_) | VmChanged::Slices(_))));
    assert_eq!(seen.len(), 2);
    assert_eq!(status_of(&p, cx, "t1").as_deref(), Some("idle"));
    assert_eq!(status_of(&p, cx, "t0").as_deref(), Some("working"));
}

#[gpui::test]
fn empty_changes_do_not_notify(cx: &mut TestAppContext) {
    let p = probe(cx);
    let mut rig = Rig::default();
    let (resync, resyncs) = counter();
    let on_frame = sink(p.tx.clone(), resync);
    on_frame(rig.full(&["t0"]));
    cx.run_until_parked();
    let (before, events) = (p.notified.get(), p.changed.borrow().len());
    on_frame(rig.frame(false, Changes::default()));
    on_frame(rig.frame(false, Changes::default()));
    cx.run_until_parked();
    assert_eq!(p.notified.get(), before);
    assert_eq!(p.changed.borrow().len(), events);
    assert_eq!(resyncs.load(Ordering::SeqCst), 0);
}

#[gpui::test]
fn hidden_window_holds_quiet_frames_for_one_second_but_not_attention(cx: &mut TestAppContext) {
    let p = probe(cx);
    let mut rig = Rig::default();
    let (resync, _) = counter();
    let on_frame = sink(p.tx.clone(), resync);
    let mut client = Client::default();
    let msg = |seq: i64, event: Value| serde_json::from_value(json!({ "seq": seq, "events": [event] })).unwrap();
    assert!(matches!(client.receive(&msg(0, snapshot_event(&["t0"])), 0, 0), Received::Applied(_)));
    on_frame(rig.full(&["t0"]));
    assert!(client.set_visible(false, 0).is_none());
    let quiet = json!({ "type": "terminal.updated", "payload": { "id": "t0", "title": "renamed" } });
    match client.receive(&msg(1, quiet), 10_000, 0) {
        Received::Queued { due: Some(due), urgent: false } => assert_eq!(due, 10_000 + HIDDEN_FLUSH_MS),
        other => panic!("quiet update not held: {other:?}"),
    }
    assert_eq!(HIDDEN_FLUSH_MS, 1_000);
    let (changes, urgent) = client.flush(11_000).expect("queued batch");
    assert!(!urgent);
    let state = (**client.state()).clone();
    on_frame(rig.frame_of(state, false, changes));
    cx.run_until_parked();
    assert_eq!(p.changed.borrow().last(), Some(&VmChanged::Rows(vec!["t0".to_owned()])));
    let mut loud = Client::default();
    loud.receive(&msg(0, snapshot_event(&["t0"])), 0, 0);
    loud.set_visible(false, 0);
    match loud.receive(&msg(1, status_event("t0", "waiting")), 20_000, 0) {
        Received::Queued { due: Some(due), urgent: true } => assert_eq!(due, 20_000 + FRAME_MS),
        other => panic!("attention update held: {other:?}"),
    }
}

#[test]
fn a_rev_gap_resyncs_once_and_deltas_wait_for_the_next_full_frame() {
    let (tx, rx) = async_channel::unbounded::<SourceMsg>();
    let (resync, resyncs) = counter();
    let on_frame = sink(tx, resync);
    let mut rig = Rig::default();
    on_frame(rig.full(&["t0"]));
    let lost = rig.delta(vec![status_event("t0", "idle")]);
    drop(lost);
    on_frame(rig.delta(vec![status_event("t0", "working")]));
    on_frame(rig.delta(vec![status_event("t0", "idle")]));
    assert_eq!(resyncs.load(Ordering::SeqCst), 1);
    let queued = rx.len();
    on_frame(rig.delta(vec![status_event("t0", "working")]));
    assert_eq!(rx.len(), queued);
    on_frame(rig.full(&["t0"]));
    assert!(rx.len() > queued);
    on_frame(rig.delta(vec![status_event("t0", "idle")]));
    assert_eq!(resyncs.load(Ordering::SeqCst), 1);
}
