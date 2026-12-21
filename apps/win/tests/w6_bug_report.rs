use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;

fn preview() -> serde_json::Value {
    json!({"ok": true, "limit": 1_000_000.0, "items": [
        {"name": "logs/app.log", "bytes": 2048.0, "kind": "log"},
        {"name": "crashes/events.txt", "bytes": 512.0, "kind": "crash"},
        {"name": "dumps/a.dmp", "bytes": 5_000_000.0, "kind": "dump"}
    ]})
}

fn open(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (gpui::Entity<SettingsView>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let about = AboutInfo { version: "5.0.0".into(), build: "debug arm64".into(), prefs_dir: Some("/Users/someone/.orrery ghp_abcdefghijklmnopqrstuvwxyz0123456789".into()), gpui: String::new() };
    let (v, vcx) = cx.add_window_view(move |_, cx| SettingsView::new(SettingsPage::About, Vec::new(), about, cx));
    vcx.run_until_parked();
    (v, vcx)
}

#[gpui::test]
fn dialog_shows_a_masked_diagnostics_text_and_dumps_stay_off_by_default(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:bug-report-preview", preview()));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| s.open_bug(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:bug-report-preview"), 1);
    let page = v.read_with(cx, |s, _| s.bug_page().to_owned());
    assert!(page.starts_with("Orrery 5.0.0"));
    assert!(!page.contains("ghp_abcdefghijklmnop"), "{page}");
    assert!(v.read_with(cx, |s, _| s.bug_preview().is_some() && !s.bug_dumps()));
    let over = v.read_with(cx, |s, _| s.bug_preview().unwrap().over(true));
    assert!(over);
    assert!(cx.debug_bounds("kit.dialog.bug-report").is_some());
}

#[gpui::test]
fn save_sends_the_masked_page_and_reports_the_result(cx: &mut TestAppContext) {
    let saved = json!({"ok": true, "path": "C:\\r\\orrery-bugreport.zip", "bytes": 100, "files": 4.0, "cut": ["logs/app.log"], "skipped": []});
    let fake = Arc::new(FakeChannels::default().with("ccm:bug-report-preview", preview()).with("ccm:bug-report-save", saved));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| {
        s.open_bug(cx);
    });
    cx.run_until_parked();
    v.update(cx, |s, cx| {
        s.toggle_bug_dumps(cx);
        s.save_bug(cx);
    });
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:bug-report-save").unwrap();
    let arg = &call.1[0];
    assert_eq!(arg["dumps"], json!(true));
    assert!(!arg["page"].as_str().unwrap().contains("ghp_abcdefghijklmnop"));
    assert_eq!(arg["errors"], json!(""));
    let s = v.read_with(cx, |s, _| s.bug_saved().cloned()).unwrap();
    assert_eq!((s.files, s.cut, s.skipped), (4, 1, 0));
    assert!(v.read_with(cx, |s, _| s.bug_preview().is_none()));
}

#[gpui::test]
fn cancel_from_the_save_dialog_keeps_it_open_and_io_failure_shows_a_key(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:bug-report-preview", preview()).with("ccm:bug-report-save", json!({"ok": false, "code": "cancel"})));
    let (v, cx) = open(cx, fake.clone());
    v.update(cx, |s, cx| s.open_bug(cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.save_bug(cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |s, _| s.bug_preview().is_some() && s.bug_failure().is_none()));
    fake.set("ccm:bug-report-save", json!({"ok": false, "code": "io"}));
    v.update(cx, |s, cx| s.save_bug(cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.bug_failure()), Some("w6.bug.err.io"));
    v.update(cx, |s, cx| s.close_bug(cx));
    assert!(v.read_with(cx, |s, _| s.bug_preview().is_none()));
}
