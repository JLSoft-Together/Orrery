use gpui::{AppContext, Focusable, TestAppContext, VisualTestContext};
use orrery_win::app::keymap::FocusRail;
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::rail::rows::{RowKind, session_ids};
use orrery_win::features::rail::{DraggedProject, ProjectItem, RailView};
use orrery_win::vm::dto::{Event, Terminal};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::source::SourceMsg;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::project_order::visible;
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

fn ids(rail: &gpui::Entity<RailView>, cx: &mut VisualTestContext) -> Vec<String> {
    rail.read_with(cx, |r, _| session_ids(r.rows()).iter().map(|s| (*s).to_owned()).collect())
}

#[gpui::test]
fn rail_home_end_walk_to_the_edges_and_shift_extends(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    cx.dispatch_action(FocusRail);
    cx.run_until_parked();
    let all = ids(&rail, cx);
    assert!(all.len() >= 3);
    cx.simulate_keystrokes("end");
    rail.read_with(cx, |r, _| assert_eq!(r.selected(), all.last().map(String::as_str)));
    cx.simulate_keystrokes("home");
    rail.read_with(cx, |r, _| assert_eq!(r.selected(), all.first().map(String::as_str)));
    cx.simulate_keystrokes("shift-end");
    rail.read_with(cx, |r, _| assert_eq!(r.multi(), all.as_slice()));
    cx.simulate_keystrokes("escape");
    rail.read_with(cx, |r, _| assert!(r.multi().is_empty()));
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "on mac cmd-f is the global wsFind command, so the rail filter key is Windows only")]
fn rail_ctrl_f_focuses_the_filter_and_filtering_narrows_rows(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    cx.dispatch_action(FocusRail);
    cx.run_until_parked();
    let all = ids(&rail, cx);
    cx.simulate_keystrokes("ctrl-f");
    let focused = rail.update_in(cx, |r, window, cx| r.filter_input().focus_handle(cx).is_focused(window));
    assert!(focused);
    rail.update(cx, |r, cx| r.set_query("zzzz-no-such-session", cx));
    cx.run_until_parked();
    rail.read_with(cx, |r, _| assert!(r.rows().is_empty() && r.is_filtering()));
    rail.update(cx, |r, cx| r.clear_query(cx));
    cx.run_until_parked();
    assert_eq!(ids(&rail, cx), all);
    let first = rail.read_with(cx, |r, _| r.rows().iter().find_map(|x| if let RowKind::Session { title, .. } = &x.kind { Some(title.clone()) } else { None }).expect("title"));
    rail.update(cx, |r, cx| r.set_query(&first.to_uppercase(), cx));
    rail.read_with(cx, |r, _| {
        assert!(!session_ids(r.rows()).is_empty() && session_ids(r.rows()).len() <= all.len());
        assert!(r.rows().iter().any(|x| matches!(x.kind, RowKind::Project { .. })));
    });
}

#[gpui::test]
fn rail_filter_escape_clears_then_returns_focus_to_the_list(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    cx.dispatch_action(FocusRail);
    cx.simulate_keystrokes("ctrl-f");
    rail.update(cx, |r, cx| r.set_query("zzz", cx));
    cx.simulate_keystrokes("escape");
    rail.read_with(cx, |r, _| assert_eq!(r.query(), ""));
    let in_list = rail.update_in(cx, |r, window, cx| !r.filter_input().focus_handle(cx).is_focused(window));
    assert!(in_list);
}

