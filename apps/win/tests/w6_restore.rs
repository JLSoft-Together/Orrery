use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::prefs_store;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn preview() -> Value {
    json!({
        "ok": true, "token": "tok-1", "file": "orrery-backup-2026-12-21.json", "app": "5.0.0", "platform": "win32", "createdAt": "2026-12-21T08:30:00Z",
        "sections": [{"id": "appearance", "count": 4, "missingPaths": []}, {"id": "run", "count": 2, "missingPaths": ["C:\\gone"]}, {"id": "github", "count": 1, "missingPaths": []}],
        "github": ["octo"]
    })
}

fn open(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (gpui::Entity<SettingsView>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (v, vcx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Data, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (v, vcx)
}

#[gpui::test]
fn pick_opens_the_confirm_dialog_naming_the_file(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:backup-pick", preview()));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| s.start_restore(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:backup-pick"), 1);
    let p = v.read_with(cx, |s, _| s.restore_preview().cloned()).unwrap();
    assert_eq!(p.file, "orrery-backup-2026-12-21.json");
    assert_eq!(v.read_with(cx, |s, _| s.restore_selected().to_vec()), ["appearance", "run", "github"]);
    assert!(cx.debug_bounds("kit.dialog.restore").is_some());
}

#[gpui::test]
fn cancelled_pick_is_silent_and_bad_file_shows_a_key(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:backup-pick", json!({"ok": false, "error": "cancelled"})));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| s.start_restore(cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |s, _| s.restore_preview().is_none()));
    assert_eq!(v.read_with(cx, |s, _| s.restore_failure()), None);
    fake.set("ccm:backup-pick", json!({"ok": false, "error": "invalid"}));
    v.update(cx, |s, cx| s.start_restore(cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.restore_failure()), Some("w6.restore.err.invalid"));
}

#[gpui::test]
fn apply_sends_only_the_picked_sections_and_writes_prefs(cx: &mut TestAppContext) {
    let restored = orrery_win::vm::prefs::Prefs { term_font: 19, ..Default::default() };
    let applied = json!({"ok": true, "local": {orrery_win::host::extras::PAGE_PREFS_KEY: serde_json::to_string(&restored).unwrap()}, "github": [], "stored": false});
    let fake = Arc::new(FakeChannels::default().with("ccm:backup-pick", preview()).with("ccm:backup-apply", applied));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| s.start_restore(cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| {
        s.toggle_restore_section("run", cx);
        s.toggle_restore_section("github", cx);
    });
    assert_eq!(v.read_with(cx, |s, _| s.restore_selected().to_vec()), ["appearance"]);
    v.update(cx, |s, cx| s.apply_restore(cx));
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:backup-apply").unwrap();
    assert_eq!(call.1, vec![json!("tok-1"), json!(["appearance"]), json!("orrery-backup-2026-12-21.json")]);
    assert!(v.read_with(cx, |s, _| s.restore_preview().is_none()));
    assert!(v.read_with(cx, |s, _| s.restore_relaunch()));
    assert_eq!(v.read_with(cx, |s, _| s.note_key()), Some("w6.restore.done"));
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).term_font, 19));
}

#[gpui::test]
fn core_cancel_keeps_the_dialog_and_empty_selection_never_calls_apply(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:backup-pick", preview()).with("ccm:backup-apply", json!({"ok": false, "error": "cancelled"})));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| s.start_restore(cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.apply_restore(cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |s, _| s.restore_preview().is_some()));
    assert_eq!(v.read_with(cx, |s, _| s.restore_failure()), None);
    assert!(!v.read_with(cx, |s, _| s.restore_relaunch()));
    v.update(cx, |s, cx| {
        for id in ["appearance", "run", "github"] {
            s.toggle_restore_section(id, cx);
        }
        s.apply_restore(cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:backup-apply"), 1);
    v.update(cx, |s, cx| s.cancel_restore(cx));
    assert!(v.read_with(cx, |s, _| s.restore_preview().is_none()));
}

#[gpui::test]
fn expired_token_shows_its_key_and_relaunch_calls_the_channel(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:backup-pick", preview()).with("ccm:backup-apply", json!({"ok": false, "error": "expired"})).with("ccm:backup-relaunch", json!(true)));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| s.start_restore(cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.apply_restore(cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.restore_failure()), Some("w6.restore.err.expired"));
    v.update(cx, |s, cx| s.relaunch_app(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:backup-relaunch"), 1);
}

#[gpui::test]
fn restore_saves_the_previous_prefs_and_undo_puts_them_back(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-w6-undo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let restored = orrery_win::vm::prefs::Prefs { term_font: 19, ..Default::default() };
    let applied = json!({"ok": true, "local": {orrery_win::host::extras::PAGE_PREFS_KEY: serde_json::to_string(&restored).unwrap()}, "github": [], "stored": false});
    let fake = Arc::new(FakeChannels::default().with("ccm:backup-pick", preview()).with("ccm:backup-apply", applied));
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(prefs_store::PrefsStore::load(Some(dir.clone())));
        prefs_store::update(cx, |p| p.term_font = 13);
        cx.set_global(ChannelHub(fake.clone()));
    });
    let (v, cx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Data, Vec::new(), AboutInfo::default(), cx));
    cx.run_until_parked();
    assert!(!v.read_with(cx, |s, _| s.undo_available()));
    v.update(cx, |s, cx| s.start_restore(cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.apply_restore(cx));
    cx.executor().advance_clock(std::time::Duration::from_millis(1));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).term_font, 19));
    assert!(v.read_with(cx, |s, _| s.undo_available()));
    let saved = orrery_win::vm::restore_undo::list(&dir);
    assert_eq!(saved.len(), 1);
    assert_eq!(orrery_win::vm::restore_undo::read(&saved[0]).unwrap().term_font, 13);
    v.update(cx, |s, cx| s.undo_restore(cx));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).term_font, 13));
    assert!(!v.read_with(cx, |s, _| s.undo_available()));
    assert_eq!(v.read_with(cx, |s, _| s.note_key()), Some("w6.restore.undone"));
    assert!(orrery_win::vm::restore_undo::list(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
