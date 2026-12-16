use gpui::{AppContext, Entity, IntoElement, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::orbit::{CardItem, GroupBy, LaneRow, OrbitEvent, OrbitView, Step};
use orrery_win::vm::board::BoardColumn;
use orrery_win::vm::dto::Event;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_orbit::load;
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::{Conn, SourceMsg};
use orrery_win::window::main_win::install_globals;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn boot(cx: &mut TestAppContext, vm: Entity<VmModel>) -> (Entity<Root>, Entity<OrbitView>, &mut VisualTestContext) {
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    root.update_in(vcx, |r, window, cx| r.show_page(Page::Orbit, window, cx));
    vcx.run_until_parked();
    let orbit = root.read_with(vcx, |r, _| r.orbit().cloned().expect("orbit"));
    orbit.update(vcx, |o, cx| o.set_board_mode(true, cx));
    vcx.run_until_parked();
    (root, orbit, vcx)
}

fn fixture(cx: &mut TestAppContext) -> (Entity<Root>, Entity<OrbitView>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| {
        let mut m = VmModel::start(Box::new(FixtureSource::new()), false, cx);
        m.set_commands(Arc::new(orrery_win::vm::commands::RecordingCommands::default()));
        m
    });
    cx.run_until_parked();
    boot(cx, vm)
}

fn loaded(cx: &mut TestAppContext, n: usize) -> (Entity<VmModel>, Entity<Root>, Entity<OrbitView>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    let (snap, spans) = load(jiff::Timestamp::now(), n, 2);
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])], cx));
    let (root, orbit, vcx) = boot(cx, vm.clone());
    (vm, root, orbit, vcx)
}

fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let r = root.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(1440.0), px(900.0)), move |_, _| r.into_any_element());
}

fn events(orbit: &Entity<OrbitView>, cx: &mut VisualTestContext) -> Rc<RefCell<Vec<OrbitEvent>>> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    cx.update(|_, cx| cx.subscribe(orbit, move |_, ev: &OrbitEvent, _| sink.borrow_mut().push(ev.clone())).detach());
    log
}

#[gpui::test]
fn group_by_agent_makes_lanes_with_needs_chip(cx: &mut TestAppContext) {
    let (_root, orbit, cx) = fixture(cx);
    orbit.update(cx, |o, cx| {
        assert_eq!(o.group_by(), GroupBy::Status);
        o.set_group_by(GroupBy::Agent, cx);
        let lanes = &o.data().bview.lanes;
        assert_eq!(lanes.iter().map(|l| l.key.as_str()).collect::<Vec<_>>(), ["claude", "codex"]);
        assert_eq!(lanes[1].needs, 1);
        assert_eq!(lanes[0].needs, 0);
        let cards = o.data().bview.rows.iter().filter(|r| matches!(r, LaneRow::Card(_))).count();
        assert_eq!(cards, 3);
    });
}

#[gpui::test]
fn group_by_project_orders_needs_lane_first_and_filter_hides_off_status(cx: &mut TestAppContext) {
    let (_vm, root, orbit, cx) = loaded(cx, 30);
    orbit.update(cx, |o, cx| {
        o.set_group_by(GroupBy::Project, cx);
        let lanes = &o.data().bview.lanes;
        assert_eq!(lanes.len(), 8);
        let first_calm = lanes.iter().position(|l| l.needs == 0).unwrap_or(lanes.len());
        assert!(lanes[..first_calm].iter().all(|l| l.needs > 0));
        assert!(lanes[first_calm..].iter().all(|l| l.needs == 0));
        assert_eq!(o.project_filter(), None);
        assert!(!o.project_pickable());
        o.set_group_by(GroupBy::Status, cx);
        assert!(o.project_pickable());
        o.set_project(Some("project-3".into()), cx);
        assert_eq!(o.project_filter().as_deref(), Some("project-3"));
        assert_eq!(o.data().board.total(), 4);
        o.set_group_by(GroupBy::Agent, cx);
        assert_eq!(o.project_filter(), None);
        let n: usize = o.data().bview.lanes.iter().map(|l| l.active.len() + l.ended.len()).sum();
        assert_eq!(n, 30);
        o.set_group_by(GroupBy::Status, cx);
        o.set_project(Some("gone".into()), cx);
        assert_eq!(o.project_filter(), None);
        assert_eq!(o.data().board.total(), 30);
    });
    draw(&root, cx);
}

#[gpui::test]
fn done_column_is_newest_first_and_splits_at_three(cx: &mut TestAppContext) {
    let (_vm, root, orbit, cx) = loaded(cx, 200);
    orbit.update(cx, |o, cx| {
        let d = o.data();
        let col = d.board.column(BoardColumn::Done).len();
        assert!(col > 3);
        assert_eq!(d.bview.done.len(), col);
        assert!(d.bview.done.windows(2).all(|w| w[0].1.at >= w[1].1.at));
        assert!(d.bview.done.iter().all(|(_, r)| r.time.len() == 5));
        o.toggle_done_expanded(cx);
        o.toggle_done_expanded(cx);
    });
    draw(&root, cx);
}

