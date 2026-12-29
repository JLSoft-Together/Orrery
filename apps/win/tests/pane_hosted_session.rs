#![cfg(windows)]

use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::app::root::{Page, Root};
use orrery_win::features::workspace::layout::{LocalLaunch, ViewMode};
use orrery_win::term::{PaneHost, PaneHosts, PaneOpen, RemotePty, TermFeed};
use orrery_win::ui::theme::ThemeId;
use orrery_win::vm::dto::{Event, Terminal};
use orrery_win::vm::source::SourceMsg;
use rail_orca4_support::stage;
use std::sync::Arc;

const SHELL_PID: u32 = 4242;
const SID: &str = "t-typed";

struct Pty;

impl RemotePty for Pty {
    fn input(&self, _: &[u8]) -> bool {
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

struct Host;

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        feed.marks().lock().pid = Some(SHELL_PID);
        Ok(Box::new(Pty))
    }
}

fn claude(ended: bool) -> Terminal {
    Terminal {
        id: SID.into(),
        title: "orrery-0a".into(),
        status: "idle".into(),
        cwd: Some("C:\\work\\moved".into()),
        process_id: Some(4300),
        parent_process_id: Some(SHELL_PID),
        ended_at: ended.then(|| "2026-12-30T00:30:00Z".into()),
        ..Default::default()
    }
}

fn report(root: &Entity<Root>, ended: bool, cx: &mut VisualTestContext) {
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::TerminalUpsert(claude(ended))])], cx));
    cx.run_until_parked();
}

fn shell_running_claude(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    cx.update(|window, cx| {
        cx.set_global(PaneHosts(Arc::new(Host)));
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            r.workspace().clone().update(cx, |w, cx| w.launch_local(LocalLaunch::shell_in(Some("C:\\work\\app".into())), window, cx));
        })
    });
    cx.run_until_parked();
    report(&root, false, cx);
    (root, cx)
}

fn tabs(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().tab_ids().count())
}

fn has_session_head(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("ws.head.0.status").is_some()
}

fn active(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).active_session())
}

#[gpui::test]
fn claude_typed_in_a_shell_turns_that_tab_into_its_session(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    assert_eq!(active(&root, cx).as_deref(), Some(SID));
    assert_eq!(root.read_with(cx, |r, cx| r.rail().read(cx).selected().map(str::to_owned)).as_deref(), Some(SID));
    assert_eq!(tabs(&root, cx), 1);
    assert!(has_session_head(cx));
}

#[gpui::test]
fn side_panels_follow_the_session_folder_when_the_shell_moved(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    let cwd = |cx: &mut VisualTestContext| root.read_with(cx, |r, cx| r.workspace().read(cx).active_cwd(cx));
    assert_eq!(cwd(cx).as_deref(), Some("C:\\work\\moved"));
    report(&root, true, cx);
    assert_eq!(cwd(cx).as_deref(), Some("C:\\work\\app"));
}

#[gpui::test]
fn picking_the_session_focuses_the_shell_tab_instead_of_adding_one(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.workspace().clone().update(cx, |w, cx| w.new_shell(window, cx));
            r.open_pane_or_session(SID, window, cx);
        })
    });
    cx.run_until_parked();
    assert_eq!(tabs(&root, cx), 2);
    assert_eq!(active(&root, cx).as_deref(), Some(SID));
}

#[gpui::test]
fn the_tab_is_a_plain_shell_again_after_claude_exits(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    cx.update(|window, cx| root.update(cx, |r, cx| r.workspace().clone().update(cx, |w, cx| w.toggle_view(window, cx))));
    cx.run_until_parked();
    let mode = |cx: &mut VisualTestContext| root.read_with(cx, |r, cx| r.workspace().read(cx).layout().active_tab().map(|t| t.mode));
    assert_eq!(mode(cx), Some(ViewMode::Chat));
    report(&root, true, cx);
    assert_eq!(active(&root, cx), None);
    assert_eq!(mode(cx), Some(ViewMode::Terminal));
    assert!(!has_session_head(cx));
}

#[gpui::test]
fn closing_the_session_pane_never_kills_the_shell_that_runs_it(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.workspace().clone().update(cx, |w, cx| {
                assert!(!w.has_session(SID));
                assert!(!w.close_session(SID, window, cx));
            })
        })
    });
    assert_eq!(tabs(&root, cx), 1);
}

fn close_active(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| root.update(cx, |r, cx| r.workspace().clone().update(cx, |w, cx| w.close_active(window, cx))));
    cx.run_until_parked();
}

fn project_shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |r, cx| r.vm().read(cx).tree.machines[0].projects.iter().any(|p| p.path == "C:\\work\\moved"))
}

#[gpui::test]
fn closing_the_last_pane_removes_the_project_once_its_agent_ends(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    close_active(&root, cx);
    assert!(project_shown(&root, cx));
    report(&root, true, cx);
    assert!(!project_shown(&root, cx));
}

#[gpui::test]
fn closing_the_last_pane_removes_a_project_whose_agent_had_already_ended(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    cx.update(|window, cx| root.update(cx, |r, cx| r.workspace().clone().update(cx, |w, cx| w.new_shell_in("C:\\work\\moved", window, cx))));
    cx.run_until_parked();
    report(&root, true, cx);
    assert!(project_shown(&root, cx));
    close_active(&root, cx);
    assert!(!project_shown(&root, cx));
}

#[gpui::test]
fn the_project_stays_while_another_of_its_panes_is_open(cx: &mut TestAppContext) {
    let (root, cx) = shell_running_claude(cx);
    let claude_tab = root.read_with(cx, |r, cx| r.workspace().read(cx).layout().active_tab().map(|t| t.id)).expect("tab");
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.workspace().clone().update(cx, |w, cx| {
                w.new_shell_in("C:\\work\\moved", window, cx);
                w.close_tab(claude_tab, window, cx);
            })
        })
    });
    cx.run_until_parked();
    report(&root, true, cx);
    assert!(project_shown(&root, cx));
    close_active(&root, cx);
    assert!(!project_shown(&root, cx));
}
