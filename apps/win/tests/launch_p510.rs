use gpui::{AppContext, Focusable, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::launch::switcher::SwitchEntry;
use orrery_win::features::launch::{ProjectSwitcherView, RestoreChoice, SwitcherEvent};
use orrery_win::features::workspace::layout::ToolTab;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::layouts::{SavedGroup, SavedLayout, SavedTab};
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, Arc<DevPaneInput>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let input = Arc::new(DevPaneInput::default());
    let services = Services::with_input(input.clone());
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, input, vcx)
}

fn entry(name: &str) -> SwitchEntry {
    SwitchEntry { machine: "local".into(), path: format!("/w/{name}"), name: name.into(), branch: None, sessions: 1, needs: 0, open: false }
}

fn layout(name: &str) -> SavedLayout {
    SavedLayout { name: name.into(), groups: vec![SavedGroup { tabs: vec![SavedTab::Shell { cwd: None, name: None }], active: 0, ..Default::default() }], focused: 0 }
}

fn switcher(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> gpui::Entity<ProjectSwitcherView> {
    root.read_with(cx, |r, _| r.dialog().cloned().expect("dialog").downcast::<ProjectSwitcherView>().expect("switcher"))
}

#[gpui::test]
fn switcher_repeat_steps_esc_clears_then_closes_and_focus_leaves_dialog(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_project_switcher(false, window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("switcher"));
    let view = switcher(&root, cx);
    let total = view.read_with(cx, |v, _| v.model().total());
    assert!(total >= 1);
    root.update_in(cx, |r, window, cx| r.open_project_switcher(false, window, cx));
    view.read_with(cx, |v, _| assert_eq!(v.model().selected(), 0));
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("switcher"));
    cx.simulate_input("zzzzqq");
    view.read_with(cx, |v, _| assert_eq!(v.model().empty_kind(), Some("switch.noMatch")));
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |v, _| assert_eq!(v.model().query(), ""));
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("switcher"));
    let handle = cx.update(|_, cx| view.focus_handle(cx));
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
    cx.update(|window, _| assert!(!handle.is_focused(window)));
}

#[gpui::test]
fn switcher_step_wraps_both_ways_in_the_view(cx: &mut TestAppContext) {
    let (_, _, cx) = setup(cx);
    let view = cx.new(|cx| ProjectSwitcherView::new(vec![entry("a"), entry("b"), entry("c")], cx));
    view.update(cx, |v, cx| v.step(false, cx));
    view.read_with(cx, |v, _| assert_eq!(v.model().selected(), 1));
    view.update(cx, |v, cx| v.step(true, cx));
    view.update(cx, |v, cx| v.step(true, cx));
    view.read_with(cx, |v, _| assert_eq!(v.model().selected(), 2));
}

#[gpui::test]
fn switcher_enter_and_ctrl_enter_emit_open_with_new_tab_flag(cx: &mut TestAppContext) {
    let (_, _, cx) = setup(cx);
    let view = cx.new(|cx| ProjectSwitcherView::new(vec![entry("alpha"), entry("beta")], cx));
    let log: Rc<RefCell<Vec<SwitcherEvent>>> = Rc::default();
    let l = log.clone();
    let _sub = cx.update(|_, cx| cx.subscribe(&view, move |_, ev: &SwitcherEvent, _| l.borrow_mut().push(ev.clone())));
    view.update(cx, |v, cx| v.move_by(1, cx));
    view.update(cx, |v, cx| v.commit(false, cx));
    view.update(cx, |v, cx| v.commit(true, cx));
    let got = log.borrow().clone();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0], SwitcherEvent::Open { machine: "local".into(), path: "/w/beta".into(), new_tab: false });
    assert_eq!(got[1], SwitcherEvent::Open { machine: "local".into(), path: "/w/beta".into(), new_tab: true });
}

#[gpui::test]
fn switcher_with_no_projects_shows_empty_message_and_enter_does_nothing(cx: &mut TestAppContext) {
    let (_, _, cx) = setup(cx);
    let view = cx.new(|cx| ProjectSwitcherView::new(Vec::new(), cx));
    let log: Rc<RefCell<usize>> = Rc::default();
    let l = log.clone();
    let _sub = cx.update(|_, cx| cx.subscribe(&view, move |_, _: &SwitcherEvent, _| *l.borrow_mut() += 1));
    view.update(cx, |v, cx| v.commit(false, cx));
    view.read_with(cx, |v, _| assert_eq!(v.model().empty_kind(), Some("switch.none")));
    assert_eq!(*log.borrow(), 0);
}

