use gpui::{AppContext, Entity, Focusable, TestAppContext, VisualTestContext};
use orrery_win::app::commands::Command;
use orrery_win::app::root::{Page, Root};
use orrery_win::app::root_restore::{RestoreDecision, decide, last_projects, layout_for};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::inbox::InboxEvent;
use orrery_win::features::launch::RestoreChoice;
use orrery_win::features::rail::MenuItem;
use orrery_win::vm::dto::Event;
use orrery_win::vm::fixture_orbit::load;
use orrery_win::vm::layouts::{SavedGroup, SavedLayout, SavedTab};
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::marks::pin_key;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use core_vm::workspace::restore::{RestoreMode, RunInfo};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

fn setup(cx: &mut TestAppContext, collide: bool) -> (Entity<VmModel>, Entity<Root>, String, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    let (snap, spans) = load(jiff::Timestamp::now(), 3, 2);
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])], cx));
    let mut peers = orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now());
    peers[0].state.terminals[0].id = if collide { "L00".into() } else { "P1".into() };
    let machine = peers[0].info.id.clone();
    vm.update(cx, |m, cx| m.set_machines(peers, orrery_win::vm::fixture_peers::local_questions(), cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let v2 = vm.clone();
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(v2, services, window, cx));
    vcx.run_until_parked();
    (vm, root, machine, vcx)
}

fn toast_texts(root: &Entity<Root>, cx: &VisualTestContext) -> Vec<String> {
    root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.input.text.clone()).collect())
}

#[gpui::test]
fn state_for_resolves_by_machine_when_ids_collide(cx: &mut TestAppContext) {
    let (vm, _root, machine, cx) = setup(cx, true);
    vm.read_with(cx, |m, _| {
        let local = m.state_for(&SessionRef::new("local", "L00")).expect("local");
        let peer = m.state_for(&SessionRef::new(&machine, "L00")).expect("peer");
        assert!(!std::ptr::eq(local, peer));
        assert!(std::ptr::eq(local, &m.state));
        assert!(m.state_for(&SessionRef::new(&machine, "L01")).is_none());
        assert!(m.state_for(&SessionRef::new("nowhere", "L00")).is_none());
    });
}

#[gpui::test]
fn pin_by_ref_never_touches_the_other_machine(cx: &mut TestAppContext) {
    let (vm, _root, machine, cx) = setup(cx, true);
    let peer = SessionRef::new(&machine, "L00");
    let local = SessionRef::new("local", "L00");
    vm.update(cx, |m, cx| {
        assert!(m.toggle_pin_of(&peer, cx));
        assert!(m.is_pinned_of(&peer) && !m.is_pinned_of(&local));
        m.set_pins_of(std::slice::from_ref(&local), true, cx);
        assert!(m.is_pinned_of(&local));
        assert!(m.move_pin_of(&local, &peer, cx));
        assert_eq!(m.pin_order, vec!["L00".to_owned(), pin_key(&machine, "L00")]);
        m.set_pins_of(std::slice::from_ref(&peer), false, cx);
        assert!(m.is_pinned_of(&local) && !m.is_pinned_of(&peer));
    });
}

#[gpui::test]
fn rail_pin_menu_uses_the_row_machine(cx: &mut TestAppContext) {
    let (vm, root, machine, cx) = setup(cx, false);
    root.update_in(cx, |r, window, cx| {
        let rail = r.rail().clone();
        assert_eq!(rail.read(cx).ref_of("P1"), SessionRef::new(&machine, "P1"));
        assert_eq!(rail.read(cx).ref_of("L00"), SessionRef::new("local", "L00"));
        rail.update(cx, |rl, cx| rl.pick("P1", MenuItem::Pin, window, cx));
    });
    vm.read_with(cx, |m, _| {
        assert!(m.is_pinned_of(&SessionRef::new(&machine, "P1")));
        assert!(m.pinned.iter().all(|k| k != "P1"));
    });
}

#[gpui::test]
fn old_plain_peer_pins_migrate_once_and_local_pins_stay(cx: &mut TestAppContext) {
    let (vm, _root, machine, cx) = setup(cx, false);
    vm.update(cx, |m, cx| {
        m.set_pinned(vec!["P1".to_owned(), "L00".to_owned(), "ghost".to_owned()], cx);
        let peers = orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now());
        let mut peers = peers;
        peers[0].state.terminals[0].id = "P1".into();
        m.set_machines(peers, orrery_win::vm::fixture_peers::local_questions(), cx);
        assert_eq!(m.pin_order, vec![pin_key(&machine, "P1"), "L00".to_owned(), "ghost".to_owned()]);
        assert!(m.is_pinned_of(&SessionRef::new(&machine, "P1")));
    });
}

