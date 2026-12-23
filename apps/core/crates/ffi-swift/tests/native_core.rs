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
    let frames = Arc::new(Frames::default());
    let vm = core.vm();
    vm.start(frames.clone());
    assert!(frames.wait(|f| f.iter().any(|x| x.full && x.header.is_some())));
    let first = frames.0.lock().unwrap().iter().find(|x| x.full && x.entities.is_some()).cloned().expect("full frame with entities");
    let parts = first.entities.unwrap();
    assert!(parts.full && !first.stale);
    assert!(parts.limits.is_some() && parts.favorites.is_some() && parts.snoozes.is_some() && parts.usage.is_some());
    let now = vm.entities().expect("entities of the current state");
    assert!(now.full && now.terminals.len() == parts.terminals.len());
    assert!(vm.send("{\"type\":\"toolSpans.get\"}".into()).is_ok());
    let guard = vm.observe(VmViewDto::Usage);
    assert!(frames.wait(|f| f.iter().any(|x| x.usage.is_some())));
    drop(guard);
    assert!(frames.wait(|f| f.iter().any(|x| x.status_bar.as_ref().is_some_and(|b| b.iter().any(|c| c.id == "terminals")))));
    let rail = vm.observe(VmViewDto::Rail);
    vm.set_rail_context(Some("{\"tabs\":[],\"panes\":[]}".into())).unwrap();
    assert!(frames.wait(|f| f.iter().any(|x| x.tree.as_ref().is_some_and(|t| t.nodes.iter().any(|n| n.id == "m:local" && n.kind == "machine")))));
    drop(rail);
    assert!(vm.set_usage_query("{".into()).is_err());
    assert!(vm.inbox().is_empty());
    let found = core.ipc_dispatch("main".into(), "ccm:files-search".into(), format!("[{:?}, \"nothing-matches-this\"]", dir.to_string_lossy())).unwrap();
    assert_eq!(found, "[]");
    assert!(core.ipc_dispatch("main".into(), "ccm:nope".into(), "[]".into()).is_err());
    assert!(core.notice_reply("p".into(), "i".into(), "s".into(), "yes".into()).is_err());
    if core_bin().is_some() {
        let hub = core.term_hub();
        assert!(Arc::ptr_eq(&hub, &core.term_hub()));
        let sink = Arc::new(Sink::default());
        let pane = hub.open(TermOpenDto::Shell { cwd: Some(dir.to_string_lossy().into_owned()) }, 80, 24, sink.clone()).unwrap();
        assert!(sink.wait(|e| e.iter().any(|x| matches!(x, TermEventDto::Ready { .. }))));
        let (id, pid) = sink.0.lock().unwrap().iter().find_map(|x| if let TermEventDto::Ready { id, pid, cols, rows, .. } = x { assert_eq!((*cols, *rows), (80, 24)); Some((id.clone(), *pid)) } else { None }).unwrap();
        assert_eq!(hub.owner_of(pid).as_deref(), Some(id.as_str()));
        assert!(hub.menu_choices(id.clone()).is_none());
        assert!(pane.input(b"echo orrery-ffi-$((40+2))\n".to_vec()));
        assert!(sink.wait(|e| text_of(e).contains("orrery-ffi-42")), "{}", sink.text());
        hub.send_keys(id.clone(), b"echo orrery-keys-$((1+2))\n".to_vec()).unwrap();
        assert!(sink.wait(|e| text_of(e).contains("orrery-keys-3")), "{}", sink.text());
        assert!(hub.answer_menu(id.clone(), 0).is_err());
        assert!(pane.toggle_bookmark(0).added.is_some());
        assert_eq!(pane.bookmarks().len(), 1);
        assert!(hub.owners(vec![]).is_empty());
        pane.kill();
        assert!(sink.wait(|e| e.iter().any(|x| matches!(x, TermEventDto::Exit { .. } | TermEventDto::Gone | TermEventDto::Closed))));
    }
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}

#[derive(Default)]
struct Frames(Mutex<Vec<FrameDto>>);

impl VmObserver for Frames {
    fn on_frame(&self, frame: FrameDto) {
        self.0.lock().unwrap().push(frame);
    }
}

impl Frames {
    fn wait(&self, what: impl Fn(&[FrameDto]) -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if what(&self.0.lock().unwrap()) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        false
    }
}

