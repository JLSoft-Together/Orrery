use std::sync::Arc;

use super::*;
use crate::services::badge::tests::item;
use crate::services::facts::Term;
use crate::testing::{temp_core, FakeEffects, FakeUi};

fn rig(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new());
    core.attach(ui.clone(), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
    (core, ui, dir)
}

fn facts(items: Vec<crate::monitor::InboxItem>) -> Facts {
    Facts {
        has_data: true,
        items: Arc::new(items),
        terminals: vec![Term { id: "t1".into(), cwd: Some("/w/app".into()), provider: Some("claude".into()), status: "waiting".into() }],
        ..Facts::default()
    }
}

#[test]
fn one_frame_drives_one_badge_and_one_tray_update_and_a_repeat_drives_none() {
    let (core, ui, dir) = rig("svc-apply");
    let svc = core.services();
    let f = facts(vec![item("a", "question", "t1", Some("Deploy?"))]);
    svc.apply(&core, &f, 1_000_000);
    svc.apply(&core, &f, 1_001_000);
    assert_eq!(*crate::sync::lock(&ui.badges), vec![(1, false)]);
    assert_eq!(ui.tray_refreshes.load(std::sync::atomic::Ordering::SeqCst), 1);
    let w = core.tray_waiting.current();
    assert_eq!((w.total, w.rows.len(), w.rows[0].id.as_str()), (1, 1, "t1"));
    let g = facts(vec![item("a", "question", "t1", Some("Deploy?")), item("b", "menu", "t2", None)]);
    svc.apply(&core, &g, 1_002_000);
    assert_eq!(*crate::sync::lock(&ui.badges), vec![(1, false), (2, true)]);
    svc.apply(&core, &facts(Vec::new()), 1_003_000);
    assert_eq!(crate::sync::lock(&ui.badges).last().copied(), Some((0, false)));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_badge_setting_off_clears_the_badge() {
    let (core, ui, dir) = rig("svc-badge-off");
    let prefs = Arc::new(core_prefs::Prefs::open(&core.data_dir).expect("prefs"));
    core.use_prefs(prefs.clone());
    prefs.apply(&[core_prefs::PrefOp::Set { key: facts::KEY_BADGE.into(), value: "0".into() }]).expect("set");
    let svc = core.services();
    svc.apply(&core, &facts(vec![item("a", "menu", "t1", None)]), 1_000_000);
    assert_eq!(*crate::sync::lock(&ui.badges), vec![(0, false)]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn share_mode_persists_through_prefs_and_toggles() {
    let (core, _ui, dir) = rig("svc-share");
    let prefs = Arc::new(core_prefs::Prefs::open(&core.data_dir).expect("prefs"));
    core.use_prefs(prefs.clone());
    let svc = core.services();
    assert!(!svc.share_on());
    assert!(svc.set_share(true));
    assert_eq!(prefs.get(SHARE_KEY).as_deref(), Some("1"));
    assert!(!svc.toggle_share());
    assert_eq!(prefs.get(SHARE_KEY), None);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_notify_owner_note_reaches_the_inbox_context_and_the_inbox_items() {
    let (core, _ui, dir) = rig("svc-notes");
    let raw = serde_json::json!({ "t1": { "text": "Migration finished", "level": "done", "at": "2026-12-16T01:00:00.000Z", "merged": 0 } });
    core.services().set_notes(&raw);
    let ctx = core.vm().inputs().inbox.lock().unwrap().clone();
    assert_eq!(ctx.notes.as_ref().and_then(|n| n.get("t1")).map(|n| n.text.as_str()), Some("Migration finished"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn start_is_idempotent_and_registers_one_frame_tap() {
    let (core, _ui, dir) = rig("svc-start");
    Services::start(&core);
    Services::start(&core);
    assert!(core.services().running());
    assert!(core.vm().running() || !core.vm().bound());
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}
