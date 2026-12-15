use std::future::Future;
use std::path::PathBuf;
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use ffi_swift::*;

fn block_on<T>(fut: impl Future<Output = T>) -> T {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

#[derive(Default)]
struct Messages(Mutex<Vec<String>>);

impl MonitorObserver for Messages {
    fn on_message(&self, json: String) {
        self.0.lock().unwrap().push(json);
    }
}

#[derive(Default)]
struct Sink(Mutex<Vec<TermEventDto>>);

impl TermSinkCallback for Sink {
    fn on_event(&self, event: TermEventDto) {
        self.0.lock().unwrap().push(event);
    }
}

impl Sink {
    fn wait(&self, what: impl Fn(&[TermEventDto]) -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if what(&self.0.lock().unwrap()) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    fn text(&self) -> String {
        text_of(&self.0.lock().unwrap())
    }
}

fn core_bin() -> Option<PathBuf> {
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target");
    ["debug", "release"].iter().map(|p| target.join(p).join("orrery-core")).find(|p| p.is_file())
}

#[test]
fn boot_serves_the_monitor_and_the_pty_hub_through_the_ffi() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ffi-native-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).unwrap();
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
    std::env::set_var("CCM_DATA_DIR", &dir);
    std::env::set_var("CCM_PORT", port.to_string());
    std::env::set_var("CLAUDE_CONFIG_DIR", dir.join("claude"));
    std::env::set_var("CCM_CODEX", "0");
    std::env::set_var("CCM_DEEPSEEK", "0");
    std::env::set_var("CCM_VERIFY_PROCESSES", "0");
    if let Some(bin) = core_bin() {
        std::env::set_var("CCM_CORE_BIN", bin);
    }
    let core = block_on(core_prepare(HostConfigDto { version: "9.9.9".into(), args: vec![] })).unwrap();
    let messages = Arc::new(Messages::default());
    assert!(core.monitor_attach(messages.clone()).is_none());
    assert!(matches!(core.monitor_send("{\"type\":\"resync\"}".into(), messages.clone()), Err(OrreryError::Unavailable { .. })));
    core.boot().unwrap();
    let tap = core.monitor_attach(messages.clone()).expect("tap");
    assert!(tap.snapshot().contains("\"snapshot\""));
    assert!(tap.is_open());
    tap.close();
    assert!(!tap.is_open());
    let resync = core.monitor_send("{\"type\":\"resync\"}".into(), messages.clone()).unwrap();
    assert!(resync.is_some_and(|s| s.contains("\"snapshot\"")));
    if core_bin().is_some() {
        let hub = core.term_hub();
        assert!(Arc::ptr_eq(&hub, &core.term_hub()));
        let sink = Arc::new(Sink::default());
        let pane = hub.open(TermOpenDto::Shell { cwd: Some(dir.to_string_lossy().into_owned()) }, 80, 24, sink.clone()).unwrap();
        assert!(sink.wait(|e| e.iter().any(|x| matches!(x, TermEventDto::Ready { .. }))));
        assert!(pane.input(b"echo orrery-ffi-$((40+2))\n".to_vec()));
        assert!(sink.wait(|e| text_of(e).contains("orrery-ffi-42")), "{}", sink.text());
        assert!(hub.owners(vec![]).is_empty());
        pane.kill();
        assert!(sink.wait(|e| e.iter().any(|x| matches!(x, TermEventDto::Exit { .. } | TermEventDto::Gone | TermEventDto::Closed))));
    }
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}

fn text_of(all: &[TermEventDto]) -> String {
    let bytes: Vec<u8> = all.iter().flat_map(|e| if let TermEventDto::Data { bytes } = e { bytes.clone() } else { Vec::new() }).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}
