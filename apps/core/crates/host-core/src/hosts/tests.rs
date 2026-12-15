use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Map, Value};

use super::*;
use crate::core::ShellKind;
use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};

fn wired(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    (core, ui, dir)
}

fn done(dir: PathBuf) {
    let _ = std::fs::remove_dir_all(dir);
}

fn ok(core: &HostCore, method: &str, p: Value) -> Value {
    call(core, Some("main"), method, &p).expect("handled").expect("ok")
}

struct FakeVault {
    warned: AtomicBool,
}

impl Keychain for FakeVault {
    fn available(&self) -> bool {
        true
    }
    fn seal(&self, plain: &str) -> Option<String> {
        Some(format!("o1:{plain}"))
    }
    fn unseal(&self, sealed: &str) -> Result<String, Unseal> {
        match sealed.strip_prefix("o1:") {
            Some(s) => Ok(s.to_owned()),
            None if sealed.starts_with("v10") => Err(Unseal::Legacy),
            None => Err(Unseal::Failed),
        }
    }
    fn first_warning(&self) -> bool {
        !self.warned.swap(true, Ordering::SeqCst)
    }
}

#[derive(Default)]
struct FakeBridge {
    vault: Option<FakeVault>,
    scope: Mutex<Option<bool>>,
    devices: Mutex<Vec<(String, Value)>>,
    started: AtomicUsize,
    stopped: AtomicUsize,
}

impl HostBridge for FakeBridge {
    fn scope_confirm(&self, _req: &Confirm) -> Option<bool> {
        *lock(&self.scope)
    }
    fn ask_device(&self, owner: &str, needs: &Value) -> bool {
        lock(&self.devices).push((owner.to_owned(), needs.clone()));
        true
    }
    fn keychain(&self) -> Option<&dyn Keychain> {
        self.vault.as_ref().map(|v| v as &dyn Keychain)
    }
    fn refresh_toast_health(&self) {
        self.started.fetch_add(1, Ordering::SeqCst);
    }
}

fn confirm_req(buttons: &[&str]) -> Confirm {
    Confirm {
        title: "Title".into(),
        detail: "Line 1\nLine 2".into(),
        buttons: buttons.iter().map(|b| (*b).to_owned()).collect(),
        cancel: buttons.len() - 1,
        kind: DialogKind::Warning,
    }
}

#[test]
fn numbers_and_string_lists_are_read_leniently() {
    assert_eq!(num(&json!(3)), 3);
    assert_eq!(num(&json!("3")), 0);
    assert_eq!(num(&Value::Null), 0);
    assert_eq!(strings(&json!(["a", 1, "b"])), vec!["a".to_owned(), "b".to_owned()]);
    assert!(strings(&json!("x")).is_empty());
}

#[test]
fn build_clean_holders_come_from_servers_and_runs() {
    let report = json!({ "servers": [
        { "pid": 7, "name": "vite", "cwd": "/w/app/web", "kind": "server" },
        { "pid": 8, "name": "other", "cwd": "/w/else", "kind": "server" },
        { "pid": 9, "name": "nocwd", "kind": "server" }
    ] });
    let runs = vec![json!({ "cwd": "/w/app", "configName": "app run" }), json!({ "cwd": "/x", "configName": "far" })];
    assert_eq!(running_in("/w/app", &report, &runs), vec!["vite (7)".to_owned(), "app run".to_owned()]);
    assert!(running_in("/w/app", &Value::Null, &[]).is_empty());
}

#[test]
fn gradle_and_kotlin_daemons_with_a_start_are_listed() {
    let report = json!({ "servers": [
        { "pid": 1, "name": "g", "kind": "daemon", "start": "10", "daemon": { "type": "gradle" } },
        { "pid": 2, "name": "k", "kind": "daemon", "start": "11", "daemon": { "type": "kotlin" } },
        { "pid": 3, "name": "a", "kind": "daemon", "start": "12", "daemon": { "type": "avd" } },
        { "pid": 4, "name": "n", "kind": "daemon", "start": "", "daemon": { "type": "gradle" } },
        { "pid": 5, "name": "s", "kind": "server", "start": "13", "daemon": { "type": "gradle" } }
    ] });
    assert_eq!(daemon_list(&report), vec![json!({ "pid": 1, "start": "10", "name": "g" }), json!({ "pid": 2, "start": "11", "name": "k" })]);
}

