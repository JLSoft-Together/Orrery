use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use ffi_swift::hot;
use ffi_swift::*;

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
struct Got {
    chunks: Mutex<Vec<(u64, Vec<u8>)>>,
    calls: AtomicUsize,
    slow_ms: AtomicUsize,
    inside: AtomicBool,
}

extern "C" fn record(ctx: *mut c_void, pane: u64, ptr: *const u8, len: usize) {
    let got = unsafe { &*(ctx as *const Got) };
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
    got.inside.store(true, Ordering::SeqCst);
    let slow = got.slow_ms.load(Ordering::SeqCst);
    if slow > 0 {
        std::thread::sleep(Duration::from_millis(slow as u64));
    }
    got.chunks.lock().unwrap().push((pane, bytes));
    got.calls.fetch_add(1, Ordering::SeqCst);
    got.inside.store(false, Ordering::SeqCst);
}

fn install(got: &Arc<Got>) -> *const Got {
    let ptr = Arc::as_ptr(got);
    orrery_term_set_byte_cb(ptr as *mut c_void, Some(record));
    ptr
}

#[test]
fn bytes_arrive_whole_and_in_order_per_pane() {
    let _g = serial();
    let got = Arc::new(Got::default());
    install(&got);
    assert!(hot::register(101));
    assert!(hot::register(102));
    assert!(!hot::register(101));
    let big: Vec<u8> = (0..65536u32).map(|i| (i % 251) as u8).collect();
    assert!(hot::deliver(101, b"one"));
    assert!(hot::deliver(102, b"two"));
    assert!(hot::deliver(101, &big));
    assert!(hot::deliver(101, b""));
    assert!(hot::deliver(101, b"\x1b[0m\xe2\x82"));
    let list = got.chunks.lock().unwrap().clone();
    assert_eq!(list.len(), 4);
    assert_eq!((list[0].0, list[0].1.as_slice()), (101, &b"one"[..]));
    assert_eq!((list[1].0, list[1].1.as_slice()), (102, &b"two"[..]));
    assert_eq!(list[2].1, big);
    assert_eq!(list[3].1, b"\x1b[0m\xe2\x82".to_vec());
    hot::unregister(101);
    hot::unregister(102);
    orrery_term_clear_byte_cb();
}

#[test]
fn unregister_and_clear_stop_further_calls() {
    let _g = serial();
    let got = Arc::new(Got::default());
    install(&got);
    assert!(hot::register(111));
    assert!(hot::deliver(111, b"a"));
    hot::unregister(111);
    assert!(!hot::is_registered(111));
    assert!(!hot::deliver(111, b"b"));
    assert!(hot::register(111));
    assert!(hot::deliver(111, b"c"));
    orrery_term_clear_byte_cb();
    assert!(!hot::deliver(111, b"d"));
    assert!(!hot::deliver(999, b"e"));
    assert_eq!(got.calls.load(Ordering::SeqCst), 2);
    hot::unregister(111);
}

#[test]
fn clear_waits_for_a_running_callback_so_ctx_can_be_freed_after() {
    let _g = serial();
    let got = Arc::new(Got::default());
    got.slow_ms.store(200, Ordering::SeqCst);
    install(&got);
    assert!(hot::register(121));
    let worker = std::thread::spawn(|| hot::deliver(121, b"slow"));
    let t0 = Instant::now();
    while !got.inside.load(Ordering::SeqCst) {
        assert!(t0.elapsed() < Duration::from_secs(5));
        std::thread::yield_now();
    }
    orrery_term_clear_byte_cb();
    assert!(!got.inside.load(Ordering::SeqCst));
    assert_eq!(got.calls.load(Ordering::SeqCst), 1);
    assert!(worker.join().unwrap());
    hot::unregister(121);
}

#[test]
fn unregister_waits_for_a_running_callback_of_that_pane() {
    let _g = serial();
    let got = Arc::new(Got::default());
    got.slow_ms.store(200, Ordering::SeqCst);
    install(&got);
    assert!(hot::register(131));
    let worker = std::thread::spawn(|| hot::deliver(131, b"slow"));
    let t0 = Instant::now();
    while !got.inside.load(Ordering::SeqCst) {
        assert!(t0.elapsed() < Duration::from_secs(5));
        std::thread::yield_now();
    }
    hot::unregister(131);
    assert!(!got.inside.load(Ordering::SeqCst));
    worker.join().unwrap();
    orrery_term_clear_byte_cb();
}

#[test]
fn pause_read_holds_delivery_until_resume() {
    let _g = serial();
    let got = Arc::new(Got::default());
    install(&got);
    assert!(hot::register(141));
    orrery_term_pause_read(141);
    let worker = std::thread::spawn(|| {
        assert!(hot::deliver(141, b"x"));
        assert!(hot::deliver(141, b"y"));
    });
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(got.calls.load(Ordering::SeqCst), 0);
    orrery_term_resume_read(141);
    worker.join().unwrap();
    let list = got.chunks.lock().unwrap().clone();
    assert_eq!(list.iter().map(|c| c.1.clone()).collect::<Vec<_>>(), vec![b"x".to_vec(), b"y".to_vec()]);
    hot::unregister(141);
    orrery_term_clear_byte_cb();
}

