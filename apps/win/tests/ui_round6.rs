use gpui::{AppContext, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::app::commands::{Command, PaletteKind};
use orrery_win::app::keymap::OpenOrbit;
use orrery_win::ui::keymap::WsReopen;
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::rail::{BulkItem, MenuItem};
use orrery_win::features::workspace::layout::TabKind;
use orrery_win::vm::board::BoardColumn;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::RailMode;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| {
        let mut m = VmModel::start(Box::new(FixtureSource::new()), false, cx);
        m.set_commands(Arc::new(orrery_win::vm::commands::RecordingCommands::default()));
        m
    });
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn tabs(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> Vec<TabKind> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups.iter().flat_map(|g| g.tabs.iter().map(|t| t.kind.clone())).collect())
}

#[gpui::test]
fn board_columns_commands_and_compact_never_open_panes(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    cx.dispatch_action(OpenOrbit);
    cx.run_until_parked();
    let orbit = root.read_with(cx, |r, _| r.orbit().cloned().expect("orbit"));
    orbit.update(cx, |o, cx| {
        o.set_board_mode(true, cx);
        assert_eq!(o.column_ids(BoardColumn::Running), ["t-rail"]);
        assert_eq!(o.column_ids(BoardColumn::Needs), ["t-review"]);
        assert!(o.column_ids(BoardColumn::Failed).is_empty());
        assert_eq!(o.data().commands.len(), 3);
        assert!(o.commands_open());
        o.toggle_commands(cx);
        o.select_id("t-review", cx);
    });
    cx.run_until_parked();
    assert!(tabs(&root, cx).is_empty());
    cx.update(|_, cx| assert!(prefs_store::get(cx).orbit_board && !prefs_store::get(cx).commands_open));
    root.update_in(cx, |r, window, cx| r.run(Command::Compact, window, cx));
    cx.run_until_parked();
    root.read_with(cx, |r, cx| {
        assert!(r.compact() && r.page() == Page::Orbit);
        assert!(r.orbit().is_some_and(|o| o.read(cx).board_mode()));
    });
    orbit.update(cx, |o, cx| o.select(None, cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    root.read_with(cx, |r, _| assert!(!r.compact()));
}

#[gpui::test]
fn snooze_and_notes_hide_from_needs_and_persist(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (rail, vm) = root.read_with(cx, |r, _| (r.rail().clone(), r.vm().clone()));
    vm.read_with(cx, |m, _| assert_eq!(m.tree.waiting, 1));
    rail.update_in(cx, |r, window, cx| {
        let f = r.facts("t-review", cx).expect("facts");
        assert!(f.needs && !f.snoozed);
        r.pick("t-review", MenuItem::Snooze15, window, cx);
    });
    cx.run_until_parked();
    vm.read_with(cx, |m, _| {
        assert!(m.is_snoozed("t-review"));
        assert_eq!(m.tree.waiting, 0);
    });
    rail.update_in(cx, |r, window, cx| {
        assert!(r.facts("t-review", cx).is_some_and(|f| f.snoozed));
        r.pick("t-review", MenuItem::Unsnooze, window, cx);
        r.pick("t-rail", MenuItem::Note, window, cx);
    });
    cx.simulate_keystrokes("ctrl-a backspace h i enter");
    cx.run_until_parked();
    vm.read_with(cx, |m, _| {
        assert!(!m.is_snoozed("t-review"));
        assert_eq!(m.note_of("t-rail"), Some("hi"));
        assert_eq!(m.note_of("t-log"), Some("Ship after the SPEC-04 review lands"));
    });
    vm.update(cx, |m, cx| assert!(!m.set_note("t-crop", "peer note", cx)));
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).notes.get("t-crop").map(String::as_str), Some("peer note")));
}

#[gpui::test]
fn rail_modes_multi_select_bulk_and_pin_order(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (rail, vm) = root.read_with(cx, |r, _| (r.rail().clone(), r.vm().clone()));
    rail.update(cx, |r, cx| {
        let full = r.rows().len();
        r.cycle_mode(cx);
        assert_eq!(r.mode(), RailMode::Compact);
        assert!(r.rows().len() < full);
        r.set_mode(RailMode::Icons, cx);
        assert!(r.rows().iter().all(|row| row.depth == 0));
        r.set_mode(RailMode::Full, cx);
        let ix = |r: &orrery_win::features::rail::RailView, id: &str| {
            r.rows().iter().position(|row| matches!(&row.kind, orrery_win::features::rail::rows::RowKind::Session { id: s, .. } if s == id)).expect("row")
        };
        let (a, b) = (ix(r, "t-rail"), ix(r, "t-log"));
        r.click(a, Modifiers::default(), cx);
        r.click(b, Modifiers::shift(), cx);
        assert_eq!(r.multi().len(), 3);
        let secondary = if cfg!(target_os = "macos") { Modifiers::command() } else { Modifiers::control() };
        r.click(b, secondary, cx);
        assert_eq!(r.multi().len(), 2);
        assert!(!r.multi().contains(&"t-log".to_owned()));
        r.bulk(BulkItem::Pin, cx);
    });
    cx.run_until_parked();
    assert_eq!(tabs(&root, cx).len(), 1);
    vm.update(cx, |m, cx| {
        assert_eq!(m.pin_order.len(), 2);
        let last = m.pin_order[1].clone();
        let first = m.pin_order[0].clone();
        assert!(m.move_pin(&last, &first, cx));
        assert_eq!(m.pin_order[0], last);
    });
    rail.update(cx, |r, cx| r.bulk(BulkItem::Close, cx));
    cx.run_until_parked();
    root.read_with(cx, |r, _| assert!(r.confirm_pending().is_none_or(|c| c.more.is_empty())));
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).rail_mode, RailMode::Full));
}