#[test]
fn a_legacy_unseal_failure_shows_exactly_one_notification() {
    let (core, ui, dir) = wired("keychain");
    core.set_bridge(Arc::new(FakeBridge { vault: Some(FakeVault { warned: AtomicBool::new(false) }), ..FakeBridge::default() }));
    assert_eq!(ok(&core, "keychain.seal", json!({ "plain": "t" })), json!("o1:t"));
    assert_eq!(ok(&core, "keychain.unseal", json!({ "sealed": "o1:t" })), json!("t"));
    for _ in 0..3 {
        assert_eq!(call(&core, None, "keychain.unseal", &json!({ "sealed": "v10abc" })), Some(Err("unseal failed".to_owned())));
    }
    assert_eq!(call(&core, None, "keychain.unseal", &json!({ "sealed": "junk" })), Some(Err("unseal failed".to_owned())));
    let notices = lock(&ui.notices).clone();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].title, "Orrery");
    assert_eq!(notices[0].body, core.t().tokens_lost);
    done(dir);
}

#[test]
fn without_a_keychain_the_methods_fail_quietly() {
    let (core, ui, dir) = wired("nokeychain");
    assert_eq!(call(&core, None, "keychain.available", &json!({})), Some(Err("no keychain".to_owned())));
    assert_eq!(ui.notice_count(), 0);
    done(dir);
}

#[test]
fn build_clean_confirm_answers_with_the_button_index() {
    let (core, ui, dir) = wired("buildclean");
    let p = json!({ "dirs": 2, "size": "1 GB", "lines": ["a/build"], "more": 0, "trash": true });
    ui.answer_confirm(Some(0));
    assert_eq!(ok(&core, "buildClean.confirm", p.clone()), json!(0));
    ui.answer_confirm(Some(1));
    assert_eq!(ok(&core, "buildClean.confirm", p.clone()), json!(1));
    ui.answer_confirm(None);
    assert_eq!(ok(&core, "buildClean.confirm", p), json!(1));
    let asked = lock(&ui.confirms).clone();
    assert_eq!(asked.len(), 3);
    assert_eq!(asked[0].buttons.len(), 2);
    assert_eq!(asked[0].cancel, 1);
    done(dir);
}

#[test]
fn the_e2e_answer_wins_over_the_ui_and_is_logged() {
    let (core, ui, dir) = wired("e2e");
    ui.answer_confirm(Some(0));
    let req = confirm_req(&["Go", "Cancel"]);
    assert_eq!(core.confirm_with(&req, Some("cancel".into())), 1);
    assert_eq!(core.confirm_with(&req, Some("ok".into())), 0);
    std::fs::write(dir.join(confirm::E2E_ANSWER_FILE), "cancel\n").unwrap();
    assert_eq!(core.confirm_with(&req, Some("ok".into())), 1);
    assert_eq!(core.confirm_with(&confirm_req(&["A", "B", "C"]), Some("x".into())), 2);
    assert!(lock(&ui.confirms).is_empty());
    let log = std::fs::read_to_string(dir.join(confirm::E2E_LOG_FILE)).unwrap();
    assert_eq!(log.lines().collect::<Vec<_>>(), ["Title Line 1 Line 2", "Title Line 1 Line 2", "Title Line 1 Line 2", "Title"]);
    done(dir);
}

