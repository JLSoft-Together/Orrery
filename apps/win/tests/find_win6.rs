use gpui::{AppContext, BackgroundExecutor, Entity, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{FilesView, SearchOpt, Viewer};
use orrery_win::features::quickopen::{QuickEvent, QuickOpenView, QuickPhase};
use orrery_win::ui::kit::Dismiss;
use orrery_win::vm::explorer_find::Phase;
use orrery_win::vm::explorer_tabs::ExplorerTab;
use orrery_win::vm::files::SampleFileSource;
use core_vm::devices::inspect::SearchQuery;
use orrery_win::vm::find::{FileList, FindError, FindSource, SearchHits, UnavailableFindSource, join_rel};
use orrery_win::vm::prefs_store;
use orrery_win::vm::find_sample::SampleFindSource;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::window::main_win::install_globals;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

type Log = Rc<RefCell<Vec<String>>>;

fn quick<'a>(root: Option<&str>, src: Arc<dyn FindSource>, recent: Vec<String>, cx: &'a mut TestAppContext) -> (Entity<QuickOpenView>, Log, &'a mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let root = root.map(str::to_owned);
    let (view, vcx) = cx.add_window_view(|_, cx| QuickOpenView::new(root, src, recent, cx));
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let (a, b) = (log.clone(), log.clone());
    vcx.update(|window, cx| {
        let h = gpui::Focusable::focus_handle(view.read(cx), cx);
        window.focus(&h, cx);
        cx.subscribe(&view, move |_, ev: &QuickEvent, _| {
            let QuickEvent::Open { rel, line, right, .. } = ev;
            a.borrow_mut().push(format!("open:{rel}:{line:?}:{right}"));
        })
        .detach();
        cx.subscribe(&view, move |_, _: &Dismiss, _| b.borrow_mut().push("dismiss".into())).detach();
    });
    vcx.run_until_parked();
    (view, log, vcx)
}

struct Counting {
    inner: SampleFindSource,
    searches: AtomicUsize,
}

impl FindSource for Counting {
    fn files(&self, root: &str) -> Result<FileList, FindError> {
        self.inner.files(root)
    }

    fn search(&self, root: &str, query: &SearchQuery, cancel: Arc<AtomicBool>) -> Result<SearchHits, FindError> {
        self.searches.fetch_add(1, Ordering::SeqCst);
        self.inner.search(root, query, cancel)
    }

    fn is_repo(&self, root: &str) -> bool {
        self.inner.is_repo(root)
    }
}

fn files_view(src: SampleFindSource, cx: &mut TestAppContext) -> (Entity<FilesView>, BackgroundExecutor, &mut VisualTestContext) {
    files_view_with(Arc::new(src), None, cx)
}

fn files_view_with<'a>(src: Arc<dyn FindSource>, pref: Option<&str>, cx: &'a mut TestAppContext) -> (Entity<FilesView>, BackgroundExecutor, &'a mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    if let Some(tab) = pref {
        cx.update(|cx| prefs_store::update(cx, |p| p.explorer_tab = Some(tab.to_owned())));
    }
    let exec = cx.executor();
    let (view, vcx) = cx.add_window_view(|_, cx| {
        let mut v = FilesView::new("/r".into(), Arc::new(SampleFileSource), cx);
        v.set_find_source(src, cx);
        v
    });
    vcx.run_until_parked();
    (view, exec, vcx)
}

#[gpui::test]
fn recent_files_lead_then_name_filters_and_enter_opens_with_the_line(cx: &mut TestAppContext) {
    let (view, log, cx) = quick(Some("/r"), Arc::new(SampleFindSource::default()), vec!["README.md".into()], cx);
    view.read_with(cx, |v, _| {
        assert_eq!(v.phase(), QuickPhase::Ready);
        assert_eq!(v.list().result.hits[0].path, "README.md");
        assert_eq!(v.list().result.recent, 1);
    });
    view.update(cx, |v, cx| v.set_query("main:42", cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert_eq!((v.list().result.hits[0].path.as_str(), v.list().result.line), ("src/main.rs", Some(42)));
    });
    cx.simulate_keystrokes("enter");
    assert_eq!(*log.borrow(), ["open:src/main.rs:Some(42):false", "dismiss"]);
}