#[test]
fn prepare_env_takes_only_the_given_map() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ffi-env-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let env = std::collections::HashMap::from([("CCM_DATA_DIR".to_owned(), dir.to_string_lossy().into_owned()), ("CCM_PORT".to_owned(), "4563".to_owned())]);
    let core = block_on(core_prepare_env(HostConfigDto { version: "9.9.9".into(), args: vec![] }, env, false, KeychainDto::Memory)).unwrap();
    assert_eq!(PathBuf::from(core.data_dir()), dir);
    let bad = std::collections::HashMap::from([("CCM_PORT".to_owned(), "nope".to_owned())]);
    assert!(matches!(block_on(core_prepare_env(HostConfigDto { version: "9.9.9".into(), args: vec![] }, bad, false, KeychainDto::Memory)), Err(OrreryError::Config { .. })));
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}

fn text_of(all: &[TermEventDto]) -> String {
    let bytes: Vec<u8> = all.iter().flat_map(|e| if let TermEventDto::Data { bytes } = e { bytes.clone() } else { Vec::new() }).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

struct Ask(bool, Mutex<Vec<PeerHelloDto>>);

impl InstanceAskCallback for Ask {
    fn ask_quit(&self, peer: PeerHelloDto) -> bool {
        self.1.lock().unwrap().push(peer);
        self.0
    }
}

struct Events(Mutex<std::sync::mpsc::Sender<CtlEventDto>>);

impl InstanceEventCallback for Events {
    fn on_event(&self, event: CtlEventDto) {
        let _ = self.0.lock().unwrap().send(event);
    }
}

fn instance_req(dir: &std::path::Path, channel: &str, args: &[&str]) -> InstanceRequestDto {
    InstanceRequestDto {
        data_dir: Some(dir.to_string_lossy().into_owned()),
        channel: channel.into(),
        version: "5.0.0".into(),
        args: args.iter().map(|a| a.to_string()).collect(),
        legacy_running: false,
        hold_legacy_socket: false,
    }
}

#[test]
fn instance_acquire_publish_and_ctl_events_through_the_ffi() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ffi-inst-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("data");
    let no = Arc::new(Ask(false, Mutex::new(Vec::new())));
    let first = instance_acquire(instance_req(&dir, "stable", &[]), no.clone()).unwrap();
    assert_eq!(first.kind, InstanceKindDto::Owner);
    let owner = first.instance.unwrap();
    assert_eq!(PathBuf::from(owner.data_dir()), dir);
    assert!(!owner.is_published() && !owner.compat_held());
    let early = instance_acquire(instance_req(&dir, "stable", &[]), no.clone()).unwrap();
    assert_eq!((early.kind, early.instance.is_none()), (InstanceKindDto::NotResponding, true));
    let env = std::collections::HashMap::from([("CCM_DATA_DIR".to_owned(), base.join("core").to_string_lossy().into_owned()), ("CCM_PORT".to_owned(), "0".to_owned())]);
    let core = block_on(core_prepare_env(HostConfigDto { version: "9.9.9".into(), args: vec![] }, env, false, KeychainDto::Memory)).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    owner.publish(core.clone(), Arc::new(Events(Mutex::new(tx)))).unwrap();
    assert!(owner.is_published());
    let next = || rx.recv_timeout(Duration::from_secs(10)).expect("ctl event");
    assert_eq!(instance_acquire(instance_req(&dir, "stable", &[]), no.clone()).unwrap().kind, InstanceKindDto::Done);
    assert_eq!(next(), CtlEventDto::Show);
    let link = "agent-monitor://focus?k=a";
    assert_eq!(instance_acquire(instance_req(&dir, "preview", &[link]), no.clone()).unwrap().kind, InstanceKindDto::Done);
    assert_eq!(next(), CtlEventDto::Link { url: link.into() });
    assert_eq!(instance_acquire(instance_req(&dir, "preview", &[]), no.clone()).unwrap().kind, InstanceKindDto::Done);
    assert_eq!(no.1.lock().unwrap().clone(), vec![PeerHelloDto { channel: "stable".into(), version: "5.0.0".into(), pid: std::process::id() }]);
    let mut legacy = instance_req(&base.join("other"), "stable", &[]);
    legacy.legacy_running = true;
    assert_eq!(instance_acquire(legacy, no.clone()).unwrap().kind, InstanceKindDto::LegacyRunning);
    owner.release();
    assert!(!owner.is_published());
    assert!(owner.publish(core.clone(), Arc::new(Events(Mutex::new(std::sync::mpsc::channel().0)))).is_err());
    let again = instance_acquire(instance_req(&dir, "stable", &[]), no).unwrap();
    assert_eq!(again.kind, InstanceKindDto::Owner);
    again.instance.unwrap().release();
    core.shutdown();
    let _ = std::fs::remove_dir_all(base);
}
