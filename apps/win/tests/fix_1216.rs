use super::git_support;

use git_support::Repo;
use orrery_win::vm::watch::{FsWatcher, RepoWatcher, WatchHandle};
use std::time::{Duration, Instant};

const SEL_ALL: &str = if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" };

fn drain(h: &WatchHandle) {
    while h.ticks.try_recv().is_ok() {}
}

fn ticked(h: &WatchHandle, within: Duration) -> bool {
    let end = Instant::now() + within;
    while Instant::now() < end {
        if h.ticks.try_recv().is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn quiet(h: &WatchHandle) {
    std::thread::sleep(Duration::from_millis(3000));
    drain(h);
}

#[test]
fn the_watcher_ticks_for_every_external_git_change() {
    let repo = Repo::conflict("fix16-watch", "\n");
    repo.git(&["merge", "--abort"]);
    repo.write("seed.txt", "1\n");
    repo.save("seed");
    let h = FsWatcher.watch(&repo.path()).expect("watch");
    quiet(&h);

    repo.write("watch1.txt", "new\n");
    assert!(ticked(&h, Duration::from_secs(6)), "new untracked file");
    quiet(&h);

    repo.git(&["add", "watch1.txt"]);
    assert!(ticked(&h, Duration::from_secs(6)), "git add of a new file");
    quiet(&h);

    repo.write("seed.txt", "2\n");
    assert!(ticked(&h, Duration::from_secs(6)), "edit of a tracked file");
    quiet(&h);

    repo.save("w");
    repo.git(&["branch", "other", "HEAD~3"]);
    repo.git(&["checkout", "-q", "other"]);
    repo.write("a.txt", "side change\n");
    repo.save("x");
    repo.git(&["checkout", "-q", "main"]);
    repo.write("a.txt", "main change\n");
    repo.save("y");
    quiet(&h);
    let (ok, _) = repo.run(&["merge", "other"]);
    assert!(!ok, "merge conflicts");
    assert!(ticked(&h, Duration::from_secs(6)), "merge into conflict");
}

mod view {
    use super::*;
    use gpui::{Entity, TestAppContext, VisualTestContext};
    use orrery_win::boot::args::StartOpts;
    use orrery_win::features::changes::{ChangesDeps, ChangesView};
    use orrery_win::ui::kit::TextInput;
    use orrery_win::vm::git::GitDiffSide;
    use orrery_win::vm::git_process::ProcessGitSource;
    use orrery_win::vm::notes::MemoryNoteStore;
    use orrery_win::vm::pane_input::DevPaneInput;
    use orrery_win::window::main_win::install_globals;
    use std::rc::Rc;
    use std::sync::Arc;

    fn mount_with<'a>(cx: &'a mut TestAppContext, repo: &Repo, watcher: Arc<dyn RepoWatcher>) -> (Entity<ChangesView>, &'a mut VisualTestContext) {
        cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
        let deps = ChangesDeps { git: Arc::new(ProcessGitSource::default()), watcher, input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
        let path = repo.path();
        let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new(path, deps, cx));
        vcx.run_until_parked();
        (view, vcx)
    }

    fn pump(cx: &mut VisualTestContext, ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            cx.run_until_parked();
            std::thread::sleep(Duration::from_millis(30));
        }
        cx.run_until_parked();
    }

    fn paths(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> Vec<String> {
        view.read_with(cx, |v, _| v.state().files.iter().map(|f| f.path.clone()).collect())
    }

    #[gpui::test]
    fn an_external_git_change_reloads_the_open_view(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let repo = Repo::new("fix16-view");
        repo.write("a.txt", "1\n");
        repo.save("base");
        repo.write("a.txt", "2\n");
        let (view, cx) = mount_with(cx, &repo, Arc::new(FsWatcher));
        pump(cx, 1500);
        assert_eq!(paths(&view, cx), ["a.txt"]);
        let first = view.read_with(cx, |v, _| v.refresh_count());

        repo.write("watch1.txt", "new\n");
        pump(cx, 5000);
        assert_eq!(paths(&view, cx), ["a.txt", "watch1.txt"], "new untracked file");
        assert!(view.read_with(cx, |v, _| v.refresh_count()) > first);

        repo.git(&["add", "watch1.txt"]);
        pump(cx, 5000);
        let staged = view.read_with(cx, |v, _| v.state().files.iter().find(|f| f.path == "watch1.txt").map(|f| f.staged));
        assert_eq!(staged, Some(true), "git add");
    }

    #[gpui::test]
    fn the_staged_tab_of_a_file_without_staged_changes_says_so(cx: &mut TestAppContext) {
        let repo = Repo::new("fix16-staged");
        repo.write("a.txt", "1\n");
        repo.save("base");
        repo.write("a.txt", "2\n");
        let (view, cx) = mount_with(cx, &repo, Arc::new(orrery_win::vm::watch::ManualWatcher::default()));
        view.update(cx, |v, cx| v.select("a.txt", true, cx));
        cx.run_until_parked();
        pump(cx, 300);
        view.update(cx, |v, cx| v.set_side(GitDiffSide::Staged, cx));
        pump(cx, 600);
        for _ in 0..3 {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(400));
            cx.run_until_parked();
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
        let (side, rows, loading) = view.read_with(cx, |v, _| (v.state().side, v.state().diff.rows.len(), v.state().diff_loading));
        assert_eq!((side, rows, loading), (GitDiffSide::Staged, 0, false));
        let keys = view.read_with(cx, |v, _| v.empty_keys());
        assert_eq!(keys, ("changes.noStaged.title", "changes.noStaged.body"));
    }

    #[gpui::test]
    fn ctrl_a_selects_the_whole_line_and_typing_replaces_it(cx: &mut TestAppContext) {
        cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
        let (input, cx) = cx.add_window_view(|window, cx| {
            let i = TextInput::new("name".into(), None, cx);
            window.focus(&gpui::Focusable::focus_handle(&i, cx), cx);
            i
        });
        cx.run_until_parked();
        cx.simulate_input("feature/one");
        assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "feature/one");
        cx.simulate_keystrokes(super::SEL_ALL);
        cx.simulate_input("x");
        assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "x");
        cx.simulate_keystrokes(&format!("{} backspace", super::SEL_ALL));
        assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "");
        cx.simulate_input("ab");
        cx.simulate_keystrokes(&format!("{} left", super::SEL_ALL));
        cx.simulate_input("z");
        assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "zab");
    }
}

mod harness {
    use gpui::TestAppContext;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    #[gpui::test]
    fn a_foreground_task_wakes_on_a_message_from_another_thread(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let (tx, rx) = async_channel::bounded::<()>(1);
        let got = Arc::new(AtomicBool::new(false));
        let flag = got.clone();
        cx.update(|cx| {
            cx.spawn(async move |_| {
                if rx.recv().await.is_ok() {
                    flag.store(true, Ordering::SeqCst);
                }
            })
            .detach();
        });
        cx.run_until_parked();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            let _ = tx.try_send(());
        });
        for _ in 0..100 {
            cx.run_until_parked();
            if got.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        assert!(got.load(Ordering::SeqCst));
    }
}
