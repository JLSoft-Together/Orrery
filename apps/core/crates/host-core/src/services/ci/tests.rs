use std::sync::atomic::Ordering;
use std::sync::Arc;

use serde_json::{json, Value};

use super::*;
use crate::sync::lock;
use crate::testing::{temp_core, FakeEffects, FakeUi};

fn rig(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new());
    core.attach(ui.clone(), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
    (core, ui, dir)
}

fn ev(state: &str, failed: &[&str]) -> Value {
    json!({ "root": "/w/app", "branch": "main", "sha": "abc", "state": state, "failed": failed, "url": "https://github.com/o/r/pull/3", "timedOut": false })
}

#[test]
fn the_verdict_follows_the_web_rules_and_an_unknown_state_shows_nothing() {
    let t = text("en");
    let ok = CiDone::parse(&ev("success", &[])).unwrap();
    assert_eq!((ok.verdict(), ok.title(t)), (Some((Verdict::Ok, false)), Some("CI passed")));
    let bad = CiDone::parse(&ev("failure", &["lint", "test", "build", "deploy"])).unwrap();
    assert_eq!(bad.verdict(), Some((Verdict::Bad, true)));
    assert_eq!(bad.body(), "main: lint, test, build");
    let bare = CiDone::parse(&ev("failure", &[])).unwrap();
    assert_eq!((bare.verdict(), bare.body()), (Some((Verdict::Bad, false)), "main".to_owned()));
    assert_eq!(CiDone::parse(&ev("neutral", &[])).unwrap().title(t), Some("CI finished"));
    assert!(CiDone::parse(&ev("pending", &[])).unwrap().verdict().is_none());
    let mut late = ev("success", &[]);
    late["timedOut"] = json!(true);
    let late = CiDone::parse(&late).unwrap();
    assert_eq!((late.verdict(), late.title(text("vi"))), (Some((Verdict::Idle, false)), Some("CI vẫn chạy sau 60 phút")));
    assert!(CiDone::parse(&json!({ "branch": "x" })).is_none());
}

#[test]
fn only_github_links_survive_parsing_and_the_toast_carries_an_open_action_with_them() {
    let t = text("en");
    let mut evil = ev("success", &[]);
    evil["url"] = json!("https://evil.example/x");
    assert!(CiDone::parse(&evil).unwrap().url.is_none());
    let none = toast_for(t, &CiDone::parse(&evil).unwrap()).unwrap();
    assert!(none.actions.is_empty());
    let bad = toast_for(t, &CiDone::parse(&ev("failure", &["a"])).unwrap()).unwrap();
    assert_eq!((bad.timeout_ms, bad.actions.len(), bad.actions[0].id.as_str()), (Some(12_000), 1, ACTION_OPEN));
    let ok = toast_for(t, &CiDone::parse(&ev("success", &[])).unwrap()).unwrap();
    assert_eq!((ok.timeout_ms, ok.id.as_deref()), (Some(8_000), Some("ci-done-/w/app-main")));
    assert!(toast_for(t, &CiDone::parse(&ev("pending", &[])).unwrap()).is_none());
}

#[test]
fn a_native_gh_event_pushes_one_toast_and_one_notice_with_the_link_while_away() {
    let (core, ui, dir) = rig("ci-event");
    core.emit(EVENT, ev("failure", &["lint"]));
    assert_eq!(core.services().toasts.len(), 1);
    assert_eq!(ui.notice_count(), 1);
    let n = lock(&ui.notices)[0].clone();
    assert_eq!((n.title.as_str(), n.body.as_str(), n.link.as_deref()), (text(&core.locale()).ci_bad, "main: lint", Some("https://github.com/o/r/pull/3")));
    core.emit(EVENT, ev("pending", &[]));
    assert_eq!((core.services().toasts.len(), ui.notice_count()), (1, 1));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_focused_window_or_a_turned_off_notify_pref_gets_the_toast_but_no_os_notice() {
    let (core, ui, dir) = rig("ci-focus");
    ui.focused.store(true, Ordering::SeqCst);
    assert!(on_event(&core, &ev("success", &[])));
    assert_eq!(ui.notice_count(), 0);
    ui.focused.store(false, Ordering::SeqCst);
    std::fs::create_dir_all(&dir).unwrap();
    let prefs = Arc::new(core_prefs::Prefs::open(&dir).unwrap());
    core.use_prefs(prefs.clone());
    prefs.apply(&[core_prefs::PrefOp::Set { key: KEY_NOTIFY.to_owned(), value: "0".to_owned() }]).unwrap();
    assert!(on_event(&core, &ev("success", &[])));
    assert_eq!(ui.notice_count(), 0);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn share_mode_hides_the_notice_text_and_link() {
    let (core, ui, dir) = rig("ci-share");
    core.services().set_share(true);
    assert!(on_event(&core, &ev("failure", &["lint"])));
    let n = lock(&ui.notices)[0].clone();
    assert_eq!(n.title, text(&core.locale()).hidden_toast);
    assert!(n.body.is_empty() && n.link.is_none());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn tapping_open_opens_the_remembered_github_url_once_known_and_nothing_else() {
    let (core, ui, dir) = rig("ci-act");
    on_event(&core, &ev("success", &[]));
    let id = "ci-done-/w/app-main";
    assert!(on_act(&core, id, ACTION_OPEN));
    assert_eq!(*lock(&ui.urls), vec!["https://github.com/o/r/pull/3".to_owned()]);
    assert!(!on_act(&core, id, "other"));
    assert!(on_act(&core, "unknown-toast", ACTION_OPEN));
    assert_eq!(lock(&ui.urls).len(), 1);
    core.services().toasts.act(&core, id, ACTION_OPEN);
    assert_eq!(lock(&ui.urls).len(), 2);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_page_shell_keeps_its_own_ci_toast() {
    let (core, dir) = temp_core("ci-page");
    let ui = Arc::new(FakeUi::new());
    core.attach(ui.clone(), crate::ShellKind::Page(Arc::new(crate::testing::FakeWorkspace::new())));
    core.emit(EVENT, ev("success", &[]));
    assert_eq!((core.services().toasts.len(), ui.notice_count()), (0, 0));
    assert!(ui.emitted().iter().any(|(_, e, _)| e == EVENT));
    let _ = std::fs::remove_dir_all(dir);
}
