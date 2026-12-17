use core_vm::diff::{DiffLayout, DiffWhitespace, read_diff_opts};
use gpui::{AppContext as _, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::model::{Confirm, Note};
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::ui::kit::{DiffItem, DiffSel, TextPos};
use orrery_win::vm::git::{GitChangeKind, GitDiffSide, GitError, GitFileChange, GitPatchAction, GitSource, GitWorktree};
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::{self, PrefsStore};
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

const ROWS: &str = "apps/win/src/features/rail/rows.rs";
const TEXT_A: &str = "diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,3 +1,3 @@\n keep\n-old\n+new\n tail\n";
const TEXT_B: &str = "diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,3 +1,3 @@\n keep\n-old\n+newer\n tail\n";

struct Flip {
    text: Mutex<String>,
    seen: Mutex<Vec<DiffWhitespace>>,
}

impl Flip {
    fn new(text: &str) -> Arc<Flip> {
        Arc::new(Flip { text: Mutex::new(text.to_owned()), seen: Mutex::new(Vec::new()) })
    }

    fn set(&self, text: &str) {
        if let Ok(mut t) = self.text.lock() {
            *t = text.to_owned();
        }
    }

    fn calls(&self) -> Vec<DiffWhitespace> {
        self.seen.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

impl GitSource for Flip {
    fn status(&self, _: &str) -> Result<Vec<GitFileChange>, GitError> {
        Ok(vec![GitFileChange::new("f.txt", GitChangeKind::Modified, false)])
    }

    fn diff(&self, _: &str, _: &GitFileChange) -> Result<String, GitError> {
        Ok(self.text.lock().map(|t| t.clone()).unwrap_or_default())
    }

    fn diff_side_ws(&self, repo: &str, change: &GitFileChange, _: GitDiffSide, ws: DiffWhitespace) -> Result<String, GitError> {
        if let Ok(mut s) = self.seen.lock() {
            s.push(ws);
        }
        self.diff(repo, change)
    }

    fn worktrees(&self, _: &str) -> Result<Vec<GitWorktree>, GitError> {
        Ok(Vec::new())
    }
}

fn deps(git: Arc<dyn GitSource>) -> ChangesDeps {
    ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) }
}

fn mount(cx: &mut TestAppContext, git: Arc<dyn GitSource>) -> (gpui::Entity<ChangesView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
    });
    let d = deps(git);
    let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), d, cx));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn layout_switch_builds_split_keeps_file_and_block_and_is_remembered(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx, Arc::new(SampleGitSource::default()));
    view.update(cx, |v, cx| v.select(ROWS, false, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.step_block(1, cx));
    let before = view.read_with(cx, |v, _| (v.state().selected.clone(), v.state().current));
    assert!(view.read_with(cx, |v, _| v.state().diff.split.frags.is_empty()));
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Split, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| (v.state().selected.clone(), v.state().current)), before);
    assert_eq!(view.read_with(cx, |v, _| v.state().diff.split.frags.len()), 2);
    assert!(view.read_with(cx, |v, _| v.state().diff.split.left.len() > 2));
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Inline, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| (v.state().selected.clone(), v.state().current)), before);
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Split, cx));
    cx.run_until_parked();
    let saved = view.read_with(cx, |_, app| prefs_store::try_get(app).and_then(|p| p.diff_opts.clone()));
    assert_eq!(read_diff_opts(saved.as_deref(), None).layout, DiffLayout::Split);
    let again = cx.new(|cx| ChangesView::new("/r/orrery".into(), deps(Arc::new(SampleGitSource::default())), cx));
    assert_eq!(again.read_with(cx, |v, _| v.opts().layout), DiffLayout::Split);
}