#[gpui::test]
fn two_hundred_cards_draw_in_every_grouping_and_keys_reach_the_ends(cx: &mut TestAppContext) {
    let (_vm, root, orbit, cx) = loaded(cx, 200);
    for by in GroupBy::ALL {
        orbit.update(cx, |o, cx| o.set_group_by(by, cx));
        let t0 = Instant::now();
        draw(&root, cx);
        assert!(t0.elapsed() < Duration::from_millis(600), "{by:?} took {:?}", t0.elapsed());
        orbit.update(cx, |o, cx| {
            let total: usize = o.nav_order().iter().map(Vec::len).sum();
            let hidden = if by == GroupBy::Status { o.data().bview.done.len() - 3 } else { 0 };
            assert_eq!(total, 200 - hidden, "{by:?}");
            let last = o.step_selection(Step::Last, cx).expect("last");
            let first = o.step_selection(Step::First, cx).expect("first");
            assert_ne!(first, last);
            o.select(None, cx);
        });
    }
}

#[gpui::test]
fn hover_freezes_card_order_until_the_pointer_leaves(cx: &mut TestAppContext) {
    let (_vm, _root, orbit, cx) = loaded(cx, 30);
    let (before, target) = orbit.update(cx, |o, cx| {
        o.board_hover(true, cx);
        assert!(o.board_frozen());
        let ids: Vec<String> = o.column_ids(BoardColumn::Running).iter().map(|s| s.to_string()).collect();
        (ids.clone(), ids.last().cloned().expect("running card"))
    });
    orbit.update(cx, |o, cx| o.toggle_pin(&target, cx));
    cx.run_until_parked();
    orbit.update(cx, |o, cx| {
        let now: Vec<String> = o.column_ids(BoardColumn::Running).iter().map(|s| s.to_string()).collect();
        assert_eq!(now, before);
        o.board_hover(false, cx);
        assert!(!o.board_frozen());
        assert_eq!(o.column_ids(BoardColumn::Running)[0], target);
    });
}

#[gpui::test]
fn arrow_keys_select_enter_opens_menu_key_opens_menu(cx: &mut TestAppContext) {
    let (_root, orbit, cx) = fixture(cx);
    let log = events(&orbit, cx);
    orbit.update_in(cx, |o, window, cx| {
        let h = gpui::Focusable::focus_handle(o, cx);
        window.focus(&h, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    let first = orbit.read_with(cx, |o, _| o.selected().map(|r| r.id.clone()));
    assert_eq!(first.as_deref(), Some("t-rail"));
    cx.simulate_keystrokes("right");
    assert_eq!(orbit.read_with(cx, |o, _| o.selected().map(|r| r.id.clone())).as_deref(), Some("t-review"));
    cx.simulate_keystrokes("shift-f10");
    assert_eq!(orbit.read_with(cx, |o, _| o.menu_target().map(|r| r.id.clone())).as_deref(), Some("t-review"));
    cx.simulate_keystrokes("escape");
    assert!(orbit.read_with(cx, |o, _| o.menu_target().is_none()));
    cx.simulate_keystrokes("enter");
    assert_eq!(log.borrow().last(), Some(&OrbitEvent::OpenSession(SessionRef::new("local", "t-review"))));
}

#[gpui::test]
fn menu_survives_the_card_changing_column_and_echo_is_ignored(cx: &mut TestAppContext) {
    let (vm, _root, orbit, cx) = loaded(cx, 6);
    let log = events(&orbit, cx);
    let r = orbit.read_with(cx, |o, _| o.data().sessions.iter().find(|s| s.id == "L00").map(|s| SessionRef::new(&s.machine, &s.id)).expect("L00"));
    orbit.update(cx, |o, cx| {
        assert!(o.column_ids(BoardColumn::Running).contains(&"L00"));
        o.open_menu_key(r.clone(), cx);
        let at = o.menu_at();
        o.open_menu_mouse(r.clone(), point(px(77.0), px(77.0)), cx);
        assert_eq!(o.menu_at(), at);
        o.open_menu_mouse(SessionRef::new(&r.machine, "L01"), point(px(1.0), px(1.0)), cx);
        assert_eq!(o.menu_target().map(|x| x.id.as_str()), Some("L01"));
        o.open_menu_key(r.clone(), cx);
        assert_eq!(o.menu_target(), Some(&r));
    });
    let mut patch = serde_json::Map::new();
    patch.insert("id".into(), "L00".into());
    patch.insert("status".into(), "waiting".into());
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::TerminalPatch(patch)])], cx));
    cx.run_until_parked();
    orbit.update(cx, |o, cx| {
        assert!(o.column_ids(BoardColumn::Needs).contains(&"L00") && !o.column_ids(BoardColumn::Running).contains(&"L00"));
        assert_eq!(o.menu_target(), Some(&r));
        let items = o.menu_items();
        assert!(items.contains(&CardItem::Open) && items.contains(&CardItem::Snooze15));
        o.pick_item(&r, CardItem::Open, cx);
        assert!(o.menu_target().is_none());
    });
    assert_eq!(log.borrow().last(), Some(&OrbitEvent::OpenSession(SessionRef::new("local", "L00"))));
}

