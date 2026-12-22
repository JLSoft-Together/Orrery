use gpui::{AppContext, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::run::{CHECK_TIMEOUT, ReleaseCheckSheet};
use orrery_win::ui::kit::{SheetModel, SheetState, SheetView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::status::Status;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

fn globals(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
}

fn calls(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn checked() -> Value {
    json!({ "ok": true, "root": "/p", "checkedAt": 1, "apps": [{ "kind": "flutter", "dir": "/p", "name": "Demo", "version": { "code": 3, "name": "1.0" }, "released": null, "cert": null, "findings": [
        { "rule": "version-code", "section": "version", "status": "fail", "detail": "notRaised", "params": { "code": 3, "prev": 4 }, "file": "pubspec.yaml", "line": 5 },
        { "rule": "minify", "section": "build", "status": "warn", "detail": "off", "file": "android/app/build.gradle", "line": null },
        { "rule": "debuggable", "section": "build", "status": "ok", "detail": "off", "file": null, "line": null },
        { "rule": "cert", "section": "signing", "status": "weird", "detail": "notVerified", "file": null, "line": null }
    ] }] })
}

#[gpui::test]
fn release_check_lists_findings_with_status_and_only_reads(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:release-check", checked()));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ReleaseCheckSheet::new("/p".into()), cx));
    cx.run_until_parked();
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    let states: Vec<Status> = rows.iter().map(|r| r.status.as_ref().expect("status").0).collect();
    assert_eq!(states, [Status::Error, Status::Waiting, Status::Done, Status::Unknown]);
    assert_eq!(rows[0].meta.as_deref(), Some("pubspec.yaml:5"));
    let first = rows[0].detail.clone().unwrap_or_default();
    assert!(first.contains('3') && first.contains('4') && !first.contains('{'), "{first}");
    assert!(rows.iter().all(|r| r.wrap && !r.title.starts_with("releaseCheck.")));
    sheet.update(cx, |s, cx| s.trigger("rerun", None, None, cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:release-check"), vec![vec![json!("/p")], vec![json!("/p")]]);
    assert_eq!(fake.calls().iter().filter(|(c, _)| c.starts_with("ccm:release-")).count(), 2);
}

#[gpui::test]
fn release_check_shows_core_error_codes(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:release-check", json!({ "ok": false, "error": "no-app" })));
    globals(cx, fake);
    let sheet = cx.new(|cx| SheetView::new(ReleaseCheckSheet::new("/p".into()), cx));
    cx.run_until_parked();
    let (_, body) = sheet.read_with(cx, |s, cx| s.model().empty(cx));
    assert!(body.contains("No Android app"), "{body}");
}

#[gpui::test]
fn release_check_times_out_ignores_the_late_reply_and_retries(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:release-check", checked()));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ReleaseCheckSheet::new("/p".into()), cx));
    sheet.update(cx, |s, cx| {
        assert_eq!(*s.state(), SheetState::Loading);
        s.expire(s.turn(), CHECK_TIMEOUT, cx);
    });
    cx.run_until_parked();
    sheet.read_with(cx, |s, cx| {
        assert!(matches!(s.state(), SheetState::Failed(e) if e.contains("30")));
        assert!(s.model().rows(cx).is_empty());
    });
    sheet.update(cx, |s, cx| s.trigger("rerun", None, None, cx));
    cx.run_until_parked();
    sheet.read_with(cx, |s, _| assert_eq!(*s.state(), SheetState::Ready));
    cx.executor().advance_clock(CHECK_TIMEOUT + Duration::from_secs(1));
    cx.run_until_parked();
    sheet.read_with(cx, |s, _| assert_eq!(*s.state(), SheetState::Ready));
}

