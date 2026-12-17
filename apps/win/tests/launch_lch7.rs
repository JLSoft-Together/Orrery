use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::launch::NewSessionView;
use orrery_win::features::launch::model::{WorktreeMode, machines_from};
use orrery_win::features::launch::quick::{NavKey, QuickKind};
use orrery_win::features::workspace::layout::{TabKind, ToolTab};
use orrery_win::vm::dto::Terminal;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::launch::LaunchAgent;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (Entity<Root>, Entity<VmModel>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view({
        let vm = vm.clone();
        move |window, cx| Root::new(vm, services, window, cx)
    });
    vcx.run_until_parked();
    (root, vm, vcx)
}

fn end_a_session_in_every_project(vm: &Entity<VmModel>, cx: &mut VisualTestContext) {
    let projects: Vec<String> = vm.read_with(cx, |m, _| {
        machines_from(&m.tree, &m.worktrees.table).into_iter().filter(|x| x.info.is_local()).flat_map(|x| x.projects).map(|p| p.path).collect()
    });
    vm.update(cx, |m, _| {
        for (i, p) in projects.iter().enumerate() {
            m.state.terminals.push(Terminal {
                id: format!("term-{i}"),
                claude_session_id: Some(format!("{i:08}-2222-3333-4444-555555555555")),
                cwd: Some(format!("{p}/sub")),
                started_at: Some("2026-12-15T08:00:00Z".into()),
                ended_at: Some("2026-12-15T09:00:00Z".into()),
                ..Default::default()
            });
        }
    });
}

fn launcher(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<NewSessionView> {
    root.read_with(cx, |r, _| r.launcher().cloned().expect("launcher"))
}

fn active_kind(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<TabKind> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().active_tab().map(|t| t.kind.clone()))
}

fn tab_count(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().tab_ids().count())
}

#[gpui::test]
fn resume_of_a_session_whose_folder_is_gone_opens_nothing_and_says_so_in_the_form(cx: &mut TestAppContext) {
    let (root, vm, cx) = setup(cx);
    end_a_session_in_every_project(&vm, cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    let ids: Vec<String> = view.read_with(cx, |v, _| v.model().resumes_here().iter().map(|r| r.id.clone()).collect());
    assert!(!ids.is_empty());
    assert_eq!(view.read_with(cx, |v, _| v.selected().cloned()), None);
    let before = tab_count(&root, cx);
    cx.simulate_keystrokes("down");
    assert_eq!(view.read_with(cx, |v, _| v.selected().cloned()), Some(NavKey::Resume(ids[0].clone())));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.launcher().is_some()));
    assert_eq!(tab_count(&root, cx), before);
    assert!(view.read_with(cx, |v, _| v.error().is_some()));
}

#[gpui::test]
fn enter_in_the_branch_field_never_runs_the_selected_row(cx: &mut TestAppContext) {
    let (root, vm, cx) = setup(cx);
    end_a_session_in_every_project(&vm, cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    cx.simulate_keystrokes("down");
    assert!(view.read_with(cx, |v, _| v.selected().is_some()));
    view.update_in(cx, |v, window, cx| v.set_mode(WorktreeMode::New, window, cx));
    assert_eq!(view.read_with(cx, |v, _| v.selected().cloned()), None);
    let before = tab_count(&root, cx);
    cx.simulate_keystrokes("down");
    assert_eq!(view.read_with(cx, |v, _| v.selected().cloned()), None);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(tab_count(&root, cx), before);
    assert!(view.read_with(cx, |v, _| v.error().is_none()));
}

#[gpui::test]
fn changing_agent_or_project_clears_the_selected_row(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    cx.simulate_keystrokes("up");
    assert!(view.read_with(cx, |v, _| v.selected().is_some()));
    view.update(cx, |v, cx| v.set_agent(LaunchAgent::Codex, cx));
    assert_eq!(view.read_with(cx, |v, _| v.selected().cloned()), None);
}

#[gpui::test]
fn resume_never_lists_running_or_unsafe_sessions(cx: &mut TestAppContext) {
    let (root, vm, cx) = setup(cx);
    end_a_session_in_every_project(&vm, cx);
    let live = vm.read_with(cx, |m, _| m.state.terminals.last().and_then(|t| t.claude_session_id.clone())).expect("session");
    vm.update(cx, |m, _| {
        let cwd = m.state.terminals.last().and_then(|t| t.cwd.clone());
        m.state.terminals.push(Terminal { id: "term-live".into(), cwd: cwd.clone(), claude_session_id: Some(live.clone()), ..Default::default() });
        m.state.terminals.push(Terminal { id: "term-bad".into(), cwd, claude_session_id: Some("not an id".into()), ended_at: Some("2026-12-16T09:00:00Z".into()), ..Default::default() });
    });
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    view.read_with(cx, |v, _| assert!(v.model().resumes_here().iter().all(|r| r.id != live && r.id != "not an id")));
}

#[gpui::test]
fn up_from_nothing_reaches_home_and_launches_the_agent_in_the_home_folder(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    cx.simulate_keystrokes("up");
    assert_eq!(view.read_with(cx, |v, _| v.selected().cloned()), Some(NavKey::Quick(QuickKind::Home)));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.launcher().is_none()));
    match active_kind(&root, cx) {
        Some(TabKind::Local(l)) => {
            assert_eq!(l.cwd, None);
            assert!(l.command.as_deref().is_some_and(|c| c.starts_with("claude")));
        }
        other => panic!("expected a local pane, got {other:?}"),
    }
}

#[gpui::test]
fn disabled_rows_are_skipped_by_the_arrows(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    let mut seen = Vec::new();
    for _ in 0..24 {
        cx.simulate_keystrokes("down");
        let at = view.read_with(cx, |v, _| v.selected().cloned());
        if seen.contains(&at) {
            break;
        }
        seen.push(at);
    }
    assert!(!seen.contains(&Some(NavKey::Quick(QuickKind::DevUrl))));
    assert!(!seen.contains(&Some(NavKey::Quick(QuickKind::Browser))));
    assert!(!seen.contains(&Some(NavKey::Quick(QuickKind::Log))));
    assert!(seen.contains(&Some(NavKey::Quick(QuickKind::OpenFile))));
    assert!(seen.contains(&Some(NavKey::Quick(QuickKind::Browse))));
}

#[gpui::test]
fn open_file_row_opens_the_files_tool_for_the_selected_project(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    let project = view.read_with(cx, |v, _| v.model().project.clone().expect("project"));
    for _ in 0..24 {
        if view.read_with(cx, |v, _| v.selected() == Some(&NavKey::Quick(QuickKind::OpenFile))) {
            break;
        }
        cx.simulate_keystrokes("down");
    }
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.launcher().is_none()));
    assert_eq!(active_kind(&root, cx), Some(TabKind::Tool(ToolTab::Files { root: project })));
}
