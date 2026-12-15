use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::*;
use crate::testing::{FakeEffects, FakeUi, FakeWorkspace};
use crate::workspace::{Asked, Caller, WorkspaceAction};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = crate::config::test_temp_dir().join(format!("orrery-host-core-{tag}-{}-{}", std::process::id(), crate::config::random_hex(4)));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn core_in(dir: &std::path::Path) -> Arc<HostCore> {
    let data = dir.to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    let serve = ServeConfig::from_vars(&get, true).unwrap();
    HostCore::prepare(HostConfig {
        version: "9.9.9".into(),
        serve,
        data_dir: dir.to_path_buf(),
        core_bin: dir.join("orrery-core"),
        port: 4555,
        app_key: "k".into(),
    })
    .unwrap()
}

#[test]
fn link_slots_allow_ten_a_minute() {
    let mut times = Vec::new();
    let start = Instant::now();
    for _ in 0..10 {
        assert!(take_slot(&mut times, start, 10, Duration::from_secs(60)));
    }
    assert!(!take_slot(&mut times, start + Duration::from_secs(59), 10, Duration::from_secs(60)));
    assert!(take_slot(&mut times, start + Duration::from_secs(60), 10, Duration::from_secs(60)));
}

#[test]
fn prepare_makes_the_data_dir_and_keeps_the_config() {
    let dir = temp_dir("prepare");
    let core = core_in(&dir);
    assert!(dir.is_dir());
    assert_eq!(core.origin, "http://127.0.0.1:4555");
    assert_eq!((core.port, core.key.as_str(), core.version.as_str()), (4555, "k", "9.9.9"));
    assert!(!core.stopped.load(Ordering::SeqCst));
    assert!(!core.t().app_name.is_empty());
    let now = Instant::now();
    assert!((0..10).all(|_| core.take_link_slot(now)));
    assert!(!core.take_link_slot(now));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn before_attach_the_ui_and_workspace_are_null() {
    let dir = temp_dir("null");
    let core = core_in(&dir);
    assert!(!core.ui().has_main());
    assert!(!core.workspace().ready());
    assert!(!core.is_native());
    assert_eq!(core.workspace().ask(WorkspaceAction::ALL[0], Value::Null, &Caller::Mcp { pane: "p".into() }, Duration::ZERO), Asked::Offline);
    assert_eq!(core.asks().ask(core.ui().as_ref(), "a", "ccm:orrery", json!({}), Duration::from_millis(5)), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn attach_page_wires_the_ui_and_the_workspace_once() {
    let dir = temp_dir("attach");
    let core = core_in(&dir);
    let ui = Arc::new(FakeUi::new().with_main(true));
    let ws = Arc::new(FakeWorkspace::new().online());
    core.attach(ui.clone(), ShellKind::Page(ws.clone()));
    assert!(core.ui().has_main());
    assert!(core.workspace().ready());
    assert!(!core.is_native());
    core.attach(Arc::new(FakeUi::new()), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    assert!(core.ui().has_main());
    assert!(core.workspace().ready());
    core.ui().emit(crate::ui::Target::Main, "ccm:x", json!(1));
    assert_eq!(ui.emitted().len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn attach_native_keeps_the_effects() {
    let dir = temp_dir("native");
    let core = core_in(&dir);
    core.attach(Arc::new(FakeUi::new()), ShellKind::Native(Arc::new(FakeEffects::new())));
    assert!(core.is_native());
    assert!(core.workspace().ready());
    assert_eq!(core.workspace().ask(WorkspaceAction::SessionOpen, json!({}), &Caller::Mcp { pane: "p".into() }, Duration::ZERO), Asked::Reply(json!({ "ok": false, "error": "preset" })));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_native_core_routes_every_action_to_the_service_and_a_page_core_stays_on_p4() {
    use crate::workspace::{Phase, Route, RoutedWorkspace};
    let dir = temp_dir("routing-kind");
    let page = core_in(&dir);
    let routed = RoutedWorkspace::for_core(Arc::downgrade(&page));
    assert_eq!(routed.phase(), Phase::P4);
    page.attach(Arc::new(FakeUi::new()), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    assert_eq!(routed.phase(), Phase::P4);
    assert_eq!(WorkspaceAction::ALL.iter().filter(|a| routed.route_of(**a) == Route::Native).count(), 5);
    let dir2 = temp_dir("routing-kind-native");
    let native = core_in(&dir2);
    let routed = RoutedWorkspace::for_core(Arc::downgrade(&native));
    assert_eq!(routed.phase(), Phase::P4);
    native.attach(Arc::new(FakeUi::new()), ShellKind::Native(Arc::new(FakeEffects::new())));
    assert_eq!(routed.phase(), Phase::P5);
    assert!(WorkspaceAction::ALL.iter().all(|a| routed.route_of(*a) == Route::Native));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&dir2);
}

#[test]
fn shutdown_runs_every_hook_once_in_order() {
    let dir = temp_dir("shutdown");
    let core = core_in(&dir);
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let note = |name: &'static str| {
        let seen = seen.clone();
        move || seen.lock().unwrap().push(name)
    };
    core.at_stop(note("pty"));
    core.before_stop(note("remote"));
    core.at_stop(note("serve"));
    core.before_stop(note("clean"));
    core.shutdown();
    core.shutdown();
    assert_eq!(*seen.lock().unwrap(), vec!["remote", "clean", "pty", "serve"]);
    assert!(core.stopped.load(Ordering::SeqCst));
    assert!(ui.emitted().is_empty());
    assert!(lock(&ui.quits).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shutdown_from_two_threads_still_runs_hooks_once() {
    let dir = temp_dir("race");
    let core = core_in(&dir);
    let count = Arc::new(Mutex::new(0));
    let c = count.clone();
    core.before_stop(move || *c.lock().unwrap() += 1);
    let other = core.clone();
    let t = std::thread::spawn(move || other.shutdown());
    core.shutdown();
    t.join().unwrap();
    assert_eq!(*count.lock().unwrap(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}
