use core_vm::agent_tools::turn_review::cp_label;
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::orbit::{OrbitEvent, OrbitView, Reveal};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::dto::Event;
use orrery_win::vm::fixture_orbit::load;
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

const IDLE: &str = "L02";
const OTHER_IDLE: &str = "L05";
const WORKING: &str = "L00";
const CWD: &str = "/Users/dev/load/project-2";

fn fake() -> Arc<FakeChannels> {
    fake_at(jiff::Timestamp::now().as_millisecond())
}

fn fake_at(at: i64) -> Arc<FakeChannels> {
    let list = json!([
        { "id": "c4", "at": at, "label": cp_label("after", IDLE, "Fix bug") },
        { "id": "c3", "at": at - 1000, "label": cp_label("before", IDLE, "Fix bug") },
        { "id": "c2", "at": at - 2000, "label": cp_label("after", "t-other", "Other") },
        { "id": "c1", "at": at - 3000, "label": cp_label("before", "t-other", "Other") },
    ]);
    Arc::new(FakeChannels::default().with("ccm:cp-state", json!({ "ok": true, "root": "/Users/dev/load", "on": true, "list": list })).with(
        "ccm:cp-diff",
        json!({ "ok": true, "files": [{ "path": "src/a.rs", "status": "M", "added": 4, "removed": 1 }, { "path": "src/b.rs", "status": "A", "added": 1, "removed": 0 }] }),
    ))
}

fn boot(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (Entity<OrbitView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let vm = cx.new(|_| VmModel::empty());
    let (snap, spans) = load(jiff::Timestamp::now(), 6, 2);
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])], cx));
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    root.update_in(vcx, |r, window, cx| r.show_page(Page::Orbit, window, cx));
    vcx.run_until_parked();
    let orbit = root.read_with(vcx, |r, _| r.orbit().cloned().expect("orbit"));
    orbit.update(vcx, |o, cx| o.set_board_mode(true, cx));
    vcx.run_until_parked();
    (orbit, vcx)
}

fn local(id: &str) -> SessionRef {
    SessionRef::new("local", id)
}

fn hover(orbit: &Entity<OrbitView>, id: &str, on: bool, cx: &mut VisualTestContext) {
    let r = local(id);
    orbit.update(cx, |o, cx| o.card_hover(r, on, cx));
}

fn wait(ms: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

fn reveal(orbit: &Entity<OrbitView>, id: &str, cx: &mut VisualTestContext) -> Reveal {
    let r = local(id);
    orbit.read_with(cx, |o, cx| o.card_reveal(&r, cx))
}

#[gpui::test]
fn hover_held_150ms_loads_the_terminals_last_turn_once(cx: &mut TestAppContext) {
    let f = fake();
    let (orbit, cx) = boot(cx, f.clone());
    assert_eq!(reveal(&orbit, IDLE, cx), Reveal::Normal);
    hover(&orbit, IDLE, true, cx);
    wait(100, cx);
    assert_eq!(f.called("ccm:cp-state"), 0);
    wait(100, cx);
    assert_eq!(f.called("ccm:cp-state"), 1);
    assert_eq!(f.called("ccm:cp-diff"), 1);
    let calls = f.calls();
    assert_eq!(calls[0].1, vec![json!(CWD)]);
    assert_eq!(calls[1].1, vec![json!({ "root": "/Users/dev/load", "id": "c3", "to": "c4" })]);
    match reveal(&orbit, IDLE, cx) {
        Reveal::Turn { branch, turn } => {
            assert_eq!(branch.as_deref(), Some("main"));
            assert_eq!((turn.files, turn.added, turn.removed), (2, 5, 1));
            assert_eq!((turn.pair.before.as_str(), turn.pair.after.as_str()), ("c3", "c4"));
        }
        other => panic!("{other:?}"),
    }
    hover(&orbit, IDLE, false, cx);
    hover(&orbit, IDLE, true, cx);
    wait(400, cx);
    assert_eq!((f.called("ccm:cp-state"), f.called("ccm:cp-diff")), (1, 1));
}

#[gpui::test]
fn leaving_before_the_hold_cancels_and_working_cards_never_load(cx: &mut TestAppContext) {
    let f = fake();
    let (orbit, cx) = boot(cx, f.clone());
    hover(&orbit, OTHER_IDLE, true, cx);
    wait(100, cx);
    hover(&orbit, OTHER_IDLE, false, cx);
    wait(500, cx);
    assert_eq!(f.called("ccm:cp-state"), 0);
    hover(&orbit, WORKING, true, cx);
    wait(500, cx);
    assert_eq!(f.called("ccm:cp-state"), 0);
    assert_eq!(reveal(&orbit, WORKING, cx), Reveal::Branch("main".into()));
}

#[gpui::test]
fn no_checkpoint_pair_hides_the_line_and_does_not_retry_at_once(cx: &mut TestAppContext) {
    let f = Arc::new(FakeChannels::default().with("ccm:cp-state", json!({ "ok": true, "root": "/r", "on": false, "list": [] })));
    let (orbit, cx) = boot(cx, f.clone());
    hover(&orbit, IDLE, true, cx);
    wait(200, cx);
    assert_eq!((f.called("ccm:cp-state"), f.called("ccm:cp-diff")), (1, 0));
    assert_eq!(reveal(&orbit, IDLE, cx), Reveal::Branch("main".into()));
    hover(&orbit, IDLE, false, cx);
    hover(&orbit, IDLE, true, cx);
    wait(400, cx);
    assert_eq!(f.called("ccm:cp-state"), 1);
}

#[gpui::test]
fn view_diff_emits_the_before_after_pair_of_that_turn(cx: &mut TestAppContext) {
    let f = fake();
    let (orbit, cx) = boot(cx, f.clone());
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    cx.update(|_, cx| cx.subscribe(&orbit, move |_, ev: &OrbitEvent, _| sink.borrow_mut().push(ev.clone())).detach());
    let r = local(IDLE);
    orbit.update(cx, |o, cx| o.open_turn_review(&r, cx));
    assert!(log.borrow().is_empty());
    hover(&orbit, IDLE, true, cx);
    wait(200, cx);
    orbit.update(cx, |o, cx| o.open_turn_review(&r, cx));
    assert_eq!(log.borrow().last(), Some(&OrbitEvent::TurnReview { session: r, root: "/Users/dev/load".into(), before: "c3".into(), after: "c4".into() }));
}

#[gpui::test]
fn a_pair_older_than_the_turn_is_never_shown(cx: &mut TestAppContext) {
    let f = fake_at(jiff::Timestamp::now().as_millisecond() - 600_000);
    let (orbit, cx) = boot(cx, f.clone());
    hover(&orbit, IDLE, true, cx);
    wait(200, cx);
    assert_eq!((f.called("ccm:cp-state"), f.called("ccm:cp-diff")), (1, 0));
    assert_eq!(reveal(&orbit, IDLE, cx), Reveal::Branch("main".into()));
}

#[gpui::test]
fn switching_to_compact_clears_hover_and_cancels_the_pending_load(cx: &mut TestAppContext) {
    let f = fake();
    let (orbit, cx) = boot(cx, f.clone());
    hover(&orbit, IDLE, true, cx);
    wait(100, cx);
    orbit.update(cx, |o, cx| o.toggle_board_compact(cx));
    wait(400, cx);
    assert_eq!(f.called("ccm:cp-state"), 0);
    assert!(!orbit.read_with(cx, |o, _| o.is_revealed(&local(IDLE))));
}
