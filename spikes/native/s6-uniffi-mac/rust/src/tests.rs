use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::fakevm::FakeVm;
use crate::*;

#[test]
fn first_frame_is_full_then_delta() {
    let mut vm = FakeVm::new(300, 50, 7);
    let full = vm.take_frame(0).expect("full frame");
    assert!(full.full);
    assert_eq!(full.changes.upserted.len(), 300);
    assert_eq!(full.changes.agents_upserted.len(), 50);
    assert_eq!(full.terminal_order.as_ref().map(Vec::len), Some(300));
    assert!(vm.take_frame(0).is_none());
    vm.apply_events(10, 5);
    let delta = vm.take_frame(0).expect("delta");
    assert!(!delta.full);
    assert_eq!(delta.base_rev, full.rev);
    assert_eq!(delta.rev, full.rev + 1);
    assert!(delta.changes.upserted.len() + delta.changes.agents_upserted.len() <= 10);
    assert_eq!(delta.events, 10);
}

#[test]
fn delta_coalesces_same_row() {
    let mut vm = FakeVm::new(1, 0, 3);
    vm.take_frame(0);
    vm.apply_events(500, 1);
    let delta = vm.take_frame(0).expect("delta");
    assert!(delta.changes.upserted.len() <= 1);
}

#[test]
fn request_full_after_gap() {
    let mut vm = FakeVm::new(10, 2, 3);
    vm.take_frame(0);
    vm.request_full();
    let f = vm.take_frame(0).expect("full");
    assert!(f.full);
    assert_eq!(f.changes.upserted.len(), 10);
}

#[test]
fn guard_turns_panic_into_error() {
    let r = panic_guarded("boom".into());
    assert!(matches!(r, Err(SpikeError::Internal(ref m)) if m == "boom"));
    assert_eq!(panic_guarded(String::new()).ok(), Some(1));
}

#[test]
fn frame_bytes_scale_with_rows() {
    let b10 = frame_ffi_bytes(10);
    let b100 = frame_ffi_bytes(100);
    assert!(b100 > b10 * 8);
}

struct Collect {
    revs: Mutex<Vec<(u64, u64, bool)>>,
    panic_on: AtomicU64,
}

impl VmObserver for Collect {
    fn on_frame(&self, frame: FrameDto) {
        if frame.rev == self.panic_on.load(Ordering::Acquire) {
            panic!("observer panic");
        }
        self.revs.lock().expect("lock").push((frame.rev, frame.base_rev, frame.full));
    }
}

fn cfg(rate: u32) -> PumpConfig {
    PumpConfig { events_per_sec: rate, ..default_config() }
}

#[test]
fn pump_orders_frames_and_survives_panics() {
    let vm = VmHandleFfi::new(cfg(2000)).expect("vm");
    let obs = Arc::new(Collect { revs: Mutex::new(Vec::new()), panic_on: AtomicU64::new(3) });
    vm.start(obs.clone()).expect("start");
    std::thread::sleep(Duration::from_millis(150));
    vm.inject_panic();
    std::thread::sleep(Duration::from_millis(250));
    vm.stop();
    let stats = vm.stats();
    assert!(stats.panics_caught >= 2, "panics {}", stats.panics_caught);
    assert!(!vm.observer_attached());
    let revs = obs.revs.lock().expect("lock").clone();
    assert!(revs.len() >= 5);
    for w in revs.windows(2) {
        assert!(w[1].0 > w[0].0);
    }
    assert!(revs.iter().any(|r| r.2 && r.0 > 1));
    assert_eq!(Arc::strong_count(&obs), 1);
}

#[test]
fn hidden_flushes_once_per_second() {
    let vm = VmHandleFfi::new(PumpConfig { hidden_flush_ms: 200, ..cfg(200) }).expect("vm");
    vm.set_visible(false);
    let obs = Arc::new(Collect { revs: Mutex::new(Vec::new()), panic_on: AtomicU64::new(0) });
    vm.start(obs.clone()).expect("start");
    std::thread::sleep(Duration::from_millis(1050));
    vm.stop();
    let n = obs.revs.lock().expect("lock").len();
    assert!((4..=6).contains(&n), "frames {n}");
}

#[test]
fn pull_reads_full_on_mismatch() {
    let vm = VmHandleFfi::new(cfg(1000)).expect("vm");
    vm.start_pull().expect("pull");
    let f1 = vm.read_rows(0);
    assert!(f1.full);
    std::thread::sleep(Duration::from_millis(50));
    let f2 = vm.read_rows(f1.rev);
    assert!(!f2.full);
    assert_eq!(f2.base_rev, f1.rev);
    let f3 = vm.read_rows(999);
    assert!(f3.full);
    vm.stop();
}

#[test]
fn invalid_config_rejected() {
    assert!(VmHandleFfi::new(PumpConfig { coalesce_ms: 0, ..default_config() }).is_err());
}
