use core_desk::agent_status::watch::{AgentStatusWatch, Timing, EVENT};
use core_desk::Emitter;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

fn timing() -> Timing {
    Timing { debounce: Duration::from_millis(50), recheck: Duration::from_millis(200), hold: Duration::from_millis(300) }
}

fn project(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("core-desk-status-{name}-{}", core_desk::util::uuid()));
    std::fs::create_dir_all(dir.join(".orrery")).unwrap();
    dir
}

fn write(dir: &std::path::Path, phase: &str) {
    std::fs::write(dir.join(".orrery").join("status.json"), format!("{{\"phase\":\"{phase}\"}}")).unwrap();
}

fn watcher() -> (AgentStatusWatch, Receiver<Value>) {
    let (tx, rx) = channel();
    let emitter = Emitter::default();
    let tx = std::sync::Mutex::new(tx);
    emitter.set(Arc::new(move |event, payload| {
        if event == EVENT {
            let _ = tx.lock().unwrap().send(payload);
        }
    }));
    (AgentStatusWatch::new(emitter, timing()), rx)
}

fn phase(v: &Value) -> Option<String> {
    v["status"]["phase"].as_str().map(str::to_string)
}

fn drain(rx: &Receiver<Value>, quiet: Duration) -> Vec<Option<String>> {
    let mut out = Vec::new();
    while let Ok(v) = rx.recv_timeout(quiet) {
        out.push(phase(&v));
    }
    out
}

#[test]
fn status_is_emitted_once_right_after_set() {
    let dir = project("first");
    write(&dir, "build");
    let (w, rx) = watcher();
    w.set("k", Some(dir.to_string_lossy().into_owned()));
    let first = rx.recv_timeout(Duration::from_secs(5)).expect("status emitted without waiting for the watcher");
    assert_eq!(phase(&first).as_deref(), Some("build"));
    assert_eq!(first["key"], "k");
    assert!(drain(&rx, Duration::from_millis(600)).is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
#[ignore = "needs a live FSEvents stream; watch() blocks for minutes in the sandbox"]
fn write_after_first_read_emits_the_new_value_once() {
    let dir = project("late");
    write(&dir, "one");
    let (w, rx) = watcher();
    w.set("k", Some(dir.to_string_lossy().into_owned()));
    assert_eq!(phase(&rx.recv_timeout(Duration::from_secs(5)).unwrap()).as_deref(), Some("one"));
    write(&dir, "two");
    let next = rx.recv_timeout(Duration::from_secs(60)).expect("new value emitted");
    assert_eq!(phase(&next).as_deref(), Some("two"));
    assert!(drain(&rx, Duration::from_millis(800)).is_empty());
    std::fs::remove_dir_all(&dir).ok();
}
