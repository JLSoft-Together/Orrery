use core_vm::git_refs::{DatePreset, GraphMode, LogPage, LogQuery, RefsOk};
use gpui::{AppContext, Entity, Focusable, IntoElement, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::app::commands::Command;
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::gitlog::{LogDeps, LogView, Menu};
use orrery_win::features::launch::{LaunchEvent, QuickAction};
use orrery_win::features::workspace::layout::{TabKind, ToolTab};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::git_log::{GitLogSource, LogDiff};
use orrery_win::vm::git_log_sample::{SAMPLE_PAGE, SampleGitLogSource, sample_hash};
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::{self, PrefsStore};
use orrery_win::vm::services::Services;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

struct Counting {
    inner: SampleGitLogSource,
    refs: Arc<AtomicUsize>,
}

impl GitLogSource for Counting {
    fn refs(&self, root: &str) -> Result<RefsOk, String> {
        self.refs.fetch_add(1, Ordering::SeqCst);
        self.inner.refs(root)
    }

    fn page(&self, root: &str, query: &LogQuery) -> Result<LogPage, String> {
        self.inner.page(root, query)
    }

    fn commit(&self, root: &str, hash: &str) -> Value {
        self.inner.commit(root, hash)
    }

    fn contains(&self, root: &str, hash: &str) -> Result<Vec<String>, String> {
        self.inner.contains(root, hash)
    }

    fn diff(&self, root: &str, hash: &str, path: &str, orig: Option<&str>) -> Result<LogDiff, String> {
        self.inner.diff(root, hash, path, orig)
    }
}

struct Rig {
    deps: LogDeps,
    watcher: Arc<ManualWatcher>,
    refs: Arc<AtomicUsize>,
}

fn rig(total: usize) -> Rig {
    let refs = Arc::new(AtomicUsize::new(0));
    let watcher = Arc::new(ManualWatcher::default());
    let deps = LogDeps { src: Arc::new(Counting { inner: SampleGitLogSource::with_total(total), refs: refs.clone() }), watcher: watcher.clone() };
    Rig { deps, watcher, refs }
}

fn globals(cx: &mut TestAppContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
    });
}

fn draw(view: &Entity<LogView>, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(1100.0), px(760.0)), move |_, _| v.into_any_element());
}

fn settle(view: &Entity<LogView>, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
    draw(view, cx);
    cx.run_until_parked();
}

fn mount(cx: &mut TestAppContext, total: usize) -> (Entity<LogView>, Rig, &mut VisualTestContext) {
    globals(cx);
    let r = rig(total);
    let deps = r.deps.clone();
    let (view, vcx) = cx.add_window_view(move |_, cx| LogView::new("/r/app".into(), deps, cx));
    settle(&view, vcx);
    view.update_in(vcx, |v, window, cx| {
        let h = v.focus_handle(cx);
        window.focus(&h, cx);
    });
    settle(&view, vcx);
    (view, r, vcx)
}

fn selected(view: &Entity<LogView>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |v, _| v.state().selected.clone())
}

fn count(view: &Entity<LogView>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |v, _| v.state().commits.len())
}

fn press(view: &Entity<LogView>, cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(view, cx);
}

#[gpui::test]
fn keys_move_the_selection_and_the_detail_follows(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 1200);
    assert_eq!(selected(&view, cx), Some(sample_hash(0)));
    assert_eq!(view.read_with(cx, |v, _| v.commit_info().map(|i| i.hash.clone())), Some(sample_hash(0)));
    press(&view, cx, "j");
    press(&view, cx, "down");
    assert_eq!(selected(&view, cx), Some(sample_hash(2)));
    press(&view, cx, "k");
    assert_eq!(selected(&view, cx), Some(sample_hash(1)));
    assert_eq!(view.read_with(cx, |v, _| v.commit_info().map(|i| i.hash.clone())), Some(sample_hash(1)));
    press(&view, cx, "end");
    assert_eq!(selected(&view, cx), Some(sample_hash(SAMPLE_PAGE - 1)));
    press(&view, cx, "home");
    assert_eq!(selected(&view, cx), Some(sample_hash(0)));
    press(&view, cx, "pagedown");
    assert!(selected(&view, cx) != Some(sample_hash(0)));
}

