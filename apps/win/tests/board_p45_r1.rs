use gpui::{Entity, TestAppContext, VisualTestContext, px};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::orbit::{OrbitEvent, CardItem, GroupBy, OrbitView, Step};
use orrery_win::vm::board::BoardColumn;
use orrery_win::vm::dto::Event;
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::fixture_orbit::load;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use gpui::AppContext;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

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

fn loaded(cx: &mut TestAppContext, n: usize) -> (Entity<VmModel>, Entity<Root>, Entity<OrbitView>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    let (snap, spans) = load(jiff::Timestamp::now(), n, 2);
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])], cx));
    let (root, orbit, vcx) = boot(cx, vm.clone());
    (vm, root, orbit, vcx)
}


fn focus(orbit: &Entity<OrbitView>, cx: &mut VisualTestContext) {
    orbit.update_in(cx, |o, window, cx| {
        let h = gpui::Focusable::focus_handle(o, cx);
        window.focus(&h, cx);
    });
    cx.run_until_parked();
}

#[gpui::test]
fn frozen_hover_keeps_done_order_and_unfreezes_after(cx: &mut TestAppContext) {
    let (vm, _root, orbit, cx) = loaded(cx, 30);
    let before: Vec<String> = orbit.update(cx, |o, cx| {
        o.board_hover(true, cx);
        o.data().bview.done.iter().map(|(_, r)| r.id.clone()).collect()
    });
    let last = before.last().cloned().expect("done").split('\u{1}').nth(1).map(str::to_owned).expect("id");
    let mut patch = serde_json::Map::new();
    patch.insert("id".into(), last.clone().into());
    patch.insert("lastActivityAt".into(), jiff::Timestamp::now().to_string().into());
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::TerminalPatch(patch)])], cx));
    cx.run_until_parked();
    orbit.update(cx, |o, cx| {
        let now: Vec<String> = o.data().bview.done.iter().map(|(_, r)| r.id.clone()).collect();
        assert_eq!(now, before);
        o.board_hover(false, cx);
        assert!(o.data().bview.done[0].1.id.ends_with(&last));
    });
}

#[gpui::test]
fn collapsed_done_hides_rows_from_keyboard_until_expanded(cx: &mut TestAppContext) {
    let (_vm, _root, orbit, cx) = loaded(cx, 60);
    orbit.update(cx, |o, cx| {
        let done = o.data().bview.done.len();
        assert!(done > 3);
        let n = |o: &OrbitView| o.nav_order().last().map_or(0, Vec::len);
        let last_col_is_done = o.nav_order().last().is_some_and(|c| c.iter().all(|&i| o.data().bview.done.iter().any(|(d, _)| *d == i)));
        assert!(last_col_is_done);
        assert_eq!(n(o), 3);
        o.toggle_done_expanded(cx);
        assert_eq!(n(o), done);
    });
}

#[gpui::test]
fn duplicate_ids_across_machines_stay_distinct_in_lanes_done_and_freeze(cx: &mut TestAppContext) {
    let (vm, _root, orbit, cx) = loaded(cx, 6);
    let mut peers = orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now());
    for p in &mut peers {
        p.state.terminals[0].id = "L00".into();
    }
    vm.update(cx, |m, cx| m.set_machines(peers, orrery_win::vm::fixture_peers::local_questions(), cx));
    cx.run_until_parked();
    orbit.update(cx, |o, cx| {
        let n = o.data().sessions.len();
        assert!(o.data().sessions.iter().filter(|s| s.id == "L00").count() >= 3);
        for by in [GroupBy::Agent, GroupBy::Project] {
            o.set_group_by(by, cx);
            let cards: usize = o.data().bview.lanes.iter().map(|l| l.active.len() + l.ended.len()).sum();
            assert_eq!(cards, n, "{by:?}");
        }
        o.set_group_by(GroupBy::Status, cx);
        assert_eq!(o.data().bview.done.len(), o.data().board.column(BoardColumn::Done).len());
        o.board_hover(true, cx);
        let ids: Vec<&str> = o.data().bview.done.iter().map(|(_, r)| r.id.as_str()).collect();
        let mut uniq = ids.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(uniq.len(), ids.len());
    });
}

