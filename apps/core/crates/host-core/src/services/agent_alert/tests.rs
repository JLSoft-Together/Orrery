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

#[test]
fn the_four_agent_alerts_reach_the_shell_and_the_kinds_the_shell_reports_itself_do_not() {
    let r = Rig::new("agent-alert-kinds");
    for kind in ["stuck", "loop", "context"] {
        deliver(&r.core, &toast(kind, Some("t1")));
    }
    deliver(&r.core, &toast("limit", None));
    for kind in ["waiting", "done", "job", "idle", "sensitive", "disk", "note", "test", ""] {
        deliver(&r.core, &toast(kind, None));
    }
    let shown = lock(&r.ui.notices).clone();
    assert_eq!(shown.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), ["stuck", "loop", "context", "limit"]);
    assert!(shown.iter().all(|n| n.silent && n.dismiss.is_none() && n.link.as_deref() == Some("agent-monitor://focus?k=1&t=t1")));
}

#[test]
fn each_switch_the_master_switch_and_a_focused_window_hold_it_back() {
    let r = Rig::new("agent-alert-switch");
    for (kind, key) in KINDS {
        assert!(allowed(&r.core, kind, Some("t1"), 0));
        assert!(app_flags::set(&r.core, &[(key.to_owned(), false)]));
        assert!(!allowed(&r.core, kind, Some("t1"), 0), "{kind}");
        assert!(app_flags::set(&r.core, &[(key.to_owned(), true)]));
        assert!(allowed(&r.core, kind, Some("t1"), 0));
    }
    assert!(app_flags::set(&r.core, &[(KEY_NOTIFY.to_owned(), false)]));
    assert!(!allowed(&r.core, "stuck", Some("t1"), 0));
    assert!(app_flags::set(&r.core, &[(KEY_NOTIFY.to_owned(), true)]));
    r.ui.focused.store(true, Ordering::SeqCst);
    assert!(!allowed(&r.core, "stuck", Some("t1"), 0));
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
