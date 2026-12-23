use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::rail::rows::RowKind;
use orrery_win::features::rail::{BulkItem, MenuItem, Target};
use orrery_win::features::workspace::layout::{MAX_GROUPS, TabId, TabKind};
use orrery_win::vm::dto::{Event, Terminal};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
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

fn add_foreign_project(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) {
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        snap.terminals.push(Terminal { id: "t-extra".into(), title: "extra".into(), cwd: Some("/tmp/extra-proj".into()), status: "idle".into(), ..Default::default() });
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.run_until_parked();
}

fn groups(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> Vec<Vec<TabKind>> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups.iter().map(|g| g.tabs.iter().map(|t| t.kind.clone()).collect()).collect())
}

fn tab_id(root: &gpui::Entity<Root>, session: &str, cx: &mut VisualTestContext) -> Option<TabId> {
    root.read_with(cx, |r, cx| {
        let ws = r.workspace().read(cx);
        let (g, i) = ws.layout().find_session(session)?;
        Some(ws.layout().groups[g].tabs[i].id)
    })
}

fn select_two(root: &gpui::Entity<Root>, a: &str, b: &str, cx: &mut VisualTestContext) {
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    rail.update(cx, |r, cx| {
        r.clear_multi(cx);
        r.select(Some(a.to_owned()), cx);
        r.toggle_multi(a, cx);
        r.toggle_multi(b, cx);
    });
}

fn project_of(root: &gpui::Entity<Root>, suffix: &str, cx: &mut VisualTestContext) -> (String, String) {
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    rail.read_with(cx, |r, _| {
        r.rows()
            .iter()
            .find_map(|x| match &x.kind {
                RowKind::Project { machine, path, .. } if path.ends_with(suffix) => Some((machine.clone(), path.clone())),
                _ => None,
            })
            .expect("project row")
    })
}

#[gpui::test]
fn bulk_group_merges_into_one_tab_and_split_apart_keeps_every_tab_alive(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (ws, rail) = root.read_with(cx, |r, _| (r.workspace().clone(), r.rail().clone()));
    ws.update_in(cx, |w, window, cx| {
        w.new_shell(window, cx);
        w.drop_session("t-rail", 0, window, cx);
        w.drop_session_edge("t-review", true, window, cx);
    });
    cx.run_until_parked();
    assert_eq!(groups(&root, cx).len(), 2);
    let shell = root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups[0].tabs[0].id);
    let (rail_tab, review_tab) = (tab_id(&root, "t-rail", cx), tab_id(&root, "t-review", cx));
    rail.read_with(cx, |r, _| assert_eq!(r.shape().groups.len(), 2));
    select_two(&root, "t-rail", "t-review", cx);
    rail.update(cx, |r, cx| r.bulk(BulkItem::Group, cx));
    cx.run_until_parked();
    let merged = groups(&root, cx);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].len(), 3);
    assert_eq!((tab_id(&root, "t-rail", cx), tab_id(&root, "t-review", cx)), (rail_tab, review_tab));
    root.read_with(cx, |r, cx| {
        let ws = r.workspace().read(cx);
        assert_eq!(ws.shell_count(), 1);
        assert!(ws.layout().tab_ids().any(|id| id == shell));
    });
    rail.read_with(cx, |r, _| assert_eq!(r.shape().groups.len(), 1));
    select_two(&root, "t-rail", "t-review", cx);
    rail.update(cx, |r, cx| r.bulk(BulkItem::Ungroup, cx));
    cx.run_until_parked();
    assert_eq!(groups(&root, cx).len(), 3);
    assert_eq!((tab_id(&root, "t-rail", cx), tab_id(&root, "t-review", cx)), (rail_tab, review_tab));
    root.read_with(cx, |r, cx| assert!(r.workspace().read(cx).layout().tab_ids().any(|id| id == shell)));
}

#[gpui::test]
fn group_does_nothing_when_the_selection_is_already_one_tab(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (ws, rail) = root.read_with(cx, |r, _| (r.workspace().clone(), r.rail().clone()));
    ws.update_in(cx, |w, window, cx| {
        w.drop_session("t-rail", 0, window, cx);
        w.drop_session("t-review", 0, window, cx);
    });
    cx.run_until_parked();
    let before = groups(&root, cx);
    select_two(&root, "t-rail", "t-review", cx);
    rail.update(cx, |r, cx| r.bulk(BulkItem::Group, cx));
    cx.run_until_parked();
    assert_eq!(groups(&root, cx), before);
    assert_eq!(before.len(), 1);
}

