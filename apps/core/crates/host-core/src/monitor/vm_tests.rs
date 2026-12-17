use std::sync::{Arc, Mutex};
use std::time::Duration;

use core_store::MonitorEvent;
use core_vm::derive::usage::UsageQuery;
use core_vm::frame::DerivedView;
use serde_json::json;

use super::pump_tests::{terminal, wait_until, Fake};
use super::{HostZone, Pump, PumpConfig, RailContext, VmFrame, VmHandle, VmInputs, VmSink};
use crate::sync::lock;
use crate::term_hub::TermBoard;

#[derive(Default)]
struct Frames(Mutex<Vec<VmFrame>>);

impl VmSink for Frames {
    fn on_vm_frame(&self, frame: VmFrame) {
        lock(&self.0).push(frame);
    }
}

impl Frames {
    fn all(&self) -> Vec<VmFrame> {
        lock(&self.0).clone()
    }
}

fn rig(every_ms: u64) -> (Arc<Fake>, Arc<Frames>, Pump, Arc<VmInputs>) {
    let fake = Arc::new(Fake::default());
    *lock(&fake.terminals) = vec![terminal("t1", "waiting")];
    *lock(&fake.seq) = 1;
    let inputs = Arc::new(VmInputs::new(Arc::new(TermBoard::default()), HostZone::fixed(0), every_ms));
    let rec = Arc::new(Frames::default());
    let pump = Pump::with_source(fake.clone(), rec.clone(), PumpConfig { inputs: inputs.clone(), ..PumpConfig::default() });
    wait_until("first frame", || pump.snapshot().rev.0 >= 1);
    (fake, rec, pump, inputs)
}

fn rail_ctx() -> RailContext {
    serde_json::from_value(json!({
        "tabs": [{ "key": "tab1", "root": { "pane": "p1" }, "focus": "p1" }],
        "panes": [{ "key": "p1", "preset": "claude", "cwd": "/w/app", "terminalId": "t1", "state": "running" }],
        "activeKey": "p1",
        "facts": { "/w/app": { "key": "repo:/w/app", "top": "/w/app", "main": "/w/app", "repo": true } }
    }))
    .unwrap()
}

#[test]
fn the_first_frame_carries_the_header_and_quiet_ticks_send_nothing() {
    let (fake, rec, _pump, _) = rig(20);
    let first = rec.all()[0].clone();
    let header = first.frame.header.expect("header in the full frame");
    assert_eq!(header.needs, 1);
    std::thread::sleep(Duration::from_millis(120));
    assert_eq!(rec.all().len(), 1, "a minute tick with the same header sends nothing");
    fake.created("t2", "working");
    wait_until("header change", || rec.all().iter().any(|f| f.frame.header.as_ref().is_some_and(|h| h.running == 1)));
    let n = rec.all().len();
    fake.emit(vec![MonitorEvent::Activity(Box::new(serde_json::from_value(json!({ "id": "a1", "terminalId": "t1", "kind": "terminal.status", "at": "2026-10-07T10:00:00.000Z" })).unwrap()))]);
    wait_until("activity frame", || rec.all().len() > n);
    assert!(rec.all().last().unwrap().frame.header.is_none());
}

#[test]
fn rail_is_sent_only_while_observed_and_as_a_diff() {
    let (fake, rec, pump, inputs) = rig(60_000);
    inputs.set_rail(Some(rail_ctx()));
    std::thread::sleep(Duration::from_millis(60));
    assert!(rec.all().iter().all(|f| f.rail.is_none()));
    let guard = pump.observe(DerivedView::Rail);
    wait_until("rail frame", || rec.all().iter().any(|f| f.rail.is_some()));
    let rail = rec.all().iter().rev().find_map(|f| f.rail.clone()).unwrap();
    let heads = rail.heads.expect("heads");
    assert_eq!(heads[0].key, "repo:/w/app");
    assert_eq!(rail.delta.upserted.len(), 1);
    let n = rec.all().len();
    fake.emit(vec![MonitorEvent::TerminalUpdated(Box::new(serde_json::from_value(json!({ "id": "t1", "status": "working" })).unwrap()))]);
    wait_until("rail update", || rec.all().len() > n && rec.all().last().unwrap().rail.is_some());
    let next = rec.all().last().unwrap().rail.clone().unwrap();
    assert!(next.heads.is_some() || !next.delta.upserted.is_empty());
    assert!(next.delta.order.is_none());
    drop(guard);
    let n = rec.all().len();
    fake.created("t3", "idle");
    wait_until("plain frame", || rec.all().len() > n);
    assert!(rec.all().last().unwrap().rail.is_none());
}