#[gpui::test]
fn peek_shows_facts_without_opening_a_pane(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    rail.update(cx, |r, cx| {
        r.show_peek("t-rail", cx);
        let f = r.peek_facts("t-rail", cx).expect("facts");
        assert_eq!(f.tool.as_deref(), Some("Bash"));
        assert!(f.tool_secs.is_some());
        let w = r.peek_facts("t-review", cx).expect("facts");
        assert_eq!(w.waiting.as_deref(), Some("Bash"));
    });
    cx.run_until_parked();
    rail.read_with(cx, |r, _| assert_eq!(r.peek().map(|p| p.id.as_str()), Some("t-rail")));
    assert!(tabs(&root, cx).is_empty());
}

#[gpui::test]
fn reopen_overview_focus_layouts_and_projects(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| {
        w.open_session("t-rail", window, cx);
        w.open_session("t-review", window, cx);
        w.open_session("t-log", window, cx);
        w.close_active(window, cx);
        assert_eq!(w.closed_count(), 1);
    });
    cx.dispatch_action(WsReopen);
    cx.run_until_parked();
    assert_eq!(tabs(&root, cx).len(), 3);
    ws.update_in(cx, |w, window, cx| {
        w.open_overview(false, window, cx);
        let (order, sel) = w.overview().expect("overview");
        assert_eq!((order.len(), sel), (3, 1));
        w.overview_step(1, cx);
        w.overview_commit(window, cx);
        assert!(w.overview().is_none());
        w.toggle_focus_mode(window, cx);
        assert!(w.in_focus_mode());
    });
    root.update_in(cx, |r, window, cx| {
        assert!(r.save_layout_named("Review", window, cx));
        r.workspace().update(cx, |w, cx| {
            w.toggle_focus_mode(window, cx);
            w.close_session("t-rail", window, cx);
        });
    });
    assert_eq!(tabs(&root, cx).len(), 2);
    root.update_in(cx, |r, window, cx| r.run(Command::OpenLayout("Review".into()), window, cx));
    cx.run_until_parked();
    assert_eq!(tabs(&root, cx).len(), 3);
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    vm.update(cx, |m, cx| {
        let now = jiff::Timestamp::now();
        m.set_machines(orrery_win::vm::fixture_peers::peers(now), Default::default(), cx);
    });
    root.update_in(cx, |r, window, cx| {
        r.run(Command::DeleteLayout("Review".into()), window, cx);
        r.confirm_delete_layout(window, cx);
        r.run(Command::Projects, window, cx);
        assert_eq!(r.palette_kind(), Some(PaletteKind::Projects));
        r.run(Command::OpenProject { machine: "mac-mini".into(), path: "/Users/mini/work/photo-app".into() }, window, cx);
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert!(prefs_store::get(cx).layouts.is_empty()));
    assert!(tabs(&root, cx).contains(&TabKind::Session("t-crop".into())));
}

#[gpui::test]
fn away_and_port_banners(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let t0 = jiff::Timestamp::now();
    root.update_in(cx, |r, _, cx| {
        assert!(r.live_conflict(cx).is_some_and(|c| c.port == 5173));
        let key = r.live_conflict(cx).map(|c| c.key()).unwrap_or_default();
        r.dismiss_conflict(&key, cx);
        assert!(r.live_conflict(cx).is_none());
        r.away_left_at(t0, cx);
    });
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        for t in snap.terminals.iter_mut().filter(|t| t.id == "t-rail") {
            t.status = "idle".into();
        }
        m.apply_batch(vec![orrery_win::vm::source::SourceMsg::Events(vec![orrery_win::vm::dto::Event::Snapshot(Box::new(snap))])], cx);
    });
    root.update_in(cx, |r, _, cx| {
        r.away_back_at(t0.checked_add(jiff::SignedDuration::from_secs(400)).expect("t"), cx);
        let s = r.away_summary().expect("summary");
        assert_eq!(s.minutes, 6);
        assert_eq!(s.done.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["t-rail"]);
        assert_eq!(s.waiting.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["t-review"]);
        r.dismiss_away(cx);
        assert!(r.away_summary().is_none());
    });
}
