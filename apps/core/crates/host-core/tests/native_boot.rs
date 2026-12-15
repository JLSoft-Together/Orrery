use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use host_core::facade::{self, BootError, HostConfig, HostCore};
use host_core::testing::{FakeEffects, FakeUi};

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
        "CCM_CODEX" | "CCM_DEEPSEEK" | "CCM_VERIFY_PROCESSES" => Some("0".to_owned()),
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
    let port = free_port();
    let (core, dir) = prepare("a", port);
    assert!(facade::monitor_attach(&core, |_| {}).is_none());
    assert_eq!(facade::monitor_send(&core, "{\"type\":\"resync\"}", |_| {}), Err("offline".into()));
    facade::attach(&core, Arc::new(FakeUi::new()), Arc::new(FakeEffects::new()));
    facade::boot(&core).expect("boot");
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
