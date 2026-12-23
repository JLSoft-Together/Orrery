use std::sync::atomic::Ordering;
use std::sync::Arc;

use serde_json::{json, Value};

use super::*;
use crate::services::app_flags;
use crate::services::notify::deliver;
use crate::sync::lock;
use crate::testing::{temp_core, FakeEffects, FakeUi};

struct Rig {
    core: Arc<HostCore>,
    ui: Arc<FakeUi>,
    dir: std::path::PathBuf,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let (core, dir) = temp_core(tag);
        let ui = Arc::new(FakeUi::new());
        core.attach(ui.clone(), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
        core.use_prefs(Arc::new(core_prefs::Prefs::open(&dir).expect("prefs")));
        Rig { core, ui, dir }
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn toast(kind: &str, terminal: Option<&str>) -> Value {
    let mut v = json!({ "type": "toast.show", "tag": format!("tag-{kind}"), "persistent": false, "title": kind, "body": "b", "url": "agent-monitor://focus?k=1&t=t1", "open": "Open", "dismiss": "Dismiss", "kind": kind });
    if let Some(id) = terminal {
        v["terminalId"] = json!(id);
    }
    v
}

fn note(event: &str) -> Value {
    let mut v = toast("note", Some("t1"));
    v["event"] = json!(event);
    v
}

#[test]
fn every_kind_reaches_the_shell_except_the_two_it_reports_itself() {
    let r = Rig::new("agent-alert-kinds");
    for kind in ["stuck", "loop", "context", "job", "sensitive"] {
        deliver(&r.core, &toast(kind, Some("t1")));
    }
    deliver(&r.core, &note("waiting"));
    for kind in ["limit", "idle", "disk", "job", "test"] {
        deliver(&r.core, &toast(kind, None));
    }
    for kind in ["waiting", "done", "note", "group", ""] {
        deliver(&r.core, &toast(kind, None));
    }
    let shown = lock(&r.ui.notices).clone();
    assert_eq!(shown.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), ["stuck", "loop", "context", "job", "sensitive", "note", "limit", "idle", "disk", "job", "test"]);
    assert!(shown.iter().all(|n| n.silent && n.dismiss.is_none() && n.link.as_deref() == Some("agent-monitor://focus?k=1&t=t1")));
}

#[test]
fn each_switch_the_master_switch_and_a_focused_window_hold_it_back() {
    let r = Rig::new("agent-alert-switch");
    let noted = |event: &'static str| Alert { kind: "note", event: Some(event), terminal: Some("t1") };
    let mut ruled: Vec<(Alert, &str)> = KINDS.iter().map(|(kind, key)| (about(kind), *key)).collect();
    ruled.extend([(noted("waiting"), KEY_WAITING), (noted("done"), KEY_DONE)]);
    for (alert, key) in &ruled {
        assert!(allowed(&r.core, alert, 0));
        assert!(app_flags::set(&r.core, &[((*key).to_owned(), false)]));
        assert!(!allowed(&r.core, alert, 0), "{alert:?}");
        assert!(app_flags::set(&r.core, &[((*key).to_owned(), true)]));
        assert!(allowed(&r.core, alert, 0));
    }
    let free = ["job", "sensitive", "idle", "disk"].map(about);
    let every: Vec<Alert> = ruled.iter().map(|(a, _)| *a).chain(free).collect();
    assert!(every.iter().all(|a| allowed(&r.core, a, 0)));
    assert!(app_flags::set(&r.core, &[(KEY_NOTIFY.to_owned(), false)]));
    assert!(every.iter().all(|a| !allowed(&r.core, a, 0)));
    assert!(app_flags::set(&r.core, &[(KEY_NOTIFY.to_owned(), true)]));
    r.ui.focused.store(true, Ordering::SeqCst);
    assert!(every.iter().all(|a| !allowed(&r.core, a, 0)));
    assert!(allowed(&r.core, &Alert { terminal: None, ..about("test") }, 0));
}

fn about(kind: &str) -> Alert<'_> {
    Alert { kind, event: None, terminal: Some("t1") }
}