#[test]
fn the_phone_scope_answers_two_button_asks_only() {
    let (core, ui, dir) = wired("scope");
    let bridge = Arc::new(FakeBridge::default());
    *lock(&bridge.scope) = Some(false);
    core.set_bridge(bridge.clone());
    ui.answer_confirm(Some(0));
    assert_eq!(core.confirm_with(&confirm_req(&["Go", "Cancel"]), Some("ok".into())), 1);
    *lock(&bridge.scope) = Some(true);
    assert_eq!(core.confirm_with(&confirm_req(&["Go", "Cancel"]), None), 0);
    assert!(lock(&ui.confirms).is_empty());
    assert_eq!(core.confirm_with(&confirm_req(&["A", "B", "C"]), None), 0);
    assert_eq!(lock(&ui.confirms).len(), 1);
    done(dir);
}

#[test]
fn a_hidden_main_window_is_shown_before_the_dialog() {
    let (core, dir) = temp_core("show");
    let ui = Arc::new(FakeUi::new().with_main(false));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    ui.answer_confirm(Some(7));
    assert_eq!(core.confirm_with(&confirm_req(&["A", "B", "C"]), None), 2);
    assert_eq!(ui.shown.load(Ordering::SeqCst), 1);
    assert!(!core.ask_ok("t", "d", "ok", "no"));
    assert_eq!(ui.shown.load(Ordering::SeqCst), 1);
    done(dir);
}

#[test]
fn agent_data_confirm_maps_three_buttons() {
    let (core, ui, dir) = wired("agent");
    let three = json!({ "kind": "undo", "copyBack": true, "from": "/a", "to": "/b" });
    ui.answer_confirm(Some(1));
    assert_eq!(ok(&core, "agentData.confirm", three.clone()), json!(1));
    ui.answer_confirm(None);
    assert_eq!(ok(&core, "agentData.confirm", three), json!(2));
    assert_eq!(lock(&ui.confirms)[0].buttons.len(), 3);
    assert_eq!(lock(&ui.confirms)[0].cancel, 2);
    let two = json!({ "kind": "undo", "from": "/a", "to": "/b" });
    ui.answer_confirm(Some(0));
    assert_eq!(ok(&core, "agentData.confirm", two), json!(0));
    assert_eq!(ok(&core, "agentData.confirm", json!({ "kind": "nope" })), json!(1));
    done(dir);
}

#[test]
fn backup_read_local_comes_from_page_storage() {
    let (core, ui, dir) = wired("readlocal");
    assert_eq!(ok(&core, "backup.readLocal", json!({})), json!({}));
    let mut map = Map::new();
    map.insert("ccm.theme".into(), json!("galaxy"));
    *lock(&ui.page_storage) = Some(map);
    assert_eq!(ok(&core, "backup.readLocal", json!({})), json!({ "ccm.theme": "galaxy" }));
    done(dir);
}

#[test]
fn backup_dialogs_use_the_ui_with_the_json_filter() {
    let (core, ui, dir) = wired("backupdlg");
    let target = dir.join("backups");
    std::fs::create_dir_all(&target).unwrap();
    *lock(&ui.save_answer) = Some(target.join("b.json"));
    let p = json!({ "defaultPath": target.join("orrery.json").to_string_lossy() });
    assert_eq!(ok(&core, "backup.saveDialog", p), json!(target.join("b.json").to_string_lossy()));
    let save = lock(&ui.saves)[0].clone();
    assert_eq!(save.start.as_deref(), Some(target.as_path()));
    assert_eq!(save.name.as_deref(), Some("orrery.json"));
    assert_eq!(save.filters, vec![("Orrery backup".to_owned(), vec!["json".to_owned()])]);
    assert_eq!(ok(&core, "backup.openDialog", json!({})), Value::Null);
    assert!(!lock(&ui.picks)[0].folder);
    done(dir);
}

#[test]
fn the_collector_hooks_run_only_when_the_server_changes() {
    let (core, _ui, dir) = wired("collector");
    let bridge = Arc::new(FakeBridge::default());
    core.set_bridge(bridge.clone());
    assert_eq!(ok(&core, "agentData.stopCollector", json!({})), Value::Null);
    assert_eq!(bridge.stopped.load(Ordering::SeqCst), 0);
    core.stopped.store(true, Ordering::SeqCst);
    assert_eq!(ok(&core, "agentData.startCollector", json!({})), Value::Null);
    assert_eq!(bridge.started.load(Ordering::SeqCst), 0);
    done(dir);
}

