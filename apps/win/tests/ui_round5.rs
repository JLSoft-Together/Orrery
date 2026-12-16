use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::keymap::{OpenOrbit, OpenUsage};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::launch::model::WorktreeMode;
use orrery_win::features::rail::MenuItem;
use orrery_win::features::workspace::layout::TabKind;
use orrery_win::vm::dto::Event;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::orbit::StatusFilter;
use orrery_win::vm::orbit_lanes::OrbitRow;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, Arc<SampleGitSource>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| {
        let mut m = VmModel::start(Box::new(FixtureSource::new()), false, cx);
        m.set_commands(Arc::new(orrery_win::vm::commands::RecordingCommands::default()));
        m
    });
    cx.run_until_parked();
    let git = Arc::new(SampleGitSource::default());
    let mut services = Services::with_input(Arc::new(DevPaneInput::default()));
    services.git = git.clone();
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, git, vcx)
}

fn session_tabs(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups.iter().flat_map(|g| &g.tabs).filter(|t| matches!(t.kind, TabKind::Session(_))).count())
}

#[gpui::test]
fn orbit_selects_without_opening_a_pane(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    cx.dispatch_action(OpenOrbit);
    cx.run_until_parked();
    let orbit = root.read_with(cx, |r, _| {
        assert_eq!(r.page(), Page::Orbit);
        r.orbit().cloned().expect("orbit")
    });
    orbit.update(cx, |o, cx| {
        assert_eq!(o.data().sessions.len(), 3);
        assert!(matches!(o.data().rows[0], OrbitRow::Lane(_)));
        o.select_id("t-rail", cx);
    });
    cx.run_until_parked();
    orbit.read_with(cx, |o, _| {
        let d = o.detail().expect("detail");
        assert!(d.lanes.len() >= 3 && d.span_count > 0 && !d.files.is_empty() && !d.activity.is_empty());
    });
    assert_eq!(session_tabs(&root, cx), 0);
    orbit.update(cx, |o, cx| o.open_pane(&orrery_win::vm::machines::SessionRef::new("local", "t-rail"), cx));
    cx.run_until_parked();
    assert_eq!(session_tabs(&root, cx), 1);
    root.read_with(cx, |r, _| assert_eq!(r.page(), Page::Workspace));
}

#[gpui::test]
fn orbit_filters_search_and_pins(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    cx.dispatch_action(OpenOrbit);
    cx.run_until_parked();
    let orbit = root.read_with(cx, |r, _| r.orbit().cloned().expect("orbit"));
    orbit.update(cx, |o, cx| {
        o.set_status_filter(StatusFilter::Needs, cx);
        let ids: Vec<&str> = o.data().lanes.iter().flat_map(|l| &l.sessions).map(|&i| o.data().sessions[i].id.as_str()).collect();
        assert_eq!(ids, ["t-review"]);
        o.set_status_filter(StatusFilter::All, cx);
        o.set_query("chángelog", cx);
        assert_eq!(o.data().lanes[0].sessions.len(), 1);
        o.set_query("", cx);
        o.toggle_pin("t-log", cx);
    });
    cx.run_until_parked();
    orbit.read_with(cx, |o, _| {
        let lane = &o.data().lanes[0];
        assert_eq!(o.data().sessions[lane.sessions[0]].id, "t-log");
    });
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).pinned, ["t-log"]));
}

#[gpui::test]
fn rail_rename_pin_and_close_need_owner_steps(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    let rail = root.read_with(cx, |r, _| r.rail().clone());
    rail.update_in(cx, |r, window, cx| {
        r.pick("t-rail", MenuItem::Rename, window, cx);
        assert_eq!(r.renaming(), Some("t-rail"));
    });
    cx.simulate_keystrokes("x enter");
    cx.run_until_parked();
    root.read_with(cx, |r, cx| {
        let title = r.vm().read(cx).state.terminal("t-rail").and_then(|t| t.alias.clone());
        assert_eq!(title.as_deref(), Some("Fix rail fold statex"));
    });
    rail.update_in(cx, |r, window, cx| r.pick("t-review", MenuItem::Pin, window, cx));
    root.read_with(cx, |r, cx| assert!(r.vm().read(cx).pinned.contains("t-review")));
    root.update_in(cx, |r, window, cx| {
        r.request_close("t-rail", window, cx);
        assert!(r.confirm_pending().is_none());
    });
    rail.update_in(cx, |r, window, cx| r.pick("t-rail", MenuItem::Open, window, cx));
    cx.run_until_parked();
    assert_eq!(session_tabs(&root, cx), 1);
    rail.update_in(cx, |r, window, cx| {
        let f = r.facts("t-rail", cx).expect("facts");
        assert!(f.open && f.local);
        r.pick("t-rail", MenuItem::ClosePane, window, cx);
    });
    cx.run_until_parked();
    root.read_with(cx, |r, _| assert!(r.confirm_pending().is_some_and(|c| c.live)));
    assert_eq!(session_tabs(&root, cx), 1);
    root.update_in(cx, |r, window, cx| r.confirm_close(window, cx));
    cx.run_until_parked();
    assert_eq!(session_tabs(&root, cx), 0);
    root.read_with(cx, |r, cx| assert!(r.vm().read(cx).state.terminal("t-rail").is_some()));
}