fn state(status: &str, waiting_for: Option<&str>) -> MonitorState {
    let t: core_store::TerminalSession = serde_json::from_value(json!({ "id": "t1", "title": "t", "status": status, "waitingFor": waiting_for })).unwrap();
    let mut st = MonitorState::default();
    st.terminals.replace_all([&t]);
    st
}

#[test]
fn each_kind_has_the_switch_and_the_project_level_that_rule_it() {
    use core_vm::notify::level::{level_allows, NotifyLevel};
    let noted = |event: &'static str| Alert { event: Some(event), ..about("note") };
    for (alert, key, while_waiting_only) in [
        (about("job"), None, true),
        (about("sensitive"), None, false),
        (noted("waiting"), Some(KEY_WAITING), true),
        (noted("done"), Some(KEY_DONE), false),
        (about("stuck"), Some(KEY_STUCK), false),
    ] {
        let (got, level) = alert.rule().unwrap();
        assert_eq!(got, key, "{alert:?}");
        assert!(level_allows(NotifyLevel::All, level));
        assert!(!level_allows(NotifyLevel::Off, level));
        assert_eq!(level_allows(NotifyLevel::Waiting, level), while_waiting_only, "{alert:?}");
    }
}

#[test]
fn a_permission_prompt_the_shell_reports_replaces_the_sensitive_and_job_alerts() {
    let r = Rig::new("agent-alert-pair");
    let (prompt, question, busy) = (state("waiting", Some("permission prompt")), state("waiting", Some("input needed")), state("working", None));
    for (st, sensitive, job) in [(&prompt, false, false), (&question, true, false), (&busy, true, true)] {
        assert_eq!(allowed_in(&r.core, st, &about("sensitive"), 0), sensitive);
        assert_eq!(allowed_in(&r.core, st, &about("job"), 0), job);
        assert!(allowed_in(&r.core, st, &Alert { event: Some("waiting"), ..about("note") }, 0));
    }
    assert!(app_flags::set(&r.core, &[(KEY_WAITING.to_owned(), false)]));
    assert!(allowed_in(&r.core, &prompt, &about("sensitive"), 0));
    assert!(allowed_in(&r.core, &prompt, &about("job"), 0));
}

#[test]
fn an_alert_shown_just_before_the_prompt_is_taken_back_once() {
    let r = Rig::new("agent-alert-take");
    let recent = Mutex::new(Recent::default());
    let (prompt, busy) = (state("waiting", Some("permission prompt")), state("working", None));
    let shown = |kind: &str, tag: &str, at: i64| lock(&recent).add(&about(kind), tag, at);
    shown("sensitive", "s", 0);
    shown("job", "j", 0);
    shown("stuck", "x", 0);
    withdraw_told(&r.core, &recent, &busy, 1000);
    assert!(lock(&r.ui.withdrawn).is_empty());
    withdraw_told(&r.core, &recent, &prompt, 2000);
    withdraw_told(&r.core, &recent, &prompt, 3000);
    assert_eq!(*lock(&r.ui.withdrawn), ["s", "j"]);
    shown("sensitive", "late", 10_000);
    withdraw_told(&r.core, &recent, &prompt, 20_001);
    shown("sensitive", "kept", 30_000);
    assert!(app_flags::set(&r.core, &[(KEY_WAITING.to_owned(), false)]));
    withdraw_told(&r.core, &recent, &prompt, 30_001);
    assert_eq!(lock(&r.ui.withdrawn).len(), 2);
}

#[test]
fn a_snoozed_session_stays_quiet_until_the_snooze_ends() {
    let snoozes = serde_json::from_value(json!({ "t1": { "until": 1000 } })).unwrap();
    let st = MonitorState { snoozes, ..Default::default() };
    assert!(snoozed(&st, "t1", 999));
    assert!(!snoozed(&st, "t1", 1000));
    assert!(!snoozed(&st, "t2", 0));
}

#[test]
fn a_limit_window_already_reported_is_recognised_after_a_restart() {
    let at = "2026-12-23T10:00:00.000Z";
    assert!(same_window(Some(at), at));
    assert!(same_window(Some(at), "2026-12-23T10:00:07.000Z"));
    assert!(!same_window(Some(at), "2026-12-23T15:00:00.000Z"));
    assert!(!same_window(None, at));
    assert!(same_window(Some("odd"), "odd"));
}
