use super::*;

fn plan() -> Value {
    json!({ "ok": true, "root": "/p", "apps": [{ "kind": "flutter", "dir": "/p", "name": "Demo", "version": "1.2.0", "variants": ["release", "noAds"], "rows": [{ "id": "keystore", "status": "ok", "detail": "" }, { "id": "admobTest", "status": "warn", "detail": "test id" }], "green": true }] })
}

#[test]
fn plan_then_board_then_gate() {
    let mut s = ReleaseSheet::new("/p".into());
    assert!(s.parse(&plan()));
    assert_eq!(s.load().map(|l| l.0), Some("ccm:release-board"));
    assert!(!s.parse(&json!({ "ok": true, "apps": [{ "dir": "/p", "lastBuild": { "name": "app.apk", "path": "/p/build/app.apk", "kind": "apk", "fileSize": 1024, "versionName": "1.2.0" } }] })));
    assert_eq!(s.apps[0].built.as_ref().map(|b| b.path.as_str()), Some("/p/build/app.apk"));
    assert!(can_build(s.current(), "release") && can_build(s.current(), "noAds"));
    s.apps[0].green = false;
    assert!(!can_build(s.current(), "release"));
    assert!(!can_build(None, "release"));
}

fn run_event(payload: Value) -> ChannelEvent {
    ChannelEvent { name: "ccm:run-event".into(), payload }
}

#[gpui::test]
fn progress_shows_the_text_of_the_last_log_line(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx));
    let mut s = ReleaseSheet::new("/p".into());
    s.session = Some("s1".into());
    let log = run_event(json!({ "type": "log", "sessionId": "s1", "lines": [{ "text": "one", "seq": 1 }, { "text": "Task :app:bundle", "seq": 2 }] }));
    assert_eq!(cx.update(|cx| s.event(&log, cx)), Step::Progress(None, "Task :app:bundle".into()));
    let other = run_event(json!({ "type": "log", "sessionId": "s2", "lines": [{ "text": "x" }] }));
    assert_eq!(cx.update(|cx| s.event(&other, cx)), Step::Nothing);
}

#[gpui::test]
fn a_build_that_ends_before_its_id_is_known_does_not_stay_running(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx));
    let started = Ok(json!({ "ok": true, "sessionId": "s1" }));
    for end in [json!({ "type": "session", "session": { "id": "s1", "state": "failed" } }), json!({ "type": "error", "sessionId": "s1", "error": { "code": "no-sdk" } })] {
        let mut s = ReleaseSheet::new("/p".into());
        assert_eq!(cx.update(|cx| s.event(&run_event(end), cx)), Step::Nothing);
        let step = cx.update(|cx| s.replied("apk", &started, cx));
        assert!(matches!(&step, Step::Seq(v) if matches!(v.as_slice(), [Step::Note(_), Step::Reload])), "{step:?}");
        assert_eq!(s.session, None);
    }
    let mut s = ReleaseSheet::new("/p".into());
    cx.update(|cx| s.replied("apk", &started, cx));
    assert_eq!(s.session.as_deref(), Some("s1"));
    let end = run_event(json!({ "type": "session", "session": { "id": "s1", "state": "exited" } }));
    assert!(matches!(cx.update(|cx| s.event(&end, cx)), Step::Seq(_)));
    assert_eq!(s.session, None);
}