#[gpui::test]
fn row_menu_moves_between_tabs_and_splits_a_shell_beside(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (ws, rail) = root.read_with(cx, |r, _| (r.workspace().clone(), r.rail().clone()));
    ws.update_in(cx, |w, window, cx| {
        w.drop_session("t-rail", 0, window, cx);
        w.drop_session("t-review", 0, window, cx);
        w.drop_session_edge("t-log", true, window, cx);
    });
    cx.run_until_parked();
    assert_eq!(groups(&root, cx).len(), 2);
    let rail_tab = tab_id(&root, "t-rail", cx);
    rail.update_in(cx, |r, window, cx| r.pick("t-rail", MenuItem::MoveTo(1), window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, cx| r.workspace().read(cx).layout().find_session("t-rail").map(|p| p.0)), Some(1));
    assert_eq!(tab_id(&root, "t-rail", cx), rail_tab);
    rail.update_in(cx, |r, window, cx| r.pick("t-rail", MenuItem::MoveOut, window, cx));
    cx.run_until_parked();
    assert_eq!(groups(&root, cx).len(), 3);
    assert_eq!(tab_id(&root, "t-rail", cx), rail_tab);
    let before = root.read_with(cx, |r, cx| r.workspace().read(cx).shell_count());
    rail.update_in(cx, |r, window, cx| r.pick("t-log", MenuItem::SplitRight, window, cx));
    cx.run_until_parked();
    assert_eq!(groups(&root, cx).len(), 4);
    assert_eq!(root.read_with(cx, |r, cx| r.workspace().read(cx).shell_count()), before + 1);
    for _ in 0..=MAX_GROUPS {
        rail.update_in(cx, |r, window, cx| r.pick("t-log", MenuItem::SplitRight, window, cx));
        cx.run_until_parked();
    }
    assert_eq!(groups(&root, cx).len(), MAX_GROUPS);
}

#[gpui::test]
fn dropping_a_row_on_a_sibling_merges_and_on_the_project_header_isolates(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    rail.update(cx, |r, cx| r.drop_on("t-rail", &Target::Session("t-review".into()), cx));
    cx.run_until_parked();
    assert_eq!(groups(&root, cx), [vec![TabKind::Session("t-review".into()), TabKind::Session("t-rail".into())]]);
    let (machine, path) = project_of(&root, "orrery", cx);
    rail.update(cx, |r, cx| r.drop_on("t-log", &Target::Project { machine, path }, cx));
    cx.run_until_parked();
    let after = groups(&root, cx);
    assert_eq!(after.len(), 2);
    assert_eq!(after[1], [TabKind::Session("t-log".into())]);
}

#[gpui::test]
fn dropping_across_projects_is_blocked_and_changes_nothing(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    add_foreign_project(&root, cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    rail.update(cx, |r, cx| r.drop_on("t-rail", &Target::Session("t-extra".into()), cx));
    cx.run_until_parked();
    assert!(groups(&root, cx).is_empty());
    let (machine, path) = project_of(&root, "extra-proj", cx);
    rail.update(cx, |r, cx| r.drop_on("t-rail", &Target::Project { machine, path }, cx));
    cx.run_until_parked();
    assert!(groups(&root, cx).is_empty());
    rail.read_with(cx, |r, _| assert!(r.drag_hint().is_none()));
}

#[gpui::test]
fn closing_the_other_panes_asks_once_through_the_shared_confirm(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (ws, rail) = root.read_with(cx, |r, _| (r.workspace().clone(), r.rail().clone()));
    ws.update_in(cx, |w, window, cx| {
        w.drop_session("t-rail", 0, window, cx);
        w.drop_session("t-review", 0, window, cx);
        w.drop_session("t-log", 0, window, cx);
    });
    cx.run_until_parked();
    rail.read_with(cx, |r, _| assert_eq!(r.shape().peers("t-log").len(), 2));
    rail.update_in(cx, |r, window, cx| r.pick("t-log", MenuItem::CloseOthers, window, cx));
    cx.run_until_parked();
    assert_eq!(groups(&root, cx)[0].len(), 3);
}

#[gpui::test]
fn a_shared_id_with_a_collapsed_machine_is_blocked_and_keeps_its_own_facts(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    let now = jiff::Timestamp::now();
    let (snap, spans) = orrery_win::vm::fixture_orbit::load(now, 3, 2);
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])], cx));
    let mut peers = orrery_win::vm::fixture_peers::peers(now);
    peers[0].state.terminals[0].id = "L00".into();
    vm.update(cx, |m, cx| m.set_machines(peers, orrery_win::vm::fixture_peers::local_questions(), cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    cx.run_until_parked();
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    let l00_rows = |rail: &gpui::Entity<orrery_win::features::rail::RailView>, cx: &mut VisualTestContext| {
        rail.read_with(cx, |r, _| r.rows().iter().filter(|x| matches!(&x.kind, RowKind::Session { id, .. } if id == "L00")).count())
    };
    assert_eq!(l00_rows(&rail, cx), 2);
    let ix = rail.read_with(cx, |r, _| r.rows().iter().position(|x| matches!(&x.kind, RowKind::Machine { id, .. } if id != "local")).expect("peer machine row"));
    rail.update(cx, |r, cx| r.click(ix, gpui::Modifiers::default(), cx));
    cx.run_until_parked();
    assert_eq!(l00_rows(&rail, cx), 1);
    rail.update(cx, |r, cx| r.drop_on("L00", &Target::Session("L01".into()), cx));
    cx.run_until_parked();
    assert!(groups(&root, cx).is_empty());
    rail.read_with(cx, |r, cx| assert!(r.facts("L00", cx).is_some_and(|f| f.local)));
}