#[test]
fn usage_view_follows_buckets_and_the_query() {
    let (fake, rec, pump, inputs) = rig(60_000);
    let _guard = pump.observe(DerivedView::Usage);
    wait_until("empty usage", || rec.all().iter().any(|f| f.usage.is_some()));
    let bucket = json!({ "key": "b1", "day": "2026-12-15", "model": "m", "project": "/w", "messages": 1, "input": 7, "output": 1, "cacheWrite5m": 0, "cacheWrite1h": 0, "cacheRead": 0 });
    fake.emit(vec![serde_json::from_value(json!({ "type": "usage.updated", "payload": { "buckets": [bucket] } })).unwrap()]);
    inputs.set_usage(UsageQuery { today: "2026-12-15".into(), ..UsageQuery::default() });
    wait_until("usage with bucket", || rec.all().iter().any(|f| f.usage.as_ref().is_some_and(|u| u.totals.input == 7)));
    inputs.set_usage(UsageQuery { today: "2026-12-15".into(), range: core_vm::derive::usage::UsageRange::Today, ..UsageQuery::default() });
    wait_until("today range", || rec.all().last().and_then(|f| f.usage.as_ref()).is_some_and(|u| u.start_day == "2026-12-15"));
}

#[test]
fn a_hub_menu_reaches_the_inbox_frame() {
    let fake = Arc::new(Fake::default());
    let mut t: core_store::TerminalSession = terminal("t1", "waiting");
    t.process_id = Some(4242);
    *lock(&fake.terminals) = vec![t];
    *lock(&fake.seq) = 1;
    let board = Arc::new(TermBoard::default());
    let handle = VmHandle::with_inputs(Arc::new(VmInputs::new(board.clone(), HostZone::fixed(0), 60_000)));
    let rec = Arc::new(Frames::default());
    let pump = Pump::with_source(fake.clone(), rec.clone(), PumpConfig { inputs: handle.inputs().clone(), ..PumpConfig::default() });
    let _guard = handle.observe(DerivedView::Inbox);
    wait_until("inbox", || rec.all().iter().any(|f| f.inbox.is_some()));
    board.register("pty-1", 4242, None, None);
    let mut lines: Vec<String> = vec!["Do you want to proceed?".into(), "\u{276f} 1. Yes".into(), "  2. No".into(), String::new(), "Enter to confirm".into()];
    lines.resize(24, String::new());
    let seen = term_core::menu::parse_screen(&term_core::menu::Screen::plain(lines, term_core::menu::TermCursor { x: 0, y: 5 }, true));
    assert!(seen.is_some());
    board.set_screen("pty-1", term_core::menu::ScreenAsk::Menu, seen, 1_000);
    wait_until("menu item", || rec.all().iter().filter_map(|f| f.inbox.clone()).any(|i| i.iter().any(|x| x.pane_key.as_deref() == Some("pty-1"))));
    drop(pump);
}

