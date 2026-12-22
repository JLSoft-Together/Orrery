use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use host_core::facade::{self, BootError, HostConfig, HostCore};
use host_core::testing::{FakeEffects, FakeUi};

static STDIN: Mutex<()> = Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    STDIN.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
}

fn prepare(tag: &str, port: u16) -> (Arc<HostCore>, PathBuf) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("native-boot-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).unwrap();
    let (data, home) = (dir.to_string_lossy().into_owned(), dir.to_string_lossy().into_owned());
    let claude = dir.join("claude").to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some(port.to_string()),
        "HOME" => Some(home.clone()),
        "CLAUDE_CONFIG_DIR" => Some(claude.clone()),
        "CCM_CODEX" | "CCM_VERIFY_PROCESSES" => Some("0".to_owned()),
        _ => None,
    };
    let core = facade::prepare(HostConfig {
        version: "9.9.9".into(),
        serve: core_serve::config::ServeConfig::from_vars(&get, true).unwrap(),
        data_dir: dir.clone(),
        core_bin: dir.join("orrery-core"),
        port,
        app_key: "k".into(),
    })
    .unwrap();
    (core, dir)
}

#[test]
fn boot_serves_the_monitor_and_shutdown_stops_it() {
    let _alone = alone();
    let port = free_port();
    let (core, dir) = prepare("a", port);
    assert!(facade::monitor_attach(&core, |_| {}).is_none());
    assert_eq!(facade::monitor_send(&core, "{\"type\":\"resync\"}", |_| {}), Err("offline".into()));
    facade::attach(&core, Arc::new(FakeUi::new()), Arc::new(FakeEffects::new()));
    facade::boot(&core).expect("boot");
    assert!(core.remote().is_some());
    assert_eq!(core.previous_unclean(), Some(false));
    let status = facade::ipc_dispatch(&core, "main", "ccm:diskmap-status", &[]).expect("disk map");
    assert!(status.is_object(), "{status}");
    let volumes = facade::ipc_dispatch(&core, "main", "ccm:diskmap-volumes", &[]).expect("disk volumes");
    assert!(volumes.is_array(), "{volumes}");
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = seen.clone();
    let (snapshot, guard) = facade::monitor_attach(&core, move |m| sink.lock().unwrap().push(m.to_string())).expect("tap");
    let snap: serde_json::Value = serde_json::from_str(&snapshot).unwrap();
    assert_eq!(snap["events"][0]["type"], "snapshot", "{snapshot}");
    let resync = facade::monitor_send(&core, "{\"type\":\"resync\"}", |_| {}).unwrap();
    assert!(resync.is_some_and(|s| s.contains("\"snapshot\"")));
    assert_eq!(facade::monitor_send(&core, "not json", |_| {}), Err("invalid".into()));
    let (again, second) = prepare("b", port);
    assert_eq!(facade::boot(&again), Err(BootError::PortInUse));
    facade::shutdown(&again);
    drop(guard);
    facade::shutdown(&core);
    let deadline = Instant::now() + Duration::from_secs(5);
    while host_core::serve::healthy(port) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!host_core::serve::healthy(port));
    assert!(facade::boot(&core).is_err());
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(second);
}

#[test]
fn a_headless_boot_streams_real_vm_frames_with_the_header() {
    let _alone = alone();
    let port = free_port();
    let (core, dir) = prepare("vm", port);
    facade::attach(&core, Arc::new(FakeUi::new()), Arc::new(FakeEffects::new()));
    let frames: Arc<Mutex<Vec<facade::Frame>>> = Arc::default();
    let sink = frames.clone();
    let vm = facade::vm(&core);
    vm.start(Box::new(move |f| sink.lock().unwrap().push(f)));
    assert_eq!(frames.lock().unwrap().len(), 1);
    facade::boot_with(&core, facade::BootOptions::headless()).expect("boot");
    assert!(core.desk().is_none());
    assert!(!core.mcp_enabled());
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline && !frames.lock().unwrap().iter().any(|f| f.frame.full && f.frame.header.is_some()) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(frames.lock().unwrap().iter().any(|f| f.frame.full && f.frame.header.is_some()));
    assert!(vm.running());
    let guard = vm.observe(facade::VmView::Usage);
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline && !frames.lock().unwrap().iter().any(|f| f.usage.is_some()) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(frames.lock().unwrap().iter().any(|f| f.usage.is_some()));
    drop(guard);
    vm.send("{\"type\":\"resync\"}").expect("resync");
    facade::shutdown(&core);
    assert!(!vm.running());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn config_from_reads_only_the_given_lookup() {
    let get = |k: &str| match k {
        "CCM_PORT" => Some("4561".to_owned()),
        "CCM_DATA_DIR" => Some("/tmp/orrery-config-from".to_owned()),
        _ => None,
    };
    let cfg = facade::config_from("1.2.3", &[], &get).expect("config");
    assert_eq!((cfg.version.as_str(), cfg.port), ("1.2.3", 4561));
    assert_eq!(cfg.data_dir, PathBuf::from("/tmp/orrery-config-from"));
    assert_eq!(cfg.app_key.len(), 64);
}