#[gpui::test]
fn usage_shows_source_numbers_only(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    cx.dispatch_action(OpenUsage);
    cx.run_until_parked();
    let (usage, vm) = root.read_with(cx, |r, _| (r.usage().cloned().expect("usage"), r.vm().clone()));
    let expected = vm.read_with(cx, |m, _| {
        let today = orrery_win::vm::usage::day_key(jiff::Timestamp::now(), 0, &jiff::tz::TimeZone::system());
        m.state.usage.buckets.values().filter(|b| b.day == today).map(|b| b.input + b.output + b.cache_write_5m + b.cache_write_1h + b.cache_read).sum::<u64>()
    });
    usage.read_with(cx, |u, _| {
        assert!(u.data().received);
        assert_eq!(u.data().today.total(), expected);
        assert_eq!(u.data().limits.len(), 3);
    });
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        snap.usage = None;
        m.state = orrery_win::vm::state::MonitorState::default();
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.run_until_parked();
    usage.read_with(cx, |u, _| assert!(!u.data().received && u.data().today.total() == 0));
}

#[gpui::test]
fn new_worktree_runs_git_only_on_create(cx: &mut TestAppContext) {
    let (root, git, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let sheet = root.read_with(cx, |r, _| r.launcher().cloned().expect("sheet"));
    sheet.update_in(cx, |s, window, cx| {
        s.set_mode(WorktreeMode::New, window, cx);
        s.set_branch("bad..x", cx);
    });
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        assert!(s.model().request().is_none());
        s.create(cx);
        s.set_branch("feat/x", cx);
    });
    assert!(git.log().is_empty());
    sheet.update(cx, |s, cx| s.create(cx));
    cx.run_until_parked();
    assert_eq!(git.log(), ["worktree add /Users/dev/work/orrery-wt/feat-x feat/x"]);
    let cwd = root.read_with(cx, |r, cx| {
        r.workspace().read(cx).layout().active_tab().and_then(|t| match &t.kind {
            TabKind::Local(l) => l.cwd.clone(),
            _ => None,
        })
    });
    assert_eq!(cwd.as_deref(), Some("/Users/dev/work/orrery-wt/feat-x"));
}

#[gpui::test]
fn permission_waits_bypass_the_project_limit(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    let notifier = Arc::new(RecordingNotifier::default());
    let mut hub = orrery_win::app::notify_hub::NotifyHub::new(notifier.clone());
    let mut flip = |status: &str, why: &str, cx: &mut VisualTestContext| {
        let (status, why) = (status.to_owned(), why.to_owned());
        vm.update(cx, |m, cx| {
            let mut snap = m.state.to_snapshot();
            for t in snap.terminals.iter_mut() {
                t.status = status.clone();
                t.waiting_for = Some(why.clone());
            }
            m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
        });
        cx.update(|_, cx| hub.observe(vm.read(cx), false, cx))
    };
    flip("working", "", cx);
    assert_eq!(flip("waiting", "Bash", cx).len(), 3);
    flip("working", "", cx);
    assert!(flip("waiting", "Bash", cx).is_empty());
    flip("working", "", cx);
    let sec = flip("waiting", "permission: Bash", cx);
    assert_eq!(sec.len(), 3);
    assert!(sec.iter().all(|n| n.security && n.thread == "security" && n.id.starts_with("security:")));
}

#[gpui::test]
fn diff_notes_survive_reopening_the_repo(cx: &mut TestAppContext) {
    use orrery_win::features::changes::{ChangesDeps, ChangesView};
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let notes = Arc::new(orrery_win::vm::notes::MemoryNoteStore::default());
    let deps = ChangesDeps {
        git: Arc::new(SampleGitSource::default()),
        watcher: Arc::new(orrery_win::vm::watch::ManualWatcher::default()),
        input: Arc::new(DevPaneInput::default()),
        notes: notes.clone(),
        targets: std::rc::Rc::new(|_| Vec::new()),
    };
    let d2 = deps.clone();
    let (view, cx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), deps, cx));
    cx.run_until_parked();
    let first = view.read_with(cx, |v, _| v.state().diff.rows.iter().position(|r| orrery_win::features::changes::model::is_code(r.kind)).expect("code row"));
    view.update_in(cx, |v, window, cx| {
        v.click_row(first, false, window, cx);
        v.set_comment_text("keep me", cx);
        v.save_comment(cx);
    });
    cx.run_until_parked();
    let again = cx.new(|cx| ChangesView::new("/r/orrery".into(), d2, cx));
    cx.run_until_parked();
    again.read_with(cx, |v, _| {
        assert_eq!(v.state().comments.len(), 1);
        assert_eq!(v.state().comments[0].text, "keep me");
        assert!(!v.state().comments[0].stale);
        assert_eq!(v.state().next_id, 2);
    });
}
