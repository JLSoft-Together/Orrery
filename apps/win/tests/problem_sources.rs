use super::files_w5_kit;

use files_w5_kit::{paint, wait};
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::FilesView;
use orrery_win::term::problem_scan;
use orrery_win::term::remote::{PaneHost, PaneOpen};
use orrery_win::term::session::{RemotePty, TermFeed};
use orrery_win::term::TerminalView;
use orrery_win::vm::channels::{ChannelHub, Channels, FakeChannels, publish};
use orrery_win::vm::check_problems::{CheckPhase, CheckPick};
use orrery_win::vm::files::LocalFileSource;
use orrery_win::vm::problem_store;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;

struct Pty;

impl RemotePty for Pty {
    fn input(&self, _: &[u8]) -> bool {
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

#[derive(Default)]
struct Host(Mutex<Vec<TermFeed>>);

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        self.0.lock().push(feed);
        Ok(Box::new(Pty))
    }
}

struct World<'a> {
    hub: Arc<FakeChannels>,
    files: Entity<FilesView>,
    cx: &'a mut VisualTestContext,
}

fn check_reply(code: i64, message: &str) -> Value {
    json!({"ok": true, "code": code, "ms": 1500, "errorsTruncated": false, "tail": "", "errors": [{"file": "/r/src/a.rs", "line": 2, "col": 1, "message": message, "severity": "error"}]})
}

fn world(cx: &mut TestAppContext) -> World<'_> {
    let hub = Arc::new(
        FakeChannels::default()
            .with("ccm:scripts", json!({"dir": "/r", "groups": [{"source": "npm", "file": null, "items": [{"name": "lint", "run": "npm run lint"}]}]}))
            .with("ccm:check-run", check_reply(1, "TS1: from check"))
            .with("ccm:check-cancel", json!(true)),
    );
    let dynamic: Arc<dyn Channels> = hub.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(dynamic)));
    let (files, cx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
    cx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(800.0)));
    paint(cx);
    World { hub, files, cx }
}

fn pane(w: &mut World, cwd: &str) -> (Entity<TerminalView>, TermFeed) {
    let host = Arc::new(Host::default());
    let dynamic: Arc<dyn PaneHost> = host.clone();
    let view = w.cx.update(|_, app| app.new(|cx| TerminalView::hub_shell(Some(cwd.to_owned()), dynamic, cx)));
    w.cx.update(|_, app| problem_scan::watch(&view, Some(cwd.to_owned()), app));
    w.cx.run_until_parked();
    let feed = host.0.lock()[0].clone();
    (view, feed)
}

fn print(w: &mut World, feed: &TermFeed, text: &str) {
    feed.data(text.as_bytes());
    wait(1100, w.cx);
    wait(200, w.cx);
}

fn shown(w: &mut World) -> Vec<String> {
    let store = w.cx.update(|_, app| problem_store::store(app)).expect("store");
    w.cx.update(|_, app| {
        store.read(app).runs(app).into_iter().flat_map(|r| r.errors.into_iter().map(move |p| format!("{} {}:{} {}", r.label, p.file, p.line, p.message))).collect()
    })
}

fn run_lint(w: &mut World) {
    w.files.update(w.cx, |v, cx| v.start_check(CheckPick { source: "npm".into(), name: "lint".into(), run: "npm run lint".into() }, cx));
    wait(200, w.cx);
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    paint(cx);
    let at = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn")).center();
    cx.simulate_click(at, gpui::Modifiers::none());
    paint(cx);
}

const TSC: &str = "src/a.rs(3,1): error TS2: from term\r\n";

#[gpui::test]
fn a_check_runs_only_when_clicked_and_fills_the_bar(cx: &mut TestAppContext) {
    let mut w = world(cx);
    assert_eq!(w.hub.called("ccm:check-run"), 0);
    click(w.cx, "files-check");
    assert_eq!(w.files.read_with(w.cx, |v, _| v.check_options().len()), 1);
    assert_eq!(w.hub.called("ccm:check-run"), 0);
    click(w.cx, "files-check-opt-0");
    wait(200, w.cx);
    let args = w.hub.calls().into_iter().find(|c| c.0 == "ccm:check-run").expect("called").1;
    assert_eq!(args, vec![json!({"dir": "/r", "check": {"source": "npm", "name": "lint"}})]);
    let state = w.files.read_with(w.cx, |v, cx| v.check_state(cx)).expect("state");
    assert_eq!((state.phase, state.counts()), (CheckPhase::Failed(Some(1)), (1, 0)));
    assert_eq!(shown(&mut w), ["Check: lint /r/src/a.rs:2 TS1: from check"]);
    w.hub.set("ccm:check-run", json!({"ok": true, "code": 0, "ms": 3, "errors": [], "errorsTruncated": false, "tail": ""}));
    click(w.cx, "files-check-again");
    wait(200, w.cx);
    assert_eq!(w.files.read_with(w.cx, |v, cx| v.check_state(cx).map(|s| s.phase)), Some(CheckPhase::Passed));
    assert!(shown(&mut w).is_empty());
}