#[gpui::test]
fn snooze_copy_and_notice_expire(cx: &mut TestAppContext) {
    let (_root, orbit, cx) = fixture(cx);
    let r = orbit.read_with(cx, |o, _| o.data().sessions.iter().find(|s| s.id == "t-review").map(|s| SessionRef::new(&s.machine, &s.id)).expect("review"));
    orbit.update(cx, |o, cx| {
        o.open_menu_mouse(r.clone(), point(px(10.0), px(10.0)), cx);
        let items = o.menu_items();
        assert!(items.contains(&CardItem::Snooze15) && items.contains(&CardItem::CopyId));
        o.pick_item(&r, CardItem::Snooze15, cx);
    });
    cx.run_until_parked();
    orbit.update(cx, |o, cx| {
        assert!(o.data().snoozed.contains(&SessionRef::new("local", "t-review")));
        assert!(o.menu_target().is_none());
        o.pick_item(&r, CardItem::CopyId, cx);
        assert_eq!(o.notice_text().map(|(_, e)| e), Some(false));
    });
    assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("t-review"));
    cx.executor().advance_clock(Duration::from_millis(2500));
    cx.run_until_parked();
    assert!(orbit.read_with(cx, |o, _| o.notice_text().is_none()));
    orbit.update(cx, |o, cx| {
        o.copy_text(String::new(), cx);
        assert_eq!(o.notice_text().map(|(_, e)| e), Some(true));
    });
    cx.executor().advance_clock(Duration::from_millis(2500));
    cx.run_until_parked();
    assert!(orbit.read_with(cx, |o, _| o.notice_text().is_some()));
    cx.executor().advance_clock(Duration::from_millis(2000));
    cx.run_until_parked();
    assert!(orbit.read_with(cx, |o, _| o.notice_text().is_none()));
}

#[gpui::test]
fn subagent_popover_toggles_and_closes_on_escape(cx: &mut TestAppContext) {
    let (_root, orbit, cx) = fixture(cx);
    let r = orbit.read_with(cx, |o, _| o.data().sessions.iter().find(|s| s.id == "t-rail").map(|s| SessionRef::new(&s.machine, &s.id)).expect("rail"));
    orbit.update(cx, |o, cx| {
        assert!(!o.data().sessions.iter().find(|s| s.id == "t-rail").expect("rail").agents.is_empty());
        o.toggle_subagents(r.clone(), cx);
        assert_eq!(o.subagents_open(), Some(&r));
    });
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    orbit.update(cx, |o, cx| {
        o.toggle_subagents(r.clone(), cx);
        assert!(o.subagents_open().is_none());
        o.toggle_subagents(r.clone(), cx);
        o.close_menu(cx);
        assert!(o.subagents_open().is_none());
    });
}

#[gpui::test]
fn empty_and_stale_boards_draw(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Conn(Conn::Live), SourceMsg::Events(vec![Event::Snapshot(Box::default())])], cx));
    let (root, orbit, cx) = boot(cx, vm.clone());
    let log = events(&orbit, cx);
    draw(&root, cx);
    orbit.read_with(cx, |o, _| assert!(o.data().sessions.is_empty() && o.data().board.total() == 0 && o.board_mode()));
    assert!(log.borrow().is_empty());
    let (snap, _) = load(jiff::Timestamp::now(), 5, 1);
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))]), SourceMsg::Conn(Conn::Offline { retry_secs: 5 })], cx));
    cx.run_until_parked();
    draw(&root, cx);
    orbit.read_with(cx, |o, _| assert_eq!(o.data().board.total(), 5));
}

#[gpui::test]
fn removed_session_closes_its_menu_target_items(cx: &mut TestAppContext) {
    let (vm, _root, orbit, cx) = loaded(cx, 6);
    let r = orbit.read_with(cx, |o, _| o.data().sessions.iter().find(|s| s.id == "L00").map(|s| SessionRef::new(&s.machine, &s.id)).expect("L00"));
    orbit.update(cx, |o, cx| o.open_menu_mouse(r.clone(), point(px(5.0), px(5.0)), cx));
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::TerminalRemoved("L00".into())])], cx));
    cx.run_until_parked();
    orbit.read_with(cx, |o, _| {
        assert!(o.data().sessions.iter().all(|s| s.id != "L00"));
        assert!(o.menu_items().is_empty());
    });
}
