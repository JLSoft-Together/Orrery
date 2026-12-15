use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::commands::Command;
use orrery_win::app::keymap::FocusRail;
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::workspace::layout::TabKind;
use orrery_win::vm::dto::{Event, Terminal};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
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

fn tabs(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> Vec<TabKind> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups.iter().flat_map(|g| g.tabs.iter().map(|t| t.kind.clone())).collect())
}

fn local_inbox_ids(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |r, cx| {
        let inbox = r.inbox().expect("inbox").read(cx);
        inbox.groups().iter().flat_map(|g| &g.cards).filter(|c| c.session.machine == "local").map(|c| c.session.id.clone()).collect()
    })
}

#[gpui::test]
fn snoozed_sessions_leave_the_inbox_and_notifications(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    cx.run_until_parked();
    assert!(local_inbox_ids(&root, cx).contains(&"t-review".to_owned()));
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    vm.read_with(cx, |m, _| assert!(orrery_win::app::notify_hub::inputs(m).iter().any(|i| i.session.id == "t-review")));
    vm.update(cx, |m, cx| m.snooze("t-review", Some(15), cx));
    cx.run_until_parked();
    assert!(!local_inbox_ids(&root, cx).contains(&"t-review".to_owned()));
    vm.read_with(cx, |m, _| assert!(!orrery_win::app::notify_hub::inputs(m).iter().any(|i| i.session.id == "t-review")));
    vm.update(cx, |m, cx| m.snooze("t-review", None, cx));
    cx.run_until_parked();
    assert!(local_inbox_ids(&root, cx).contains(&"t-review".to_owned()));
}

#[gpui::test]
fn rail_keys_move_extend_peek_and_reorder_projects(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let (rail, vm) = root.read_with(cx, |r, _| (r.rail().clone(), r.vm().clone()));
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        let extra = Terminal { id: "t-extra".into(), title: "extra".into(), cwd: Some("/tmp/extra-proj".into()), status: "idle".into(), ..Default::default() };
        snap.terminals.push(extra);
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.run_until_parked();
    cx.dispatch_action(FocusRail);
    cx.run_until_parked();
    let ids: Vec<String> = rail.read_with(cx, |r, _| orrery_win::features::rail::rows::session_ids(r.rows()).iter().map(|s| (*s).to_owned()).collect());
    assert!(ids.len() >= 3);
    rail.read_with(cx, |r, _| assert_eq!(r.selected(), Some(ids[0].as_str())));
    cx.simulate_keystrokes("down");
    rail.read_with(cx, |r, _| assert_eq!(r.selected(), Some(ids[1].as_str())));
    cx.simulate_keystrokes("shift-down");
    rail.read_with(cx, |r, _| {
        assert_eq!(r.selected(), Some(ids[2].as_str()));
        assert_eq!(r.multi(), &ids[1..3]);
    });
    cx.simulate_keystrokes("i");
    rail.read_with(cx, |r, _| assert_eq!(r.peek().map(|p| p.id.as_str()), Some(ids[2].as_str())));
    cx.simulate_keystrokes("i");
    rail.read_with(cx, |r, _| assert!(r.peek().is_none()));
    assert!(tabs(&root, cx).is_empty());
    let before = vm.read_with(cx, |m, _| orrery_win::vm::project_order::visible(&m.tree, "local"));
    assert!(before.len() >= 2);
    let last = vm.read_with(cx, |m, _| m.tree.machines[0].projects.last().and_then(|p| p.worktrees.first()).and_then(|w| w.sessions.first()).map(|s| s.id.clone()));
    let last = last.expect("session in last project");
    rail.update(cx, |r, cx| {
        r.select(Some(last.clone()), cx);
    });
    cx.simulate_keystrokes("alt-up");
    let after = vm.read_with(cx, |m, _| orrery_win::vm::project_order::visible(&m.tree, "local"));
    assert_eq!(after.len(), before.len());
    assert_eq!(after[after.len() - 2], before[before.len() - 1]);
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).project_order.first(), after.first()));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(tabs(&root, cx), [TabKind::Session(last)]);
}

#[gpui::test]
fn dropped_rail_rows_open_in_the_workspace(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| {
        w.drop_session("t-rail", 0, window, cx);
        w.drop_session_edge("t-review", true, window, cx);
        w.drop_session("t-log", 1, window, cx);
    });
    cx.run_until_parked();
    ws.read_with(cx, |w, _| {
        let groups: Vec<Vec<TabKind>> = w.layout().groups.iter().map(|g| g.tabs.iter().map(|t| t.kind.clone()).collect()).collect();
        assert_eq!(groups, [vec![TabKind::Session("t-rail".into())], vec![TabKind::Session("t-review".into()), TabKind::Session("t-log".into())]]);
    });
}

#[gpui::test]
fn overview_filters_by_typing_and_start_layout_reopens(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| {
        w.open_session("t-rail", window, cx);
        w.open_session("t-review", window, cx);
        w.open_session("t-log", window, cx);
        w.open_overview(false, window, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("l o g");
    ws.read_with(cx, |w, _| {
        assert_eq!(w.overview_query(), Some("log"));
        assert_eq!(w.overview().map(|(s, _)| s.len()), Some(1));
    });
    cx.simulate_keystrokes("backspace backspace backspace");
    ws.read_with(cx, |w, _| assert_eq!(w.overview().map(|(s, _)| s.len()), Some(3)));
    cx.simulate_keystrokes("l o g enter");
    cx.run_until_parked();
    ws.read_with(cx, |w, _| {
        assert!(w.overview().is_none());
        assert_eq!(w.active_session().as_deref(), Some("t-log"));
    });
    root.update_in(cx, |r, window, cx| {
        assert!(r.save_layout_named("Start", window, cx));
        r.run(Command::StartLayout("Start".into()), window, cx);
    });
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).start_layout.as_deref(), Some("Start")));
    ws.update_in(cx, |w, window, cx| {
        for id in ["t-rail", "t-review", "t-log"] {
            w.close_session(id, window, cx);
        }
    });
    assert!(tabs(&root, cx).is_empty());
    root.update_in(cx, |r, window, cx| r.restore_start_layout(window, cx));
    cx.run_until_parked();
    assert_eq!(tabs(&root, cx).len(), 3);
    root.update_in(cx, |r, window, cx| r.run(Command::StartLayout("Start".into()), window, cx));
    cx.update(|_, cx| assert!(prefs_store::get(cx).start_layout.is_none()));
}