#[gpui::test]
fn cancel_reaches_the_core_and_reads_as_cancelled(cx: &mut TestAppContext) {
    let w = world(cx);
    w.hub.set("ccm:check-run", json!({"ok": false, "error": "cancelled"}));
    w.files.update(w.cx, |v, cx| {
        v.start_check(CheckPick { source: "npm".into(), name: "lint".into(), run: "x".into() }, cx);
        v.cancel_check(cx);
    });
    wait(200, w.cx);
    assert_eq!(w.hub.called("ccm:check-cancel"), 1);
    assert_eq!(w.files.read_with(w.cx, |v, cx| v.check_state(cx).map(|s| s.phase)), Some(CheckPhase::Cancelled));
}

#[gpui::test]
fn terminal_output_in_the_root_is_scanned_and_other_panes_are_not(cx: &mut TestAppContext) {
    let mut w = world(cx);
    let (_other, elsewhere) = pane(&mut w, "/elsewhere");
    print(&mut w, &elsewhere, "/r/src/z.rs(1,1): error TS9: outside\r\n");
    assert!(shown(&mut w).is_empty());
    assert_eq!(w.cx.update(|_, app| problem_scan::scans(app)), 0);
    let (_view, feed) = pane(&mut w, "/r");
    print(&mut w, &feed, TSC);
    assert_eq!(shown(&mut w), ["Terminal /r/src/a.rs:3 TS2: from term"]);
}

#[gpui::test]
fn enter_a_new_command_close_and_clear_expire_terminal_problems(cx: &mut TestAppContext) {
    let mut w = world(cx);
    let (view, feed) = pane(&mut w, "/r");
    print(&mut w, &feed, TSC);
    assert_eq!(shown(&mut w).len(), 1);
    view.update(w.cx, |v, cx| v.paste_text("tsc\n", cx));
    print(&mut w, &feed, "tsc\r\nok\r\n");
    assert!(shown(&mut w).is_empty());
    print(&mut w, &feed, TSC);
    assert_eq!(shown(&mut w).len(), 1);
    feed.marks().lock().running(Some(7));
    feed.wake();
    wait(200, w.cx);
    assert!(shown(&mut w).is_empty());
    print(&mut w, &feed, TSC);
    assert_eq!(shown(&mut w).len(), 1);
    w.files.update(w.cx, |v, cx| v.clear_problems(cx));
    print(&mut w, &feed, "more\r\n");
    assert!(shown(&mut w).is_empty());
    print(&mut w, &feed, TSC);
    assert_eq!(shown(&mut w).len(), 1);
    drop(view);
    w.cx.update(|_, _| {});
    wait(200, w.cx);
    assert!(shown(&mut w).is_empty());
}

#[gpui::test]
fn sources_keep_their_own_slot_and_repeat_errors_once(cx: &mut TestAppContext) {
    let mut w = world(cx);
    let (view, feed) = pane(&mut w, "/r");
    w.cx.update(|_, app| {
        publish("ccm:run-event", json!({"type": "session", "session": {"id": "s", "configId": "c", "configName": "app", "type": "android", "cwd": "/r", "startedAt": 1.0, "state": "building"}}), app);
        publish("ccm:run-event", json!({"type": "error", "sessionId": "s", "error": {"file": "/r/src/a.rs", "line": 1, "col": 1, "message": "from run", "severity": "error"}}), app);
    });
    run_lint(&mut w);
    print(&mut w, &feed, "src/a.rs(2,9): error TS1: from check\r\nsrc/a.rs(3,1): error TS2: from term\r\n");
    assert_eq!(shown(&mut w), ["Run: app /r/src/a.rs:1 from run", "Check: lint /r/src/a.rs:2 TS1: from check", "Terminal /r/src/a.rs:3 TS2: from term"]);
    view.update(w.cx, |v, cx| v.paste_text("x\n", cx));
    print(&mut w, &feed, "x\r\n");
    assert_eq!(shown(&mut w).len(), 2);
    w.files.update(w.cx, |v, cx| v.clear_problems(cx));
    wait(200, w.cx);
    assert!(shown(&mut w).is_empty());
}

#[gpui::test]
fn heavy_output_is_scanned_once_per_beat_and_stays_bounded(cx: &mut TestAppContext) {
    let mut w = world(cx);
    let (_view, feed) = pane(&mut w, "/r");
    let before = w.cx.update(|_, app| problem_scan::scans(app));
    for i in 0..200 {
        let block: String = (0..100).map(|n| format!("src/f{i}.rs({},1): error TS1: flood\r\n", n + 1)).collect();
        feed.data(block.as_bytes());
        w.cx.run_until_parked();
    }
    wait(1100, w.cx);
    wait(200, w.cx);
    assert_eq!(w.cx.update(|_, app| problem_scan::scans(app)) - before, 1);
    let all = shown(&mut w);
    assert!(!all.is_empty() && all.len() <= 1000, "{}", all.len());
    assert!(all.iter().any(|l| l.contains("/r/src/f199.rs:100 ")));
}