#[gpui::test]
fn colliding_plain_pin_stays_with_local_session(cx: &mut TestAppContext) {
    let (vm, _root, machine, cx) = setup(cx, true);
    vm.update(cx, |m, cx| {
        m.set_pinned(vec!["L00".to_owned()], cx);
        let mut peers = orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now());
        peers[0].state.terminals[0].id = "L00".into();
        m.set_machines(peers, orrery_win::vm::fixture_peers::local_questions(), cx);
        assert!(m.is_pinned_of(&SessionRef::new("local", "L00")) && !m.is_pinned_of(&SessionRef::new(&machine, "L00")));
    });
}

#[gpui::test]
fn inbox_open_for_a_peer_session_never_opens_the_local_twin(cx: &mut TestAppContext) {
    let (_vm, root, machine, cx) = setup(cx, true);
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    let inbox = root.read_with(cx, |r, _| r.inbox().cloned().expect("inbox"));
    inbox.update(cx, |_, cx| cx.emit(InboxEvent::OpenSession(SessionRef::new(&machine, "L00"))));
    cx.run_until_parked();
    inbox.update(cx, |_, cx| cx.emit(InboxEvent::ViewDiff(SessionRef::new(&machine, "L00"))));
    cx.run_until_parked();
    let open = root.read_with(cx, |r, cx| r.workspace().read(cx).open_sessions());
    assert!(open.is_empty(), "{open:?}");
    assert_eq!(toast_texts(&root, cx).len(), 1);
    inbox.update(cx, |_, cx| cx.emit(InboxEvent::OpenSession(SessionRef::new("local", "L00"))));
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, cx| r.workspace().read(cx).open_sessions()).contains("L00"));
}

#[gpui::test]
fn open_project_on_a_peer_flashes_instead_of_opening_a_local_twin(cx: &mut TestAppContext) {
    let (vm, root, machine, cx) = setup(cx, true);
    let path = vm.read_with(cx, |m, _| m.tree.machines.iter().find(|x| x.info.id == machine).and_then(|x| x.projects.first()).map(|p| p.path.clone())).expect("peer project");
    root.update_in(cx, |r, window, cx| r.open_project(&machine, &path, window, cx));
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, cx| r.workspace().read(cx).open_sessions()).is_empty());
    assert_eq!(toast_texts(&root, cx).len(), 1);
}

