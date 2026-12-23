use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use core_serve::config::ServeConfig;
use serde_json::json;

use super::*;
use crate::core::{HostConfig, ShellKind};
use crate::testing::{FakeUi, FakeWorkspace};
use crate::ui::Target;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = crate::config::test_temp_dir().join(format!("orrery-desk-wire-{tag}-{}-{}", std::process::id(), crate::config::random_hex(4)));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn core_in(dir: &Path) -> Arc<HostCore> {
    let data = dir.to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    HostCore::prepare(HostConfig {
        version: "9.9.9".into(),
        serve: ServeConfig::from_vars(&get, true).unwrap(),
        data_dir: dir.to_path_buf(),
        core_bin: dir.join("orrery-core"),
        port: 4555,
        app_key: "k".into(),
    })
    .unwrap()
}

#[test]
fn only_a_native_host_hands_a_new_disk_alert_to_the_collector() {
    let alert = json!({ "type": "disk.alert", "label": "/" });
    assert!(goes_to_serve("desk:disk-alert", &alert, true));
    assert!(!goes_to_serve("desk:disk-alert", &alert, false));
    assert!(!goes_to_serve("desk:disk", &alert, true));
    assert!(!goes_to_serve("desk:disk-alert", &json!({ "type": "disk.alert", "label": "/", "first": true }), true));
}

type Seen =Arc<Mutex<Vec<(String, Value)>>>;
type Calls = Arc<Mutex<Vec<(Option<String>, String, Value)>>>;

fn wired(tag: &str) -> (PathBuf, Arc<HostCore>, Arc<FakeUi>, Seen, Calls) {
    let dir = temp_dir(tag);
    let core = core_in(&dir);
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    let seen: Seen = Arc::default();
    let calls: Calls = Arc::default();
    let (s, c) = (seen.clone(), calls.clone());
    let host: HostCall = Arc::new(move |caller, method, params| {
        c.lock().unwrap().push((caller.map(str::to_owned), method.to_owned(), params.clone()));
        Ok(json!({ "host": method }))
    });
    let hook: EmitHook = Arc::new(move |event, payload| s.lock().unwrap().push((event.to_owned(), payload.clone())));
    wire(&core, boot(&env_for(&dir, "9.9.9")), host, hook);
    (dir, core, ui, seen, calls)
}

#[test]
fn only_page_channels_reach_the_desk() {
    assert!(is_page_channel("ccm:backup-export"));
    assert!(!is_page_channel("desk:backup-apply-pending"));
    assert!(!is_page_channel("shell:window"));
}

#[test]
fn the_scoped_allow_answers_only_preview_allowed_for_that_project() {
    let root = if cfg!(windows) { r"C:\work" } else { "/work" };
    let app = format!("{root}/app");
    let other = format!("{root}/other");
    let sub = format!("{root}/app/sub");
    let p = json!({ "path": app, "fresh": false });
    assert_eq!(allow_answer(Some(&app), "preview.allowed", &p), Some(json!({ "real": app, "roots": [] })));
    assert_eq!(allow_answer(None, "preview.allowed", &p), None);
    assert_eq!(allow_answer(Some(&other), "preview.allowed", &p), None);
    assert_eq!(allow_answer(Some(&app), "preview.checkDir", &json!({ "dir": app })), None);
    assert_eq!(allow_answer(Some(&app), "preview.allowed", &json!({ "path": sub })), None);
    assert_eq!(allow_answer(Some("work/app"), "preview.allowed", &json!({ "path": "work/app" })), None);
    assert_eq!(allow_answer(Some(""), "preview.allowed", &json!({ "path": "" })), None);
}

#[test]
fn unknown_channels_read_as_not_ported() {
    assert_eq!(error_text(DeskError::UnknownChannel("ccm:x".into())), "not ported: ccm:x");
    assert_eq!(error_text(DeskError::Failed("boom".into())), "boom");
}