#[test]
fn unregister_wakes_a_paused_delivery_without_calling_back() {
    let _g = serial();
    let got = Arc::new(Got::default());
    install(&got);
    assert!(hot::register(151));
    orrery_term_pause_read(151);
    let worker = std::thread::spawn(|| hot::deliver(151, b"never"));
    std::thread::sleep(Duration::from_millis(100));
    hot::unregister(151);
    assert!(!worker.join().unwrap());
    assert_eq!(got.calls.load(Ordering::SeqCst), 0);
    orrery_term_clear_byte_cb();
}

static REENTRANT_PANE: AtomicUsize = AtomicUsize::new(0);

extern "C" fn clears_itself(_ctx: *mut c_void, pane: u64, _ptr: *const u8, _len: usize) {
    REENTRANT_PANE.store(pane as usize, Ordering::SeqCst);
    orrery_term_clear_byte_cb();
    hot::unregister(pane);
}

#[test]
fn clearing_from_inside_the_callback_does_not_deadlock_and_applies_after() {
    let _g = serial();
    orrery_term_set_byte_cb(std::ptr::null_mut(), Some(clears_itself));
    assert!(hot::register(161));
    assert!(hot::deliver(161, b"x"));
    assert_eq!(REENTRANT_PANE.load(Ordering::SeqCst), 161);
    assert!(!hot::is_registered(161));
    assert!(hot::register(162));
    assert!(!hot::deliver(162, b"y"));
    hot::unregister(162);
}

#[derive(Default)]
struct Events(Mutex<Vec<TermEventDto>>);

impl TermSinkCallback for Events {
    fn on_event(&self, event: TermEventDto) {
        self.0.lock().unwrap().push(event);
    }
}

fn core_bin() -> Option<PathBuf> {
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target");
    ["debug", "release"].iter().map(|p| target.join(p).join("orrery-core")).find(|p| p.is_file())
}

fn block_on<T>(fut: impl std::future::Future<Output = T>) -> T {
    let mut fut = std::pin::pin!(fut);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

fn wait(what: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if what() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn open_hot_routes_pty_output_to_the_c_callback_and_the_rest_to_the_sink() {
    let _g = serial();
    let Some(bin) = core_bin() else { return };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ffi-hot-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).unwrap();
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
    let env = std::collections::HashMap::from([
        ("CCM_DATA_DIR".to_owned(), dir.to_string_lossy().into_owned()),
        ("CCM_PORT".to_owned(), port.to_string()),
        ("CLAUDE_CONFIG_DIR".to_owned(), dir.join("claude").to_string_lossy().into_owned()),
        ("CCM_CODEX".to_owned(), "0".to_owned()),
        ("CCM_DEEPSEEK".to_owned(), "0".to_owned()),
        ("CCM_VERIFY_PROCESSES".to_owned(), "0".to_owned()),
        ("CCM_CORE_BIN".to_owned(), bin.to_string_lossy().into_owned()),
    ]);
    let core = block_on(core_prepare_env(HostConfigDto { version: "9.9.9".into(), args: vec![] }, env, false)).unwrap();
    core.boot().unwrap();
    let hub = core.term_hub();
    let got = Arc::new(Got::default());
    install(&got);
    let events = Arc::new(Events::default());
    let pane = hub.open_hot(TermOpenDto::Shell { cwd: Some(dir.to_string_lossy().into_owned()) }, 80, 24, 7001, events.clone()).unwrap();
    assert!(hub.open_hot(TermOpenDto::Shell { cwd: None }, 80, 24, 7001, events.clone()).is_err());
    assert!(wait(|| events.0.lock().unwrap().iter().any(|e| matches!(e, TermEventDto::Ready { .. }))));
    assert!(pane.input(b"echo orrery-hot-$((40+2))\n".to_vec()));
    let text = || String::from_utf8_lossy(&got.chunks.lock().unwrap().iter().flat_map(|c| c.1.clone()).collect::<Vec<u8>>()).into_owned();
    assert!(wait(|| text().contains("orrery-hot-42")), "{}", text());
    assert!(got.chunks.lock().unwrap().iter().all(|c| c.0 == 7001));
    assert!(events.0.lock().unwrap().iter().all(|e| !matches!(e, TermEventDto::Data { .. })));
    pane.set_read_paused(true);
    pane.set_read_paused(false);
    pane.kill();
    assert!(!hot::is_registered(7001));
    assert!(wait(|| events.0.lock().unwrap().iter().any(|e| matches!(e, TermEventDto::Exit { .. } | TermEventDto::Gone | TermEventDto::Closed))));
    let calls = got.calls.load(Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(got.calls.load(Ordering::SeqCst), calls);
    drop(pane);
    orrery_term_clear_byte_cb();
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}
