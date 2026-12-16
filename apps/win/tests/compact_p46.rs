use gpui::{AppContext, Entity, IntoElement, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::orbit::{CardItem, EditKind, OrbitView};
use orrery_win::vm::commands::{CoreCommand, RecordingCommands};
use orrery_win::vm::dto::Event;
use orrery_win::vm::dto_marks::PortConflict;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_orbit::load;
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn boot(cx: &mut TestAppContext, vm: Entity<VmModel>) -> (Entity<Root>, Entity<OrbitView>, &mut VisualTestContext) {
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    root.update_in(vcx, |r, window, cx| r.show_page(Page::Orbit, window, cx));
    vcx.run_until_parked();
    let orbit = root.read_with(vcx, |r, _| r.orbit().cloned().expect("orbit"));
    (root, orbit, vcx)
}

fn fixture(cx: &mut TestAppContext) -> (Arc<RecordingCommands>, Entity<VmModel>, Entity<Root>, Entity<OrbitView>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let rec = Arc::new(RecordingCommands::default());
    let sink = rec.clone();
    let vm = cx.new(|cx| {
        let mut m = VmModel::start(Box::new(FixtureSource::new()), false, cx);
        m.set_commands(sink);
        m
    });
    cx.run_until_parked();
    let (root, orbit, vcx) = boot(cx, vm.clone());
    (rec, vm, root, orbit, vcx)
}

fn loaded(cx: &mut TestAppContext, n: usize) -> (Entity<VmModel>, Entity<Root>, Entity<OrbitView>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    if n > 0 {
        let (snap, spans) = load(jiff::Timestamp::now(), n, 2);
        vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])], cx));
    }
    let (root, orbit, vcx) = boot(cx, vm.clone());
    (vm, root, orbit, vcx)
}

fn go_compact(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update_in(cx, |r, window, cx| r.set_compact(true, window, cx));
    cx.run_until_parked();
}

fn draw(root: &Entity<Root>, w: f32, h: f32, cx: &mut VisualTestContext) {
    let r = root.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(w), px(h)), move |_, _| r.into_any_element());
}

fn local(id: &str) -> SessionRef {
    SessionRef::new("local", id)
}

fn focus(orbit: &Entity<OrbitView>, cx: &mut VisualTestContext) {
    orbit.update_in(cx, |o, window, cx| {
        let h = gpui::Focusable::focus_handle(o, cx);
        window.focus(&h, cx);
    });
    cx.run_until_parked();
}

#[gpui::test]
fn compact_groups_draw_narrow_and_escape_leaves(cx: &mut TestAppContext) {
    let (_rec, _vm, root, orbit, cx) = fixture(cx);
    go_compact(&root, cx);
    assert!(root.read_with(cx, |r, _| r.compact()));
    let v = orbit.read_with(cx, |o, cx| o.compact_view(cx));
    assert!(v.waiting.iter().any(|r| r.id == "t-review"));
    assert!(!v.working.is_empty() || !v.others.is_empty());
    draw(&root, 320.0, 560.0, cx);
    focus(&orbit, cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!root.read_with(cx, |r, _| r.compact()));
}

#[gpui::test]
fn compact_zero_and_fifty_sessions_draw(cx: &mut TestAppContext) {
    let (_vm, root, orbit, cx) = loaded(cx, 0);
    go_compact(&root, cx);
    let v = orbit.read_with(cx, |o, cx| o.compact_view(cx));
    assert!(v.waiting.is_empty() && v.working.is_empty() && v.others.is_empty());
    draw(&root, 360.0, 480.0, cx);
}

#[gpui::test]
fn compact_fifty_sessions_all_listed(cx: &mut TestAppContext) {
    let (_vm, root, orbit, cx) = loaded(cx, 50);
    go_compact(&root, cx);
    let v = orbit.read_with(cx, |o, cx| o.compact_view(cx));
    assert_eq!(v.waiting.len() + v.working.len() + v.others.len(), 50);
    draw(&root, 360.0, 480.0, cx);
}

#[gpui::test]
fn compact_row_click_leaves_compact_and_opens_the_pane(cx: &mut TestAppContext) {
    let (_rec, _vm, root, orbit, cx) = fixture(cx);
    go_compact(&root, cx);
    orbit.update(cx, |o, cx| o.open_pane(&local("t-review"), cx));
    cx.run_until_parked();
    root.read_with(cx, |r, _| {
        assert!(!r.compact());
        assert_eq!(r.page(), Page::Workspace);
    });
}

#[gpui::test]
fn compact_snooze_sinks_the_wait_and_unsnooze_restores(cx: &mut TestAppContext) {
    let (rec, vm, root, orbit, cx) = fixture(cx);
    orbit.update(cx, |o, cx| o.set_board_mode(true, cx));
    go_compact(&root, cx);
    let before = orbit.read_with(cx, |o, cx| o.compact_view(cx));
    assert!(before.active_waiting >= 1.0);
    vm.update(cx, |m, cx| m.snooze("t-review", Some(15), cx));
    cx.run_until_parked();
    let after = orbit.read_with(cx, |o, cx| o.compact_view(cx));
    assert_eq!(after.active_waiting, before.active_waiting - 1.0);
    assert!(after.waiting.last().is_some_and(|r| r.id == "t-review" && r.snoozed_until.is_some()));
    vm.update(cx, |m, cx| m.snooze("t-review", None, cx));
    cx.run_until_parked();
    assert_eq!(orbit.read_with(cx, |o, cx| o.compact_view(cx)).active_waiting, before.active_waiting);
    assert!(rec.sent().iter().any(|c| matches!(c, CoreCommand::Snooze { id, minutes: Some(15) } if id == "t-review")));
    draw(&root, 360.0, 480.0, cx);
}

