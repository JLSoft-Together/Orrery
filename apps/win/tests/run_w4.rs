use gpui::{AppContext, SharedString, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::run::{ConfigSheet, ReleaseSheet};
use orrery_win::ui::kit::{SheetModel, SheetView, Step};
use orrery_win::vm::channels::{ChannelEvent, ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
}

fn calls(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn configs(flavor: &str) -> Value {
    json!([{ "id": "c1", "name": "main", "type": "flutter", "cwd": "/p", "shared": false, "mode": "debug", "flavor": flavor, "env": {}, "beforeLaunch": [] }])
}

#[derive(Default, Debug, PartialEq)]
struct Outcome {
    progress: Option<String>,
    note: Option<String>,
}

fn fold(step: &Step, out: &mut Outcome) {
    match step {
        Step::Seq(v) => v.iter().for_each(|s| fold(s, out)),
        Step::Progress(_, label) => out.progress = (!label.is_empty()).then(|| label.to_string()),
        Step::Note(n) => out.note = Some(n.to_string()),
        _ => {}
    }
}

fn outcome(steps: &[Step]) -> Outcome {
    let mut out = Outcome::default();
    steps.iter().for_each(|s| fold(s, &mut out));
    out
}

fn ev(payload: Value) -> ChannelEvent {
    ChannelEvent { name: "ccm:run-event".into(), payload }
}

fn ready_release(cx: &mut TestAppContext) -> ReleaseSheet {
    globals(cx, Arc::new(FakeChannels::default()));
    let mut s = ReleaseSheet::new("/p".into());
    s.parse(&json!({ "ok": true, "apps": [{ "dir": "/p", "name": "Demo", "version": "1.2.0", "variants": ["release"], "rows": [], "green": true }] }));
    s
}

#[gpui::test]
fn config_save_refuses_when_the_file_changed_outside_the_app(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-configs", configs("dev")).with("ccm:run-config-save", json!({ "id": "c1", "name": "main", "type": "flutter", "flavor": "prod", "env": {} })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ConfigSheet::new("/p".into(), Some("c1".into())), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        s.trigger("edit", Some("f:flavor"), None, cx);
        s.set_field("prod", cx);
        s.trigger("apply", None, None, cx);
    });
    fake.set("ccm:run-configs", configs("staging"));
    sheet.update(cx, |s, cx| s.trigger("save", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:run-config-save"), 0, "an outside change must not be overwritten");
    sheet.read_with(cx, |s, _| {
        assert!(s.model().dirty, "the user's edit stays");
        assert!(s.note().is_some_and(|n| n.contains("changed outside")));
    });
}

#[gpui::test]
fn config_save_also_refuses_a_config_deleted_outside(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-configs", configs("dev")));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ConfigSheet::new("/p".into(), Some("c1".into())), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        s.trigger("edit", Some("f:flavor"), None, cx);
        s.set_field("prod", cx);
        s.trigger("apply", None, None, cx);
    });
    fake.set("ccm:run-configs", json!([]));
    sheet.update(cx, |s, cx| s.trigger("save", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:run-config-save"), 0);
}

#[gpui::test]
fn config_save_writes_once_after_an_unchanged_reread_and_allows_a_second_save(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-configs", configs("dev")).with("ccm:run-config-save", json!({ "id": "c1", "name": "main", "type": "flutter", "cwd": "/p", "shared": false, "flavor": "prod", "mode": "debug", "env": {}, "beforeLaunch": [] })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ConfigSheet::new("/p".into(), Some("c1".into())), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        s.trigger("edit", Some("f:flavor"), None, cx);
        s.set_field("prod", cx);
        s.trigger("apply", None, None, cx);
        s.trigger("save", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:run-configs").len(), 2);
    assert_eq!(calls(&fake, "ccm:run-config-save").len(), 1);
    sheet.read_with(cx, |s, _| assert!(!s.model().dirty));
    fake.set("ccm:run-configs", json!([{ "id": "c1", "name": "main", "type": "flutter", "cwd": "/p", "shared": false, "flavor": "prod", "env": {}, "beforeLaunch": [], "mode": "debug" }]));
    sheet.update(cx, |s, cx| {
        s.trigger("edit", Some("f:flavor"), None, cx);
        s.set_field("beta", cx);
        s.trigger("apply", None, None, cx);
        s.trigger("save", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:run-config-save").len(), 2);
}

#[gpui::test]
fn shared_config_shows_a_secret_warning_row_with_status(cx: &mut TestAppContext) {
    globals(cx, Arc::new(FakeChannels::default()));
    let mut m = ConfigSheet::new("/p".into(), None);
    m.parse(&json!([{ "id": "c1", "name": "main", "type": "flutter", "cwd": "/p", "shared": true, "env": { "K": "v" } }]));
    let rows = cx.update(|cx| m.rows(cx));
    let warn = rows.iter().find(|r| r.id == "warn:shared").expect("warning row for a shared config");
    assert!(warn.status.is_some() && !warn.wrap);
    assert!(warn.detail.as_deref().is_some_and(|d| d.contains("plain text")));
    let mut local = ConfigSheet::new("/p".into(), None);
    local.parse(&configs("dev"));
    assert!(!cx.update(|cx| local.rows(cx)).iter().any(|r| r.id == "warn:shared"));
}

#[gpui::test]
fn release_progress_line_reads_the_text_of_object_log_lines(cx: &mut TestAppContext) {
    let mut s = ready_release(cx);
    cx.update(|cx| s.replied("apk", &Ok(json!({ "ok": true, "sessionId": "s1" })), cx));
    let step = cx.update(|cx| s.event(&ev(json!({ "type": "log", "sessionId": "s1", "lines": [{ "stream": "stdout", "text": "Running Gradle task", "at": 1 }, { "stream": "stdout", "text": "Built app-release.apk", "at": 2 }] })), cx));
    assert_eq!(outcome(&[step]).progress.as_deref(), Some("Built app-release.apk"));
    let step = cx.update(|cx| s.event(&ev(json!({ "type": "log", "sessionId": "s1", "lines": ["plain", { "stream": "stderr", "text": "  " }] })), cx));
    assert_eq!(outcome(&[step]).progress.as_deref(), Some("plain"));
    let other = cx.update(|cx| s.event(&ev(json!({ "type": "log", "sessionId": "other", "lines": [{ "text": "x" }] })), cx));
    assert_eq!(other, Step::Nothing);
}

#[gpui::test]
fn release_failure_before_the_start_reply_leaves_the_running_state(cx: &mut TestAppContext) {
    let mut s = ready_release(cx);
    let early = cx.update(|cx| s.event(&ev(json!({ "type": "error", "sessionId": "s1", "error": { "code": "spawn" } })), cx));
    assert_eq!(early, Step::Nothing);
    let step = cx.update(|cx| s.replied("apk", &Ok(json!({ "ok": true, "sessionId": "s1" })), cx));
    let out = outcome(&[step]);
    assert_eq!(out.progress, None, "no running progress after the failure");
    assert!(out.note.is_some_and(|n| n.contains("spawn")));
    assert!(s.session.is_none());
    let foot = cx.update(|cx| s.foot(&[], "", cx));
    assert!(foot.iter().filter(|a| a.id == "apk" || a.id == "aab").all(|a| a.enabled));
}

#[gpui::test]
fn release_end_state_before_the_start_reply_is_replayed(cx: &mut TestAppContext) {
    let mut s = ready_release(cx);
    cx.update(|cx| s.event(&ev(json!({ "type": "session", "session": { "id": "s1", "state": "failed" } })), cx));
    let step = cx.update(|cx| s.replied("apk", &Ok(json!({ "ok": true, "sessionId": "s1" })), cx));
    assert!(s.session.is_none());
    assert!(outcome(&[step]).progress.is_some_and(|p| p.contains("failed")));
}

#[gpui::test]
fn release_start_refused_or_without_session_id_never_looks_running(cx: &mut TestAppContext) {
    let mut s = ready_release(cx);
    let refused = cx.update(|cx| s.replied("apk", &Ok(json!({ "ok": false, "error": "preflight" })), cx));
    let out = outcome(&[Step::Progress(None, SharedString::from("old")), refused]);
    assert_eq!(out.progress, None);
    assert!(out.note.is_some_and(|n| n.contains("preflight")));
    let nosid = cx.update(|cx| s.replied("apk", &Ok(json!({ "ok": true })), cx));
    assert_eq!(outcome(&[nosid]).progress, None);
    assert!(s.session.is_none());
    let err = cx.update(|cx| s.replied("aab", &Err(orrery_win::vm::channels::ChannelError::Offline), cx));
    assert_eq!(outcome(&[err]).progress, None);
}

#[gpui::test]
fn release_error_event_clears_the_progress_line(cx: &mut TestAppContext) {
    let mut s = ready_release(cx);
    cx.update(|cx| s.replied("apk", &Ok(json!({ "ok": true, "sessionId": "s1" })), cx));
    let step = cx.update(|cx| s.event(&ev(json!({ "type": "error", "sessionId": "s1", "error": { "code": "gradle" } })), cx));
    let out = outcome(&[Step::Progress(None, SharedString::from("running")), step]);
    assert_eq!(out.progress, None);
    assert!(out.note.is_some_and(|n| n.contains("gradle")));
}