#[gpui::test]
fn ctrl_enter_asks_for_the_right_group(cx: &mut TestAppContext) {
    let (view, log, cx) = quick(Some("/r"), Arc::new(SampleFindSource::default()), Vec::new(), cx);
    view.update(cx, |v, cx| v.set_query("lib", cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-enter");
    assert_eq!(log.borrow().first().map(String::as_str), Some("open:src/lib.rs:None:true"));
}

#[gpui::test]
fn escape_clears_the_query_first_then_dismisses(cx: &mut TestAppContext) {
    let (view, log, cx) = quick(Some("/r"), Arc::new(SampleFindSource::default()), Vec::new(), cx);
    view.update(cx, |v, cx| v.set_query("abc", cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.query(), ""));
    assert!(log.borrow().is_empty());
    cx.simulate_keystrokes("escape");
    assert_eq!(*log.borrow(), ["dismiss"]);
}

#[gpui::test]
fn arrows_wrap_and_page_jumps_by_eight(cx: &mut TestAppContext) {
    let (view, _, cx) = quick(Some("/r"), Arc::new(SampleFindSource::default()), Vec::new(), cx);
    let n = view.read_with(cx, |v, _| v.list().len());
    assert_eq!(n, 9);
    cx.simulate_keystrokes("up");
    view.read_with(cx, |v, _| assert_eq!(v.list().selected, n - 1));
    cx.simulate_keystrokes("down");
    view.read_with(cx, |v, _| assert_eq!(v.list().selected, 0));
    cx.simulate_keystrokes("pagedown");
    view.read_with(cx, |v, _| assert_eq!(v.list().selected, 8));
    cx.simulate_keystrokes("pageup");
    view.read_with(cx, |v, _| assert_eq!(v.list().selected, 0));
}

#[gpui::test]
fn vietnamese_names_match_without_losing_characters(cx: &mut TestAppContext) {
    let (view, _, cx) = quick(Some("/r"), Arc::new(SampleFindSource::default()), Vec::new(), cx);
    view.update(cx, |v, cx| v.set_query("\u{111}\u{103}ng", cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        let hit = &v.list().result.hits[0];
        assert_eq!(hit.path, "docs/\u{111}\u{103}ng-nh\u{1ead}p.md");
        assert!(!hit.positions.is_empty());
    });
}

#[gpui::test]
fn missing_root_and_failed_listing_show_their_states_and_enter_is_inert(cx: &mut TestAppContext) {
    let (view, log, cx) = quick(None, Arc::new(SampleFindSource::default()), Vec::new(), cx);
    view.read_with(cx, |v, _| assert_eq!(v.phase(), QuickPhase::NoRoot));
    cx.simulate_keystrokes("enter");
    assert!(log.borrow().is_empty());
    let (view, _, cx) = quick(Some("/r"), Arc::new(UnavailableFindSource), Vec::new(), cx);
    view.read_with(cx, |v, _| assert_eq!(v.phase(), QuickPhase::Failed(FindError::Unavailable)));
}

#[gpui::test]
fn root_toggles_quick_open_from_the_registry_command(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, orrery_win::vm::services::Services::dev(true, false), window, cx));
    cx.run_until_parked();
    root.update_in(cx, |r, window, cx| r.run_cmd("wsQuickOpen", window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("quickopen"));
    root.update_in(cx, |r, window, cx| r.run_cmd("wsQuickOpen", window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
}

#[gpui::test]
fn tabs_follow_the_repo_and_todo_scans_when_opened(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view(SampleFindSource::default(), cx);
    view.read_with(cx, |v, _| assert_eq!((v.repo(), v.tab()), (Some(true), ExplorerTab::Files)));
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Todo, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        let t = v.todo_model();
        assert_eq!((t.phase, t.items.len(), t.count_of("TODO"), t.count_of("FIXME")), (Phase::Done, 6, 3, 1));
    });
    view.update(cx, |v, cx| v.pick_todo_tag(Some("TODO"), cx));
    view.read_with(cx, |v, _| assert_eq!(v.todo_model().summary(), (3, 3)));
}

#[gpui::test]
fn outside_a_repo_search_and_todo_stay_disabled(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view(SampleFindSource::plain(), cx);
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Search, cx));
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Todo, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.repo(), v.tab()), (Some(false), ExplorerTab::Files)));
}

#[gpui::test]
fn search_waits_for_the_debounce_and_only_the_last_query_lands(cx: &mut TestAppContext) {
    let (view, exec, cx) = files_view(SampleFindSource::default(), cx);
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Search, cx));
    view.update(cx, |v, cx| v.set_search("tod", cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.set_search("todo", cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.search_model().phase, Phase::Busy));
    exec.advance_clock(Duration::from_millis(300));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        let s = v.search_model();
        assert_eq!((s.phase, s.summary(), s.rows.len()), (Phase::Done, (3, 3), 6));
        assert_eq!(s.searched.as_ref().map(|q| q.q.as_str()), Some("todo"));
    });
    view.update(cx, |v, cx| v.set_search("", cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.search_model().phase, v.search_model().rows.len()), (Phase::Idle, 0)));
}