#[gpui::test]
fn same_id_on_two_machines_pins_and_opens_by_machine_and_id(cx: &mut TestAppContext) {
    let (vm, _root, orbit, cx) = loaded(cx, 3);
    let mut peers = orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now());
    peers[0].state.terminals[0].id = "L00".into();
    let peer_machine = peers[0].info.id.clone();
    vm.update(cx, |m, cx| m.set_machines(peers, orrery_win::vm::fixture_peers::local_questions(), cx));
    cx.run_until_parked();
    let local = SessionRef::new("local", "L00");
    let remote = SessionRef::new(&peer_machine, "L00");
    let count = |o: &OrbitView| o.data().sessions.iter().filter(|s| s.id == "L00" && s.pinned).map(|s| s.machine.clone()).collect::<Vec<_>>();
    orbit.update(cx, |o, cx| o.toggle_pin("L00", cx));
    cx.run_until_parked();
    orbit.read_with(cx, |o, _| assert_eq!(count(o), vec!["local".to_owned()]));
    orbit.update(cx, |o, cx| o.toggle_pin_of(&remote, cx));
    cx.run_until_parked();
    orbit.read_with(cx, |o, _| assert_eq!(count(o).len(), 2));
    orbit.update(cx, |o, cx| o.toggle_pin_of(&local, cx));
    cx.run_until_parked();
    orbit.read_with(cx, |o, _| assert_eq!(count(o), vec![peer_machine.clone()]));
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    let _sub = cx.update(|_, cx| cx.subscribe(&orbit, move |_, ev: &OrbitEvent, _| sink.borrow_mut().push(ev.clone())));
    orbit.update(cx, |o, cx| o.open_pane(&remote, cx));
    assert!(log.borrow().is_empty(), "remote card never emits an open event");
    assert_eq!(orbit.read_with(cx, |o, _| o.notice_text().map(|n| n.1)), Some(true));
    orbit.update(cx, |o, cx| o.open_pane(&local, cx));
    assert_eq!(log.borrow().last(), Some(&OrbitEvent::OpenSession(local)));
}

#[gpui::test]
fn menu_anchors_to_card_bounds_and_hidden_session_never_opens_menu(cx: &mut TestAppContext) {
    let (_vm, root, orbit, cx) = loaded(cx, 6);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let _ = &root;
    focus(&orbit, cx);
    let r = orbit.update(cx, |o, cx| {
        o.select_id("L00", cx);
        o.selected().cloned().expect("sel")
    });
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    orbit.update(cx, |o, cx| {
        o.open_menu_key(r.clone(), cx);
        let at = o.menu_at().expect("menu");
        assert!(at.y > px(0.0) && at.x >= px(0.0), "{at:?}");
        o.close_menu(cx);
        o.set_query("zzz-no-match", cx);
    });
    cx.simulate_keystrokes("shift-f10");
    assert!(orbit.read_with(cx, |o, _| o.menu_target().is_none()));
}

#[gpui::test]
fn arrow_keys_do_not_rebuild_the_board_and_reveal_of_missing_folder_flashes(cx: &mut TestAppContext) {
    let (_vm, _root, orbit, cx) = loaded(cx, 6);
    let r = orbit.update(cx, |o, cx| {
        let before = o.refresh_count();
        o.step_selection(Step::Down, cx);
        o.step_selection(Step::Down, cx);
        assert_eq!(o.refresh_count(), before);
        o.selected().cloned().expect("sel")
    });
    orbit.update(cx, |o, cx| {
        o.pick_item(&r, CardItem::Reveal, cx);
        assert_eq!(o.notice_text().map(|(_, e)| e), Some(true));
    });
}