#[gpui::test]
fn rail_project_drop_reorders_and_menu_moves_projects(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (rail, vm) = root.read_with(cx, |r, _| (r.rail().clone(), r.vm().clone()));
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        snap.terminals.push(Terminal { id: "t-extra".into(), title: "extra".into(), cwd: Some("/tmp/extra-proj".into()), status: "idle".into(), ..Default::default() });
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.run_until_parked();
    let before = vm.read_with(cx, |m, _| visible(&m.tree, "local"));
    assert!(before.len() >= 2);
    let path_of = |k: &String| k.split_once('|').map(|(_, p)| p.to_owned()).expect("key");
    let (first, last) = (path_of(&before[0]), path_of(before.last().expect("last")));
    let moved = rail.update(cx, |r, cx| r.drop_project(&DraggedProject { machine: "local".into(), path: first.clone() }, "local", &last, cx));
    assert!(moved);
    cx.run_until_parked();
    let after = vm.read_with(cx, |m, _| visible(&m.tree, "local"));
    assert_eq!(after.last(), before.first());
    let foreign = rail.update(cx, |r, cx| r.drop_project(&DraggedProject { machine: "win-pc".into(), path: first.clone() }, "local", &last, cx));
    assert!(!foreign);
    assert!(!rail.update(cx, |r, cx| r.drop_project(&DraggedProject { machine: "local".into(), path: last.clone() }, "local", &last, cx)));
    let key = rail.read_with(cx, |r, _| r.rows().iter().find(|x| matches!(&x.kind, RowKind::Project { path, machine, .. } if *path == first && machine == "local")).map(|x| x.key.clone())).expect("row");
    rail.update_in(cx, |r, window, cx| r.pick_project(&key, ProjectItem::MoveUp, window, cx));
    cx.run_until_parked();
    let again = vm.read_with(cx, |m, _| visible(&m.tree, "local"));
    assert_ne!(again, after);
}

#[gpui::test]
fn rail_project_menu_opens_and_escape_closes_it(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    let key = rail.read_with(cx, |r, _| r.rows().iter().find(|x| matches!(x.kind, RowKind::Project { .. })).map(|x| x.key.clone())).expect("project row");
    rail.update(cx, |r, cx| r.open_project_menu(&key, gpui::point(gpui::px(100.0), gpui::px(100.0)), cx));
    rail.read_with(cx, |r, _| assert_eq!(r.project_menu_row(), Some(key.as_str())));
    cx.dispatch_action(FocusRail);
    cx.simulate_keystrokes("escape");
    rail.read_with(cx, |r, _| assert!(r.project_menu_row().is_none()));
}

#[gpui::test]
fn rail_menu_key_opens_the_row_menu_and_f2_renames_local_rows(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    cx.dispatch_action(FocusRail);
    cx.run_until_parked();
    cx.simulate_keystrokes("f2");
    rail.read_with(cx, |r, _| assert!(r.renaming().is_some()));
    cx.simulate_keystrokes("escape");
    rail.read_with(cx, |r, _| assert!(r.renaming().is_none()));
    cx.simulate_keystrokes("menu");
    cx.run_until_parked();
    rail.read_with(cx, |r, _| assert!(r.menu_row().is_some()));
    cx.simulate_keystrokes("escape");
    rail.read_with(cx, |r, _| assert!(r.menu_row().is_none()));
}

#[gpui::test]
fn rail_filtering_ignores_fold_clicks_and_drops_hidden_selection(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    cx.dispatch_action(FocusRail);
    cx.run_until_parked();
    let title = rail.read_with(cx, |r, _| r.rows().iter().find_map(|x| if let RowKind::Session { title, .. } = &x.kind { Some(title.clone()) } else { None }).expect("title"));
    rail.update(cx, |r, cx| r.set_query(&title, cx));
    let (ix, len) = rail.read_with(cx, |r, _| (r.rows().iter().position(|x| matches!(x.kind, RowKind::Project { .. })).expect("project row"), r.rows().len()));
    rail.update(cx, |r, cx| r.click(ix, gpui::Modifiers::default(), cx));
    rail.read_with(cx, |r, _| {
        assert_eq!(r.rows().len(), len);
        assert!(r.rows()[ix].open);
    });
    rail.update(cx, |r, cx| r.set_query("zzzz-no-such-session", cx));
    rail.read_with(cx, |r, _| assert!(r.selected().is_none()));
    cx.dispatch_action(FocusRail);
    cx.simulate_keystrokes("f2 enter");
    rail.read_with(cx, |r, _| assert!(r.renaming().is_none()));
    assert!(root.read_with(cx, |r, _| r.page() == Page::Workspace));
}

#[gpui::test]
fn rail_open_project_of_unknown_machine_keeps_the_page(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.show_page(Page::Orbit, window, cx));
    root.update_in(cx, |r, window, cx| r.open_project("ghost-pc", "/nowhere/proj", window, cx));
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.page() == Page::Orbit));
}
