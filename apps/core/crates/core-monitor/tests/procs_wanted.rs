use std::path::PathBuf;
use std::sync::atomic::AtomicI64;
use std::sync::{Arc, Mutex};

use core_monitor::job_stop::JobStopResult;
use core_monitor::script::ScriptDeps;
use core_monitor::{Monitor, MonitorConfig, MonitorStores};
use core_store::{Store, StoreOptions};
use serde_json::json;

const NOW: i64 = 1_791_367_000_000;
const LATER: i64 = i64::MAX / 2;

fn root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ccm-procs-wanted-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("projects")).unwrap();
    std::fs::create_dir_all(root.join("sessions")).unwrap();
    root
}

fn record(root: &PathBuf, pid: u32) {
    let sid = format!("0e1d2c3b-4a59-4687-9a1b-2c3d4e5f{pid:04}");
    std::fs::write(root.join("sessions").join(format!("{pid}.json")), json!({"pid": pid, "sessionId": sid, "cwd": "D:\\w", "startedAt": NOW - 60_000, "status": "idle"}).to_string()).unwrap();
}

fn monitor(root: &PathBuf, dead: Vec<u32>) -> Monitor {
    let deps = Arc::new(ScriptDeps { now: AtomicI64::new(NOW), dead: Mutex::new(dead), stop_result: Mutex::new(JobStopResult::Ok), stops: Mutex::new(Vec::new()) });
    let mut config = MonitorConfig::new(root.clone(), root.join("data"));
    config.verify_processes = true;
    let mut monitor = Monitor::new(config, deps.clone(), MonitorStores::memory(deps), None);
    let mut store = Store::new(StoreOptions { activity_limit: 100, batch_ms: 50 });
    monitor.start(&mut store, true);
    monitor
}

#[test]
fn stale_records_of_dead_processes_do_not_ask_for_the_process_table() {
    let root = root("dead");
    record(&root, 4242);
    record(&root, 4343);
    let mut m = monitor(&root, vec![4242, 4343]);
    assert!(!m.procs_wanted(LATER));
    m.stop();
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_new_record_of_a_live_process_still_asks_for_the_process_table() {
    let root = root("live");
    record(&root, 4242);
    let mut m = monitor(&root, vec![4242]);
    record(&root, 5151);
    assert!(m.procs_wanted(LATER));
    m.stop();
    let _ = std::fs::remove_dir_all(&root);
}