#[gpui::test]
fn reaching_the_end_loads_the_next_page(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 1200);
    assert_eq!(count(&view, cx), SAMPLE_PAGE);
    press(&view, cx, "end");
    assert_eq!(count(&view, cx), SAMPLE_PAGE * 2);
    press(&view, cx, "end");
    assert_eq!(count(&view, cx), 1200);
    press(&view, cx, "end");
    assert_eq!(count(&view, cx), 1200);
}

#[gpui::test]
fn a_filter_goes_flat_and_clear_brings_the_graph_back(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 120);
    view.update(cx, |v, cx| v.filter_text("Commit number 1", cx));
    settle(&view, cx);
    view.read_with(cx, |v, _| {
        assert_eq!(v.state().mode(), GraphMode::Flat);
        assert!(!v.state().commits.is_empty());
        assert!(v.state().commits.iter().all(|c| c.subject.contains("Commit number 1")));
    });
    view.update(cx, |v, cx| v.clear_filters(cx));
    settle(&view, cx);
    view.read_with(cx, |v, _| {
        assert_eq!(v.state().mode(), GraphMode::Graph);
        assert_eq!(v.state().filters.text, "");
        assert_eq!(v.state().commits.len(), 120);
    });
}

#[gpui::test]
fn a_reply_for_an_older_filter_never_replaces_the_newest(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 400);
    view.update(cx, |v, cx| v.filter_text("Commit number 1", cx));
    view.update(cx, |v, cx| v.filter_text("Commit number 2", cx));
    settle(&view, cx);
    view.read_with(cx, |v, _| {
        assert!(!v.state().commits.is_empty());
        assert!(v.state().commits.iter().all(|c| c.subject.contains("Commit number 2")));
    });
}

#[gpui::test]
fn enter_opens_the_full_diff_and_escape_leaves_it(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 60);
    assert!(!view.read_with(cx, |v, _| v.diff_full()));
    press(&view, cx, "enter");
    assert!(view.read_with(cx, |v, _| v.diff_full()));
    assert!(view.read_with(cx, |v, _| v.file_diff().path.is_some()));
    press(&view, cx, "escape");
    assert!(!view.read_with(cx, |v, _| v.diff_full()));
}

#[gpui::test]
fn file_keys_step_through_the_files_of_a_commit(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 60);
    let first = view.read_with(cx, |v, _| v.file_diff().path.clone());
    assert!(first.is_some());
    press(&view, cx, "]");
    let second = view.read_with(cx, |v, _| v.file_diff().path.clone());
    assert!(second.is_some() && second != first);
    press(&view, cx, "[");
    assert_eq!(view.read_with(cx, |v, _| v.file_diff().path.clone()), first);
}

#[gpui::test]
fn a_bad_regex_keeps_the_refs_and_shows_a_page_error(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 60);
    view.update(cx, |v, cx| v.toggle_regex(cx));
    view.update(cx, |v, cx| v.filter_text("(", cx));
    settle(&view, cx);
    view.read_with(cx, |v, _| {
        assert!(v.state().page_error.is_some());
        assert!(v.state().refs.is_some());
        assert!(v.state().commits.is_empty());
    });
}

#[gpui::test]
fn a_hidden_pane_runs_no_git_until_it_is_drawn_again(cx: &mut TestAppContext) {
    globals(cx);
    let r = rig(60);
    let deps = r.deps.clone();
    let view = cx.new(|cx| LogView::new("/r/app".into(), deps, cx));
    cx.run_until_parked();
    let base = r.refs.load(Ordering::SeqCst);
    assert!(base >= 1);
    r.watcher.fire();
    cx.run_until_parked();
    assert_eq!(r.refs.load(Ordering::SeqCst), base);
    assert!(view.read_with(cx, |v, _| v.pending_refresh()));
}

#[gpui::test]
fn a_shown_pane_refreshes_when_the_repo_changes(cx: &mut TestAppContext) {
    let (view, r, cx) = mount(cx, 60);
    let base = r.refs.load(Ordering::SeqCst);
    r.watcher.fire();
    settle(&view, cx);
    assert_eq!(r.refs.load(Ordering::SeqCst), base + 1);
    assert_eq!(view.read_with(cx, |v, _| v.refresh_count()), 1);
}

