use std::sync::Arc;

use super::*;
use crate::testing::{temp_core, FakeUi, FakeWorkspace};
use crate::ShellKind;

fn host_for(core: &Arc<HostCore>) -> CoreHost {
    CoreHost { core: Arc::downgrade(core), power: core_desk::power::native::power() }
}

fn attached(tag: &str, workspace: FakeWorkspace) -> (Arc<HostCore>, Arc<FakeUi>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(workspace)));
    (core, ui, dir)
}

#[test]
fn an_offline_workspace_answers_a_phone_ask_with_offline() {
    let (core, _ui, dir) = attached("remote-ask", FakeWorkspace::new());
    let host = host_for(&core);
    assert!(matches!(host.ask("session.list", Value::Null), Asked::Offline));
    assert!(matches!(host.ask("no.such.action", Value::Null), Asked::Offline));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_online_workspace_reply_reaches_the_phone() {
    let action = WorkspaceAction::parse("session.list").expect("action");
    let (core, _ui, dir) = attached("remote-ask-on", FakeWorkspace::new().online().reply(action, json!({ "ok": true })));
    let host = host_for(&core);
    match host.ask("session.list", Value::Null) {
        Asked::Reply(v) => assert_eq!(v, json!({ "ok": true })),
        Asked::Offline => panic!("offline"),
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_dropped_core_answers_offline_and_empty() {
    let (core, dir) = temp_core("remote-dropped");
    let host = host_for(&core);
    drop(core);
    assert!(matches!(host.ask("session.list", Value::Null), Asked::Offline));
    assert!(host.pty().is_none());
    assert!(host.bundled_apk().is_none());
    assert_eq!(host.save_apk(&dir, "x.apk"), Ok(None));
    assert_eq!(host.welcome().locale, "en");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn notices_dialogs_and_resources_go_through_the_host_ui() {
    let (core, ui, dir) = attached("remote-ui", FakeWorkspace::new());
    let host = host_for(&core);
    host.notify("Paired", "Pixel 8");
    assert_eq!(ui.notice_count(), 1);
    assert!(host.pick_apk().is_none());
    assert_eq!(lock(&ui.picks)[0].filters, vec![("APK".to_owned(), vec!["apk".to_owned()])]);
    let res = dir.join("res");
    std::fs::create_dir_all(res.join("apk")).unwrap();
    std::fs::write(res.join("apk/version.txt"), " 1.2.3\n").unwrap();
    *lock(&ui.resources) = Some(res.clone());
    let (apk, version) = host.bundled_apk().unwrap();
    assert_eq!((apk, version.as_str()), (res.join("apk/orrery-remote.apk"), "1.2.3"));
    let src = dir.join("in.apk");
    std::fs::write(&src, b"APK").unwrap();
    let dest = dir.join("out.apk");
    *lock(&ui.save_answer) = Some(dest.clone());
    assert_eq!(host.save_apk(&src, "orrery.apk"), Ok(Some(dest.clone())));
    assert_eq!(std::fs::read(&dest).unwrap(), b"APK");
    assert_eq!(lock(&ui.saves)[0].name.as_deref(), Some("orrery.apk"));
    assert_eq!(host.welcome().version, "9.9.9");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_relay_delete_confirm_follows_the_locale() {
    assert_eq!(delete_confirm_text("vi").2, "Xoá Worker");
    assert_eq!(delete_confirm_text("en").2, "Delete Worker");
}

#[test]
fn hooks_are_quiet_until_the_remote_is_installed() {
    let (core, dir) = temp_core("remote-none");
    assert!(core.remote().is_none());
    assert!(!ask_device(&core, "remote:p1", &json!({})));
    run_event(&core, &json!({}));
    prompts_changed(&core, &json!({ "count": 2 }));
    note_episode(&core, &json!({}));
    shutdown(&core);
    assert!(is_viewer_owner("remote:p1"));
    assert!(!is_viewer_owner("main"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_phone_secret_check_follows_the_desktop_setting_and_is_on_without_prefs() {
    let (core, dir) = temp_core("remote-guard");
    let host = host_for(&core);
    assert!(host.secret_guard());
    let prefs = Arc::new(core_prefs::Prefs::open(&dir).unwrap());
    core.use_prefs(prefs.clone());
    assert!(host.secret_guard());
    for (value, on) in [("0", false), ("1", true)] {
        prefs.apply(&[core_prefs::PrefOp::Set { key: super::super::secret_gate::PREF.into(), value: value.into() }]).unwrap();
        assert_eq!(host.secret_guard(), on, "{value}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