#[gpui::test]
fn layouts_dialog_rename_rejects_duplicates_delete_needs_confirm_and_saves_prefs(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    cx.update(|_, cx| {
        prefs_store::update(cx, |p| {
            p.layouts = vec![layout("Review"), layout("Review 2")];
            p.start_layout = Some("Review".into());
        });
    });
    root.update_in(cx, |r, window, cx| r.open_layouts_dialog(window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("layouts"));
    let view = root.read_with(cx, |r, _| r.dialog().cloned().expect("dialog").downcast::<orrery_win::features::launch::LayoutsDialogView>().expect("layouts"));
    cx.simulate_keystrokes("f2");
    view.update(cx, |v, cx| v.set_rename_text("Review 2", cx));
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |v, _| {
        assert!(v.is_renaming());
        assert_eq!(v.error().map(|e| e.key()), Some("layouts.err.duplicate"));
    });
    view.update(cx, |v, cx| v.set_rename_text("Fresh", cx));
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |v, _| {
        assert!(!v.is_renaming());
        assert_eq!(v.layouts()[0].name, "Fresh");
        assert_eq!(v.start(), Some("Fresh"));
    });
    cx.update(|_, cx| {
        let p = prefs_store::get(cx);
        assert_eq!((p.layouts[0].name.as_str(), p.start_layout.as_deref()), ("Fresh", Some("Fresh")));
    });
    cx.simulate_keystrokes("delete");
    view.read_with(cx, |v, _| assert_eq!(v.armed(), Some("Fresh")));
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |v, _| {
        assert_eq!(v.armed(), None);
        assert_eq!(v.layouts().len(), 2);
    });
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("layouts"));
    cx.simulate_keystrokes("delete enter");
    view.read_with(cx, |v, _| {
        assert_eq!(v.layouts().len(), 1);
        assert_eq!(v.start(), None);
    });
    cx.update(|_, cx| {
        let p = prefs_store::get(cx);
        assert_eq!((p.layouts.len(), p.start_layout.clone()), (1, None));
    });
    cx.simulate_keystrokes("delete enter");
    view.read_with(cx, |v, _| assert!(v.layouts().is_empty()));
    cx.simulate_keystrokes("enter");
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("layouts"));
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
}

#[gpui::test]
fn agent_choice_fills_only_the_picked_pane_and_never_submits(cx: &mut TestAppContext) {
    let (root, input, cx) = setup(cx);
    assert!(!root.update_in(cx, |r, window, cx| r.choose_agent("x".into(), window, cx)));
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| {
        w.open_session("t-rail", window, cx);
        w.open_session_split("t-review", window, cx);
        w.open_tool(ToolTab::Files { root: "/Users/dev/work/orrery".into() }, window, cx);
    });
    cx.run_until_parked();
    assert!(root.update_in(cx, |r, window, cx| r.choose_agent("shot.png".into(), window, cx)));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("agent-choice"));
    assert!(input.sent().is_empty());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
    assert!(input.sent().is_empty());
    root.update_in(cx, |r, window, cx| r.choose_agent("shot.png".into(), window, cx));
    cx.simulate_keystrokes("2");
    cx.run_until_parked();
    let sent = input.sent();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].ends_with("+shot.png"), "{sent:?}");
    assert!(sent[0].contains("t-review") || sent[0].contains("t-rail"));
}

#[gpui::test]
fn restore_picker_runs_only_existing_folders_and_enter_reports_choice(cx: &mut TestAppContext) {
    use core_vm::workspace::store::LastProject;
    let (root, _, cx) = setup(cx);
    let projects = vec![
        LastProject { key: "a".into(), cwd: Some("/w/a".into()), sessions: 2 },
        LastProject { key: "b".into(), cwd: Some("/w/gone".into()), sessions: 3 },
    ];
    let got: Rc<RefCell<Vec<RestoreChoice>>> = Rc::default();
    let g = got.clone();
    let gone = BTreeSet::from(["/w/gone".to_owned()]);
    let view = root.update_in(cx, |r, window, cx| r.open_restore_picker(projects, true, &gone, move |_, c, _, _| g.borrow_mut().push(c), window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("restore"));
    view.update(cx, |v, cx| v.toggle(1, cx));
    view.read_with(cx, |v, _| assert_eq!(v.choice(), RestoreChoice::Run(BTreeSet::from(["a".to_owned()]))));
    cx.simulate_keystrokes("enter");
    assert_eq!(got.borrow().as_slice(), [RestoreChoice::Run(BTreeSet::from(["a".to_owned()]))]);
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
}

#[gpui::test]
fn close_confirm_lists_every_busy_pane_and_esc_closes_nothing(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| {
        w.open_session("t-rail", window, cx);
        w.open_session_split("t-review", window, cx);
    });
    cx.run_until_parked();
    root.update_in(cx, |r, window, cx| r.request_close_many(&["t-rail".to_owned(), "t-review".to_owned()], window, cx));
    cx.run_until_parked();
    root.read_with(cx, |r, _| {
        let c = r.confirm_pending().expect("confirm");
        assert!(c.live);
        assert_eq!(c.busy.len(), 2);
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.confirm_pending().is_none()));
    ws.read_with(cx, |w, _| assert!(w.has_session("t-rail") && w.has_session("t-review")));
}

#[test]
fn agent_choice_text_keeps_every_line_and_inner_spaces() {
    assert_eq!(orrery_win::app::root_launch::fill_text("a\r\nb\n\nc \r"), "a\nb\n\nc ");
    assert_eq!(orrery_win::app::root_launch::fill_text("\n"), "");
    assert_eq!(orrery_win::app::root_launch::fill_text("x\u{1b}[31my\u{0}"), "x[31my");
}