#[test]
fn the_standard_desk_serves_the_ported_channels() {
    let dir = temp_dir("standard");
    let channels = boot(&env_for(&dir, "9.9.9")).channels();
    for c in ["ccm:backup-export", "ccm:backup-pick", "ccm:backup-apply", "ccm:backup-relaunch", "ccm:build-scan", "ccm:build-clean", "ccm:build-cancel", "ccm:libs-check", "ccm:libs-vulns"] {
        assert!(channels.iter().any(|x| x == c), "{c}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn emit_reaches_the_pages_and_the_remote_hook_only_for_remote_events() {
    let (dir, core, ui, seen, _) = wired("emit");
    core.emit(core_desk::prompts::CHANGED, json!({ "n": 1 }));
    core.emit(RUN_EVENT, json!({ "run": 2 }));
    core.emit("ccm:other", json!(3));
    assert_eq!(
        ui.emitted(),
        vec![
            (Target::Pages, core_desk::prompts::CHANGED.to_owned(), json!({ "n": 1 })),
            (Target::Pages, RUN_EVENT.to_owned(), json!({ "run": 2 })),
            (Target::Pages, "ccm:other".to_owned(), json!(3)),
        ]
    );
    assert_eq!(*seen.lock().unwrap(), vec![(core_desk::prompts::CHANGED.to_owned(), json!({ "n": 1 })), (RUN_EVENT.to_owned(), json!({ "run": 2 }))]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn before_wiring_desk_calls_are_not_ported_and_host_calls_fail() {
    let dir = temp_dir("unwired");
    let core = core_in(&dir);
    assert!(core.desk().is_none());
    assert_eq!(core.call_inside("ccm:build-scan", json!([])), Err("not ported: ccm:build-scan".to_owned()));
    assert_eq!(core.host_call(None, "x.y", &Value::Null), Err("no host for x.y".to_owned()));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn wired_desk_dispatches_and_keeps_unknown_channels_as_not_ported() {
    let (dir, core, _, _, _) = wired("dispatch");
    assert!(core.desk().is_some());
    assert_eq!(core.call_desk(Some("main"), "ccm:nope", json!([])), Err("not ported: ccm:nope".to_owned()));
    let state = core.call_inside("desk:editor-state", json!([])).unwrap();
    assert!(state.is_object());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_desk_sink_and_host_link_go_through_the_core() {
    let (dir, core, ui, seen, calls) = wired("host");
    let desk = core.desk().unwrap();
    let got = desk.host_link().call("telegram.notice", json!({ "a": 1 }));
    assert_eq!(got, Ok(json!({ "host": "telegram.notice" })));
    assert_eq!(*calls.lock().unwrap(), vec![(None, "telegram.notice".to_owned(), json!({ "a": 1 }))]);
    desk.emitter().emit(core_desk::prompts::CHANGED, json!(7));
    assert_eq!(ui.emitted(), vec![(Target::Pages, core_desk::prompts::CHANGED.to_owned(), json!(7))]);
    assert_eq!(seen.lock().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_io_host_passes_the_caller_and_the_scoped_allow_wins() {
    let (dir, core, _, _, calls) = wired("io");
    let io = Io { core: &core, caller: Some("compact"), allow: None };
    assert_eq!(io.host(0, "run.owner", json!({ "key": "k" })), Ok(json!({ "host": "run.owner" })));
    let root = if cfg!(windows) { r"C:\work\app" } else { "/work/app" };
    let scoped = Io { core: &core, caller: None, allow: Some(root) };
    assert_eq!(scoped.host(0, "preview.allowed", json!({ "path": root })), Ok(json!({ "real": root, "roots": [] })));
    assert_eq!(*calls.lock().unwrap(), vec![(Some("compact".to_owned()), "run.owner".to_owned(), json!({ "key": "k" }))]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn shutdown_runs_the_desk_close_hooks_once_and_releases_the_core() {
    let (dir, core, _, _, _) = wired("close");
    let runs = Arc::new(Mutex::new(0));
    let r = runs.clone();
    core.desk().unwrap().on_close(Arc::new(move || *r.lock().unwrap() += 1));
    core.shutdown();
    core.shutdown();
    assert_eq!(*runs.lock().unwrap(), 1);
    assert_eq!(Arc::strong_count(&core), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_stuck_close_hook_does_not_hold_the_shutdown() {
    let (dir, core, _, _, _) = wired("stuck");
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let rx = Mutex::new(rx);
    core.desk().unwrap().on_close(Arc::new(move || {
        let _ = rx.lock().unwrap().recv();
    }));
    let start = std::time::Instant::now();
    core.shutdown();
    let took = start.elapsed();
    drop(tx);
    assert!(took < std::time::Duration::from_secs(8), "{took:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn device_lists_stay_empty_after_shutdown_instead_of_starting_a_daemon() {
    let (dir, core, _, _, _) = wired("devices");
    core.shutdown();
    let start = std::time::Instant::now();
    assert_eq!(core.call_inside("ccm:run-devices", json!([])), Ok(json!([])));
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
    let _ = std::fs::remove_dir_all(dir);
}