#[gpui::test]
fn whitespace_option_refetches_only_for_git_flags_and_locks_writes(cx: &mut TestAppContext) {
    let git = Flip::new(TEXT_A);
    let (view, cx) = mount(cx, git.clone());
    assert_eq!(git.calls(), [DiffWhitespace::None]);
    assert!(view.read_with(cx, |v, _| v.state().can_revert_blocks()));
    let set = |cx: &mut VisualTestContext, w: DiffWhitespace| {
        view.update(cx, |v, cx| {
            let o = v.opts();
            v.set_opts(core_vm::diff::DiffOpts { whitespace: w, ..o }, cx)
        });
        cx.run_until_parked();
    };
    set(cx, DiffWhitespace::Imports);
    assert_eq!(git.calls().len(), 1);
    assert!(view.read_with(cx, |v, _| !v.state().can_revert_blocks() && v.state().locked()));
    set(cx, DiffWhitespace::All);
    assert_eq!(git.calls(), [DiffWhitespace::None, DiffWhitespace::All]);
    view.update(cx, |v, cx| v.request_revert(0, cx));
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_none()));
    set(cx, DiffWhitespace::None);
    assert!(view.read_with(cx, |v, _| v.state().can_revert_blocks()));
}

fn first_row(cx: &mut VisualTestContext, view: &gpui::Entity<ChangesView>) -> usize {
    view.read_with(cx, |v, _| v.state().diff.inline.items.iter().position(|i| matches!(i, DiffItem::Row(_))).expect("row"))
}

#[gpui::test]
fn watcher_reload_keeps_the_text_selection_while_the_diff_is_identical(cx: &mut TestAppContext) {
    let git = Flip::new(TEXT_A);
    let (view, cx) = mount(cx, git.clone());
    let item = first_row(cx, &view);
    let sel = DiffSel { anchor: TextPos { item, col: 0 }, head: TextPos { item, col: 2 } };
    view.update(cx, |v, cx| v.set_text_selection(Some(sel), cx));
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.text_selection() == Some(sel)));
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.text_selection() == Some(sel)));
}

#[gpui::test]
fn reload_with_a_different_diff_drops_the_text_selection(cx: &mut TestAppContext) {
    let git = Flip::new(TEXT_A);
    let (view, cx) = mount(cx, git.clone());
    let item = first_row(cx, &view);
    let sel = DiffSel { anchor: TextPos { item, col: 0 }, head: TextPos { item, col: 2 } };
    view.update(cx, |v, cx| v.set_text_selection(Some(sel), cx));
    git.set(TEXT_B);
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
}

fn with_ws(ws: DiffWhitespace) -> core_vm::diff::DiffOpts {
    core_vm::diff::DiffOpts { whitespace: ws, ..read_diff_opts(None, None) }
}

#[gpui::test]
fn writes_stay_locked_until_the_plain_diff_replaces_the_whitespace_one(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx, Flip::new(TEXT_A));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.set_opts(with_ws(DiffWhitespace::All), cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        v.set_opts(with_ws(DiffWhitespace::None), cx);
        assert!(v.state().locked() && !v.state().can_revert_blocks());
        v.request_revert(0, cx);
        assert_eq!(v.state().confirm, None);
    });
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.state().can_revert_blocks()));
}

#[gpui::test]
fn a_layout_change_during_a_whitespace_fetch_does_not_relabel_the_old_text(cx: &mut TestAppContext) {
    let git = Flip::new(TEXT_A);
    let (view, cx) = mount(cx, git.clone());
    cx.run_until_parked();
    git.set(TEXT_B);
    view.update(cx, |v, cx| {
        v.set_opts(with_ws(DiffWhitespace::All), cx);
        v.set_layout(DiffLayout::Split, cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert_eq!(&*v.state().diff.text, TEXT_B);
        assert_eq!(v.state().diff.opts().whitespace, DiffWhitespace::All);
    });
    assert_eq!(git.calls().last(), Some(&DiffWhitespace::All));
}

#[gpui::test]
fn discarding_a_hunk_that_changed_under_the_dialog_writes_nothing(cx: &mut TestAppContext) {
    let git = Flip::new(TEXT_A);
    let (view, cx) = mount(cx, git.clone());
    cx.run_until_parked();
    view.update(cx, |v, cx| v.hunk_action(0, GitPatchAction::Discard, cx));
    view.read_with(cx, |v, _| assert!(matches!(v.state().confirm, Some(Confirm::DiscardHunk { hunk: 0, .. }))));
    git.set(TEXT_B);
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.confirm_pending(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert!(!v.state().busy);
        assert_eq!(v.state().note, Some(Note::Key("changes.err.moved")));
    });
}