#[test]
fn relaunch_stops_the_core_then_restarts_the_app() {
    let (core, ui, dir) = wired("relaunch");
    core.relaunch();
    assert!(core.quitting.load(Ordering::SeqCst));
    assert!(core.stopped.load(Ordering::SeqCst));
    assert_eq!(*lock(&ui.quits), vec![true]);
    done(dir);
}

#[test]
fn a_relogin_notice_goes_through_the_ui() {
    let (core, ui, dir) = wired("notice");
    assert_eq!(ok(&core, "telegram.notice", json!({ "kind": "other" })), json!(false));
    assert_eq!(ok(&core, "telegram.notice", json!({ "kind": "relogin" })), json!(true));
    assert_eq!(lock(&ui.notices)[0].title, crate::notice::relogin_text(&core.locale()).0);
    done(dir);
}

#[test]
fn run_confirm_from_a_device_asks_the_phone_not_the_ui() {
    let (core, ui, dir) = wired("rundevice");
    let bridge = Arc::new(FakeBridge::default());
    core.set_bridge(bridge.clone());
    let p = json!({ "code": "reinstall", "detail": "com.app", "origin": "phone-1" });
    assert_eq!(ok(&core, "run.confirm", p), json!(true));
    let asked = lock(&bridge.devices).clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "phone-1");
    assert!(lock(&ui.confirms).is_empty());
    ui.answer_confirm(Some(0));
    assert_eq!(ok(&core, "run.confirm", json!({ "code": "reinstall" })), json!(true));
    assert_eq!(ok(&core, "run.confirm", json!({ "code": "nope" })), json!(false));
    assert_eq!(lock(&ui.confirms).len(), 1);
    done(dir);
}

#[test]
fn owners_follow_the_calling_window_and_layout_needs_a_window() {
    let (core, ui, dir) = wired("owner");
    assert_eq!(ok(&core, "run.owner", json!({ "key": "p1" })), json!("main:p1"));
    assert_eq!(call(&core, None, "run.owner", &json!({ "key": 3 })).unwrap().unwrap(), json!("main:3"));
    assert_eq!(call(&core, Some("compact"), "devices.owner", &json!({ "key": "v" })).unwrap().unwrap(), json!("compact:v"));
    ui.answer_confirm(Some(0));
    assert_eq!(call(&core, None, "layout.confirm", &json!({})).unwrap().unwrap(), json!(false));
    assert_eq!(ok(&core, "layout.confirm", json!({ "bytes": 1 })), json!(true));
    done(dir);
}

#[test]
fn methods_the_core_does_not_own_are_left_to_the_shell() {
    let (core, _ui, dir) = wired("unknown");
    for m in ["preview.allowed", "remote.link", "backup.restoreLocal", "buildClean.trash", "mcpDesk.disk", "run.origin", "layout.urlFor", "gate.dir", "gate.file", "x.y"] {
        assert!(call(&core, None, m, &json!({})).is_none(), "{m}");
    }
    done(dir);
}

#[test]
fn update_open_and_reveal_go_through_the_ui() {
    let (core, ui, dir) = wired("update");
    let abs = dir.join("f.dmg");
    ok(&core, "update.open", json!({ "target": "https://example.com/a" }));
    ok(&core, "update.open", json!({ "target": "ftp://x" }));
    ok(&core, "update.open", json!({ "target": abs.to_string_lossy() }));
    ok(&core, "update.reveal", json!({ "file": abs.to_string_lossy() }));
    ok(&core, "update.reveal", json!({ "file": "rel/x" }));
    assert_eq!(*lock(&ui.urls), vec!["https://example.com/a".to_owned()]);
    assert_eq!(*lock(&ui.opened), vec![abs.clone()]);
    assert_eq!(*lock(&ui.revealed), vec![abs]);
    assert_eq!(ok(&core, "update.restart", json!({})), json!(false));
    assert_eq!(ok(&core, "update.prepare", json!({})), json!({ "ok": false, "error": "install" }));
    done(dir);
}