#[gpui::test]
fn rename_commits_cancels_and_skips_unchanged(cx: &mut TestAppContext) {
    let (rec, vm, root, orbit, cx) = fixture(cx);
    orbit.update(cx, |o, cx| o.set_board_mode(true, cx));
    focus(&orbit, cx);
    let r = local("t-review");
    orbit.update(cx, |o, cx| o.start_rename(r.clone(), cx));
    draw(&root, 1200.0, 800.0, cx);
    assert_eq!(orbit.read_with(cx, |o, _| o.editing().map(|(t, k)| (t.id.clone(), k))), Some(("t-review".into(), EditKind::Rename)));
    let input = orbit.read_with(cx, |o, _| o.edit_input().expect("input"));
    input.update(cx, |i, cx| i.set_text("Tên mới", cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(orbit.read_with(cx, |o, _| o.editing().is_none()));
    assert_eq!(vm.read_with(cx, |m, _| m.state.terminal("t-review").and_then(|t| t.alias.clone())).as_deref(), Some("Tên mới"));
    assert!(rec.sent().iter().any(|c| matches!(c, CoreCommand::Alias { alias: Some(a), .. } if a == "Tên mới")));

    let n = rec.sent().len();
    orbit.update(cx, |o, cx| o.start_rename(r.clone(), cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(rec.sent().len(), n, "unchanged name sends nothing");

    orbit.update(cx, |o, cx| o.start_rename(r.clone(), cx));
    let input = orbit.read_with(cx, |o, _| o.edit_input().expect("input"));
    input.update(cx, |i, cx| i.set_text("Bỏ", cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(orbit.read_with(cx, |o, _| o.editing().is_none()));
    assert_eq!(vm.read_with(cx, |m, _| m.state.terminal("t-review").and_then(|t| t.alias.clone())).as_deref(), Some("Tên mới"));

    orbit.update(cx, |o, cx| o.start_rename(r, cx));
    let input = orbit.read_with(cx, |o, _| o.edit_input().expect("input"));
    input.update(cx, |i, cx| i.set_text("   ", cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(vm.read_with(cx, |m, _| m.state.terminal("t-review").and_then(|t| t.alias.clone())), None);
}

#[gpui::test]
fn rename_failure_without_commands_flashes_error_and_peers_cannot_rename(cx: &mut TestAppContext) {
    let (_vm, root, orbit, cx) = loaded(cx, 3);
    orbit.update(cx, |o, cx| {
        o.start_rename(local("L00"), cx);
        let input = o.edit_input().expect("input");
        input.update(cx, |i, cx| i.set_text("x", cx));
        o.commit_edit(cx);
        assert_eq!(o.notice_text().map(|n| n.1), Some(true));
        o.start_rename(SessionRef::new("peer-1", "L00"), cx);
        assert!(o.editing().is_none());
        o.start_note(SessionRef::new("peer-1", "L00"), cx);
        assert!(o.editing().is_none());
    });
    draw(&root, 800.0, 600.0, cx);
}

#[gpui::test]
fn menu_offers_rename_and_note_for_local_only_and_f2_renames_selection(cx: &mut TestAppContext) {
    let (_rec, _vm, _root, orbit, cx) = fixture(cx);
    focus(&orbit, cx);
    orbit.update(cx, |o, cx| {
        o.select(Some(local("t-review")), cx);
        o.open_menu_key(local("t-review"), cx);
        let items = o.menu_items();
        assert!(items.contains(&CardItem::Rename) && items.contains(&CardItem::Note));
        o.close_menu(cx);
    });
    cx.simulate_keystrokes("f2");
    assert_eq!(orbit.read_with(cx, |o, _| o.editing().map(|e| e.1)), Some(EditKind::Rename));
}

#[gpui::test]
fn note_saves_removes_and_caps_long_text(cx: &mut TestAppContext) {
    let (rec, vm, _root, orbit, cx) = fixture(cx);
    orbit.update(cx, |o, cx| o.set_board_mode(true, cx));
    focus(&orbit, cx);
    let r = local("t-review");
    orbit.update(cx, |o, cx| o.start_note(r.clone(), cx));
    cx.run_until_parked();
    let input = orbit.read_with(cx, |o, _| o.edit_input().expect("input"));
    input.update(cx, |i, cx| i.set_text(&"x".repeat(orrery_win::vm::marks::NOTE_MAX + 1), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(orbit.read_with(cx, |o, _| o.editing().is_some()), "over the limit keeps the popover open");
    assert_eq!(vm.read_with(cx, |m, _| m.note_of("t-review").map(str::to_owned)), None);
    input.update(cx, |i, cx| i.set_text(&"ghi chú dài ".repeat(83), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let saved = vm.read_with(cx, |m, _| m.note_of("t-review").map(|n| n.chars().count()));
    assert_eq!(saved, Some(83 * 12 - 1));
    assert!(rec.sent().iter().any(|c| matches!(c, CoreCommand::Note { note: Some(_), .. })));
    orbit.read_with(cx, |o, _| assert!(o.data().sessions.iter().any(|s| s.id == "t-review" && s.note.is_some())));

    orbit.update(cx, |o, cx| o.start_note(r, cx));
    orbit.update(cx, |o, cx| o.remove_note(cx));
    cx.run_until_parked();
    assert_eq!(vm.read_with(cx, |m, _| m.note_of("t-review").map(str::to_owned)), None);
}

#[gpui::test]
fn card_focus_detail_shows_signals_for_quiet_and_denied(cx: &mut TestAppContext) {
    let (vm, root, orbit, cx) = loaded(cx, 3);
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        let old = jiff::Timestamp::now().checked_sub(jiff::SignedDuration::from_secs(900)).expect("t").to_string();
        for t in snap.terminals.iter_mut().filter(|t| t.id == "L00") {
            t.status = "working".into();
            t.last_activity_at = Some(old.clone());
            t.denied_count = Some(2);
            t.denied_tools = vec!["Bash".into()];
        }
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    orbit.update(cx, |o, cx| o.select(Some(local("L00")), cx));
    cx.run_until_parked();
    let sigs = vm.read_with(cx, |m, _| orrery_win::features::orbit::signals_of(m.state.terminal("L00").expect("t"), jiff::Timestamp::now().as_millisecond() as f64));
    assert!(sigs.iter().any(|s| matches!(s, orrery_win::features::orbit::Signal::Quiet { .. })));
    assert!(sigs.iter().any(|s| matches!(s, orrery_win::features::orbit::Signal::Denied { count: 2, .. })));
    draw(&root, 1400.0, 900.0, cx);
}

#[gpui::test]
fn several_port_conflicts_stack_into_one_banner_with_a_count(cx: &mut TestAppContext) {
    let (_rec, vm, root, _orbit, cx) = fixture(cx);
    let now = jiff::Timestamp::now().as_millisecond() as f64;
    vm.update(cx, |m, cx| {
        m.state.conflicts.push(PortConflict { port: 3000, session_id: "t-rail".into(), at: now, holder: None });
        m.state.conflicts.push(PortConflict { port: 3001, session_id: "t-rail".into(), at: now, holder: None });
        cx.notify();
    });
    cx.run_until_parked();
    let n = root.update_in(cx, |r, _, cx| r.live_conflicts(cx).len());
    assert!(n >= 3);
    draw(&root, 420.0, 700.0, cx);
    root.update_in(cx, |r, _, cx| {
        let first = r.live_conflict(cx).map(|c| c.key()).expect("first");
        r.dismiss_conflict(&first, cx);
        assert_eq!(r.live_conflicts(cx).len(), n - 1);
    });
}

#[gpui::test]
fn failed_rename_leaves_the_name_and_vanished_target_drops_the_edit_and_orphan_note(cx: &mut TestAppContext) {
    let (vm, _root, orbit, cx) = loaded(cx, 3);
    orbit.update(cx, |o, cx| o.set_board_mode(true, cx));
    orbit.update(cx, |o, cx| o.start_rename(local("L00"), cx));
    let input = orbit.read_with(cx, |o, _| o.edit_input().expect("input"));
    input.update(cx, |i, cx| i.set_text("Đổi", cx));
    orbit.update(cx, |o, cx| o.commit_edit(cx));
    assert_eq!(vm.read_with(cx, |m, _| m.state.terminal("L00").and_then(|t| t.alias.clone())), None);

    orbit.update(cx, |o, cx| o.start_note(local("L01"), cx));
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        snap.terminals.retain(|t| t.id != "L01");
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.run_until_parked();
    assert!(orbit.read_with(cx, |o, _| o.editing().is_none()));
    assert!(vm.read_with(cx, |m, _| m.local_notes.is_empty()));
}

#[gpui::test]
fn rail_pin_helpers_scope_by_machine(cx: &mut TestAppContext) {
    let (vm, _root, _orbit, cx) = loaded(cx, 3);
    let mut peers = orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now());
    peers[0].state.terminals[0].id = "P1".into();
    let peer_machine = peers[0].info.id.clone();
    vm.update(cx, |m, cx| m.set_machines(peers, orrery_win::vm::fixture_peers::local_questions(), cx));
    cx.run_until_parked();
    vm.update(cx, |m, cx| {
        assert_eq!(m.pin_key_of("L00"), "L00");
        assert_eq!(m.pin_key_of("P1"), orrery_win::vm::marks::pin_key(&peer_machine, "P1"));
        m.toggle_pin_auto("P1", cx);
        assert!(m.is_pinned("P1") && !m.is_pinned("L00"));
        assert!(m.pinned.iter().all(|k| k != "P1"));
    });
}