#[gpui::test]
fn closing_an_overlay_on_inbox_returns_focus_to_inbox(cx: &mut TestAppContext) {
    let (_vm, root, _m, cx) = setup(cx, false);
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    root.update_in(cx, |r, window, cx| r.open_palette(orrery_win::app::commands::PaletteKind::Commands, window, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert!(root.read_with(cx, |r, _| r.palette().is_none()));
    let inbox = root.read_with(cx, |r, _| r.inbox().cloned().expect("inbox"));
    let h = cx.update(|_, cx| inbox.focus_handle(cx));
    cx.update(|window, _| assert!(h.is_focused(window)));
}

#[gpui::test]
fn note_toast_times_out_and_a_new_one_restarts_the_timer(cx: &mut TestAppContext) {
    let (_vm, root, _m, cx) = setup(cx, false);
    root.update(cx, |r, cx| r.note_toast("a".into(), cx));
    cx.executor().advance_clock(Duration::from_millis(4000));
    root.update(cx, |r, cx| r.note_toast("b".into(), cx));
    cx.executor().advance_clock(Duration::from_millis(4000));
    cx.run_until_parked();
    assert_eq!(toast_texts(&root, cx), vec!["b".to_owned()]);
    cx.executor().advance_clock(Duration::from_millis(2500));
    cx.run_until_parked();
    assert!(toast_texts(&root, cx).is_empty());
}

#[gpui::test]
fn escape_in_inbox_leaves_inbox_even_with_a_toast_showing(cx: &mut TestAppContext) {
    let (_vm, root, _m, cx) = setup(cx, false);
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    root.update(cx, |r, cx| r.note_toast("info".into(), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
}

#[gpui::test]
fn dialog_subscriptions_do_not_pile_up_on_root(cx: &mut TestAppContext) {
    let (_vm, root, _m, cx) = setup(cx, false);
    let before = root.read_with(cx, |r, _| r.subs_len());
    for _ in 0..4 {
        root.update_in(cx, |r, window, cx| r.open_layouts_dialog(window, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        root.update_in(cx, |r, window, cx| r.open_project_switcher(false, window, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        cx.simulate_keystrokes("escape");
    }
    assert_eq!(root.read_with(cx, |r, _| r.subs_len()), before);
}

#[gpui::test]
fn commands_open_the_launch_dialogs(cx: &mut TestAppContext) {
    let (_vm, root, _m, cx) = setup(cx, false);
    root.update_in(cx, |r, window, cx| r.run(Command::Projects, window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("switcher"));
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("escape");
    root.update_in(cx, |r, window, cx| r.run(Command::Layouts, window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("layouts"));
}

fn tabs(v: Vec<SavedTab>) -> SavedLayout {
    SavedLayout { name: "last".into(), groups: vec![SavedGroup { tabs: v, active: 0, ..Default::default() }], focused: 0 }
}

fn shell(c: &str) -> SavedTab {
    SavedTab::Shell { cwd: Some(c.into()), name: None }
}

#[test]
fn restore_decision_follows_mode_and_run_state() {
    let first_unclean = RunInfo { first: true, unclean: true };
    assert_eq!(decide(first_unclean, RestoreMode::Ask, true, true), RestoreDecision::Picker { unclean: true });
    assert_eq!(decide(RunInfo { first: true, unclean: false }, RestoreMode::Ask, true, true), RestoreDecision::Picker { unclean: false });
    assert_eq!(decide(first_unclean, RestoreMode::Auto, true, true), RestoreDecision::Auto);
    assert_eq!(decide(first_unclean, RestoreMode::Off, true, true), RestoreDecision::Nothing);
    assert_eq!(decide(first_unclean, RestoreMode::Ask, false, true), RestoreDecision::Nothing);
    assert_eq!(decide(first_unclean, RestoreMode::Ask, true, false), RestoreDecision::Nothing);
    assert_eq!(decide(RunInfo { first: false, unclean: true }, RestoreMode::Ask, true, true), RestoreDecision::Nothing);
}

#[test]
fn last_projects_group_tabs_by_cwd_and_count_sessions() {
    let saved = tabs(vec![shell("/a"), SavedTab::Session { id: "s1".into() }, shell("/a"), SavedTab::Changes { repo: "/b".into() }]);
    let cwds = BTreeMap::from([("s1".to_owned(), "/b".to_owned())]);
    let p = last_projects(&saved, &cwds);
    assert_eq!(p.iter().map(|x| (x.key.as_str(), x.sessions)).collect::<Vec<_>>(), vec![("/a", 2), ("/b", 1)]);
}

#[test]
fn restore_layout_runs_only_picked_shells_or_none_for_layout_only() {
    let saved = tabs(vec![shell("/a"), shell("/b"), SavedTab::Session { id: "s".into() }]);
    let picked = layout_for(&saved, &RestoreChoice::Run(BTreeSet::from(["/b".to_owned()])));
    assert_eq!(picked.groups[0].tabs, vec![shell("/b"), SavedTab::Session { id: "s".into() }]);
    let all = layout_for(&saved, &RestoreChoice::Run(BTreeSet::new()));
    assert_eq!(all.tab_count(), 3);
    let only = layout_for(&saved, &RestoreChoice::LayoutOnly);
    assert_eq!(only.groups[0].tabs, vec![SavedTab::Session { id: "s".into() }]);
}

#[gpui::test]
fn workspace_changes_are_remembered_and_unclean_start_opens_the_restore_picker(cx: &mut TestAppContext) {
    let (_vm, root, _m, cx) = setup(cx, false);
    root.update_in(cx, |r, window, cx| r.workspace().clone().update(cx, |w, cx| w.new_shell_in("/work/x", window, cx)));
    cx.run_until_parked();
    let last = cx.update(|_, cx| prefs_store::try_get(cx).and_then(|p| p.last_layout.clone())).expect("last layout remembered");
    assert_eq!(last.tab_count(), 1);
    let projects = last_projects(&last, &BTreeMap::new());
    root.update_in(cx, |r, window, cx| {
        r.workspace().clone().update(cx, |w, cx| w.close_active(window, cx));
        r.apply_restore(RunInfo { first: true, unclean: true }, RestoreMode::Ask, last, projects, BTreeSet::new(), window, cx);
    });
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("restore"));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!root.read_with(cx, |r, cx| r.workspace().read(cx).layout().is_empty()));
}