#[gpui::test]
fn a_bad_regex_reports_the_error_without_results(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view(SampleFindSource::default(), cx);
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Search, cx));
    view.update(cx, |v, cx| v.set_search("(", cx));
    view.update(cx, |v, cx| v.toggle_opt(SearchOpt::Regex, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.search_model().phase, v.search_model().matches.len()), (Phase::Failed(FindError::BadQuery), 0)));
}

#[gpui::test]
fn clicking_a_hit_opens_the_file_at_the_line_under_the_root(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view(SampleFindSource::default(), cx);
    view.update(cx, |v, cx| v.open_hit("src/main.rs", 2.0, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert_eq!(v.open_path(), Some(join_rel("/r", "src/main.rs").as_str()));
        assert_eq!((v.viewer().clone(), v.target_line()), (Viewer::Text, Some(1)));
    });
}

#[gpui::test]
fn two_thousand_hits_stay_one_flat_list_and_report_the_cut(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view(SampleFindSource::flood(3000), cx);
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Search, cx));
    view.update(cx, |v, cx| v.set_search("needle", cx));
    view.update(cx, |v, cx| v.run_search(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        let s = v.search_model();
        assert_eq!((s.matches.len(), s.truncated, s.rows.len()), (2000, true, 2001));
    });
    view.update(cx, |v, cx| v.toggle_hit_file("src/flood.rs", cx));
    view.read_with(cx, |v, _| assert_eq!(v.search_model().rows.len(), 1));
}

#[gpui::test]
fn a_forced_tab_change_outside_a_repo_keeps_the_saved_tab_preference(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view_with(Arc::new(SampleFindSource::plain()), Some("todo"), cx);
    view.read_with(cx, |v, _| assert_eq!(v.tab(), ExplorerTab::Files));
    let saved = cx.update(|_, cx| prefs_store::try_get(cx).and_then(|p| p.explorer_tab.clone()));
    assert_eq!(saved.as_deref(), Some("todo"));
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Files, cx));
    let saved = cx.update(|_, cx| prefs_store::try_get(cx).and_then(|p| p.explorer_tab.clone()));
    assert_eq!(saved.as_deref(), Some("files"));
}

#[gpui::test]
fn reopening_the_todo_tab_scans_again(cx: &mut TestAppContext) {
    let src = Arc::new(Counting { inner: SampleFindSource::default(), searches: AtomicUsize::new(0) });
    let (view, _, cx) = files_view_with(src.clone(), None, cx);
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Todo, cx));
    cx.run_until_parked();
    assert_eq!(src.searches.load(Ordering::SeqCst), 1);
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Todo, cx));
    cx.run_until_parked();
    assert_eq!(src.searches.load(Ordering::SeqCst), 1);
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Files, cx));
    view.update(cx, |v, cx| v.set_tab(ExplorerTab::Todo, cx));
    cx.run_until_parked();
    assert_eq!(src.searches.load(Ordering::SeqCst), 2);
}

#[gpui::test]
fn the_last_of_two_quick_reveals_wins(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view(SampleFindSource::default(), cx);
    view.update(cx, |v, cx| {
        v.reveal(&join_rel("/r", "src/main.rs"), Some(1), cx);
        v.reveal(&join_rel("/r", "src/lib.rs"), Some(1), cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.open_path(), Some(join_rel("/r", "src/lib.rs").as_str())));
}

#[gpui::test]
fn fast_typing_in_quick_open_keeps_only_the_last_result(cx: &mut TestAppContext) {
    let (view, _, cx) = quick(Some("/r"), Arc::new(SampleFindSource::default()), Vec::new(), cx);
    view.update(cx, |v, cx| {
        v.set_query("a", cx);
        v.set_query("ma", cx);
        v.set_query("lib", cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.list().result.hits[0].path, "src/lib.rs"));
}

#[gpui::test]
fn opening_a_hit_keeps_the_target_line_even_with_an_active_in_file_find(cx: &mut TestAppContext) {
    let (view, _, cx) = files_view(SampleFindSource::default(), cx);
    view.update(cx, |v, cx| v.set_query("fold", cx));
    view.update(cx, |v, cx| v.open_hit("src/main.rs", 120.0, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.target_line(), v.matches().matches.is_empty()), (Some(119), false)));
}