#[test]
fn an_unbound_handle_sends_one_empty_full_frame() {
    let handle = VmHandle::new(Arc::new(TermBoard::default()));
    let got = Arc::new(Mutex::new(Vec::new()));
    let seen = got.clone();
    handle.start(Box::new(move |f| lock(&seen).push(f)));
    let frames = lock(&got).clone();
    assert_eq!(frames.len(), 1);
    assert!(frames[0].frame.full && frames[0].frame.rev.0 == 0);
    assert!(!handle.bound() && !handle.running());
    assert!(handle.send(r#"{"type":"resync"}"#).is_err());
    assert!(handle.snapshot().state.terminals.is_empty());
    assert!(handle.answer_plan("x").is_none());
    handle.set_rail_context(Some(RailContext::default()));
    handle.set_usage_query(UsageQuery::default());
    assert!(handle.set_usage_query_json(r#"{"range":"30d","today":"2026-12-15"}"#).is_ok());
    let q = super::vm::usage_query(r#"{"range":"today"}"#).unwrap();
    assert_eq!(q.range, core_vm::derive::usage::UsageRange::Today);
    assert!(q.group_repos);
    assert!(handle.set_usage_query_json("{").is_err());
    assert!(handle.set_rail_context_json(Some(r#"{"tabs":[],"panes":[]}"#)).is_ok());
    assert!(handle.set_rail_context_json(Some("[")).is_err());
    assert!(handle.set_rail_context_json(None).is_ok());
    assert!(handle.set_inbox_context_json(r#"{"snoozed":["t1"]}"#).is_ok());
    handle.stop();
}

#[test]
fn a_tap_added_before_any_shell_sink_gets_every_frame_and_survives_a_sink_swap() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let vm = VmHandle::new(Arc::new(TermBoard::default()));
    let seen = Arc::new(AtomicUsize::new(0));
    let counter = seen.clone();
    vm.add_tap(Arc::new(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
    }));
    let shell = Arc::new(AtomicUsize::new(0));
    let shell_count = shell.clone();
    vm.start(Box::new(move |_| {
        shell_count.fetch_add(1, Ordering::SeqCst);
    }));
    assert_eq!((seen.load(Ordering::SeqCst), shell.load(Ordering::SeqCst)), (1, 1));
    vm.stop();
    vm.start(Box::new(|_| {}));
    assert_eq!(seen.load(Ordering::SeqCst), 2);
}

#[test]
fn the_tree_follows_the_rail_view_and_the_status_bar_follows_the_host() {
    use super::{CellId, HostStatus, Metric};
    let (fake, rec, pump, inputs) = rig(60_000);
    let first = rec.all()[0].clone();
    let bar = first.status_bar.expect("status bar in the first frame");
    assert_eq!(bar.iter().map(|c| c.id).collect::<Vec<_>>(), vec![CellId::Terminals]);
    assert_eq!(bar[0].count, Some(1));
    assert!(rec.all().iter().all(|f| f.tree.is_none()));
    inputs.set_rail(Some(rail_ctx()));
    let guard = pump.observe(DerivedView::Rail);
    wait_until("tree frame", || rec.all().iter().any(|f| f.tree.is_some()));
    let tree = rec.all().iter().rev().find_map(|f| f.tree.clone()).unwrap();
    assert_eq!(tree.nodes[0].id, "m:local");
    assert_eq!(tree.sessions, 1);
    assert!(tree.nodes.iter().any(|n| n.id == "p:repo:/w/app"), "{:?}", tree.nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>());
    let n = rec.all().len();
    inputs.tree.edit(|f| f.set("p:repo:/w/app", true, false));
    inputs.mark(super::inputs::DIRTY_TREE);
    wait_until("folded tree", || rec.all().len() > n && rec.all().iter().skip(n).any(|f| f.tree.is_some()));
    let folded = rec.all().iter().rev().find_map(|f| f.tree.clone()).unwrap();
    assert!(folded.nodes.len() < tree.nodes.len());
    let n = rec.all().len();
    inputs.set_host_status(HostStatus { machines: Metric::fresh(3), ..HostStatus::default() });
    wait_until("status", || rec.all().iter().skip(n).any(|f| f.status_bar.is_some()));
    let bar = rec.all().iter().skip(n).find_map(|f| f.status_bar.clone()).unwrap();
    assert!(bar.iter().any(|c| c.id == CellId::Machines && c.count == Some(3)));
    drop(guard);
    fake.created("t9", "idle");
}