#[gpui::test]
fn a_chip_menu_closes_on_the_second_press(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 60);
    for menu in [Menu::Branch, Menu::User] {
        view.update(cx, |v, cx| v.toggle_menu(menu.clone(), cx));
        assert_eq!(view.read_with(cx, |v, _| v.menu().cloned()), Some(menu.clone()));
        view.update(cx, |v, cx| v.toggle_menu(menu.clone(), cx));
        assert_eq!(view.read_with(cx, |v, _| v.menu().cloned()), None);
    }
    view.update(cx, |v, cx| v.toggle_menu(Menu::Branch, cx));
    press(&view, cx, "escape");
    assert_eq!(view.read_with(cx, |v, _| v.menu().cloned()), None);
}

#[gpui::test]
fn custom_dates_report_a_bad_value_at_the_field_and_skip_the_query(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 60);
    view.update(cx, |v, cx| v.set_date("custom", cx));
    settle(&view, cx);
    view.update(cx, |v, cx| v.set_day("from", "2026-13-01", cx));
    settle(&view, cx);
    assert!(view.read_with(cx, |v, cx| v.day_invalid(true, cx)));
    assert_eq!(view.read_with(cx, |v, _| v.state().filters.from.clone()), "");
    view.update(cx, |v, cx| v.set_day("from", "2026-12-01", cx));
    settle(&view, cx);
    assert!(!view.read_with(cx, |v, cx| v.day_invalid(true, cx)));
    view.read_with(cx, |v, _| {
        assert_eq!(v.state().filters.from, "2026-12-01");
        assert_eq!(v.state().filters.date, DatePreset::Custom);
    });
}

#[gpui::test]
fn the_split_and_side_width_are_clamped_and_remembered(cx: &mut TestAppContext) {
    let (view, _, cx) = mount(cx, 60);
    view.update(cx, |v, cx| v.set_split(0.95, cx));
    assert_eq!(cx.update(|_, cx| prefs_store::get(cx).log_split), Some(0.8));
    view.update(cx, |v, cx| v.set_split(0.05, cx));
    assert_eq!(cx.update(|_, cx| prefs_store::get(cx).log_split), Some(0.2));
    view.update(cx, |v, cx| v.set_side_width(Some(5000.0), cx));
    assert_eq!(cx.update(|_, cx| prefs_store::get(cx).log_side.width), Some(720.0));
    view.update(cx, |v, cx| v.set_side_width(Some(10.0), cx));
    assert_eq!(cx.update(|_, cx| prefs_store::get(cx).log_side.width), Some(200.0));
    view.update(cx, |v, cx| v.reset_split(cx));
    assert_eq!(cx.update(|_, cx| prefs_store::get(cx).log_split), None);
}

fn root(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view({
        let vm = vm.clone();
        move |window, cx| Root::new(vm, services, window, cx)
    });
    vcx.run_until_parked();
    (root, vcx)
}

fn active_kind(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<TabKind> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().active_tab().map(|t| t.kind.clone()))
}

#[gpui::test]
fn the_palette_command_opens_a_log_tab(cx: &mut TestAppContext) {
    let (root, cx) = root(cx);
    root.update_in(cx, |r, window, cx| r.run(Command::GitLog, window, cx));
    cx.run_until_parked();
    assert!(matches!(active_kind(&root, cx), Some(TabKind::Tool(ToolTab::Log { .. }))));
}

#[gpui::test]
fn the_launcher_log_row_opens_a_log_tab_for_its_project(cx: &mut TestAppContext) {
    let (root, cx) = root(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = root.read_with(cx, |r, _| r.launcher().cloned().expect("launcher"));
    view.update(cx, |_, cx| cx.emit(LaunchEvent::Quick(QuickAction::Log { repo: "/w/app".into() })));
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.launcher().is_none()));
    assert_eq!(active_kind(&root, cx), Some(TabKind::Tool(ToolTab::Log { repo: "/w/app".into() })));
}
