use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::model::{Confirm, build_diff};
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::ui::kit::DiffItem;
use orrery_win::vm::git::{GitChangeKind, GitError, GitFileChange, GitPatchAction, GitSource, GitWorktree};
use orrery_win::vm::git_sample::{SAMPLE_DIFF, SampleGitSource};
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

const ROWS: &str = "apps/win/src/features/rail/rows.rs";

fn deps(git: Arc<dyn GitSource>) -> ChangesDeps {
    ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) }
}

fn mount(cx: &mut TestAppContext, git: Arc<dyn GitSource>) -> (gpui::Entity<ChangesView>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let d = deps(git);
    let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), d, cx));
    vcx.run_until_parked();
    (view, vcx)
}

struct BigGit(String);

impl GitSource for BigGit {
    fn status(&self, _: &str) -> Result<Vec<GitFileChange>, GitError> {
        Ok(vec![GitFileChange::new("big.txt", GitChangeKind::Modified, false)])
    }

    fn diff(&self, _: &str, _: &GitFileChange) -> Result<String, GitError> {
        Ok(self.0.clone())
    }

    fn worktrees(&self, _: &str) -> Result<Vec<GitWorktree>, GitError> {
        Ok(Vec::new())
    }
}

fn big_text(lines: usize) -> String {
    let mut t = format!("diff --git a/big.txt b/big.txt\n--- a/big.txt\n+++ b/big.txt\n@@ -1,{lines} +1,{lines} @@\n");
    for i in 0..lines {
        if i % 50 == 0 {
            t.push_str(&format!("-old value {i}\n+new value {i}\n"));
        } else {
            t.push_str(&format!(" context line number {i}\n"));
        }
    }
    t
}

#[test]
fn inline_items_map_back_to_comment_rows() {
    let b = build_diff(SAMPLE_DIFF, "rows.rs");
    assert_eq!(b.inline.hunks, 2);
    assert!(matches!(b.inline.items.first(), Some(DiffItem::Gap { hunk: 0 })));
    assert_eq!(b.inline.items.iter().filter(|i| matches!(i, DiffItem::Gap { .. })).count(), 2);
    let rows: Vec<_> = b.inline.rows().collect();
    assert!(!rows.is_empty());
    for r in rows {
        let src = r.src.expect("every code row maps to a diff row");
        assert_eq!(b.rows[src].text.trim_end_matches('\r'), r.text);
        assert_eq!(b.rows[src].new_line, r.new);
    }
    assert!(b.revert_patch(0).is_some_and(|p| p.starts_with("diff --git") && p.contains("@@")));
    assert!(b.revert_patch(99).is_none());
}

#[test]
fn empty_and_header_only_diffs_fall_back_to_rows() {
    let empty = build_diff("", "x.rs");
    assert!(empty.inline.items.is_empty() && empty.list_len() == 0);
    let bin = build_diff("diff --git a/x.bin b/x.bin\nBinary files a/x.bin and b/x.bin differ\n", "x.bin");
    assert!(bin.inline.binary || bin.inline.items.is_empty());
    assert_eq!(bin.list_len(), bin.rows.len());
    assert!(bin.revert_patch(0).is_none());
}

#[test]
fn crlf_diff_keeps_rows_and_items_aligned() {
    let b = build_diff("--- a/c.txt\r\n+++ b/c.txt\r\n@@ -1,2 +1,2 @@\r\n keep\r\n-old\r\n+new\r\n", "c.txt");
    assert!(b.inline.rows().all(|r| !r.text.contains('\r')));
    assert!(b.inline.rows().all(|r| r.src.is_some()));
}

#[gpui::test]
fn blocks_step_focus_and_revert_wait_for_confirm(cx: &mut TestAppContext) {
    let git = Arc::new(SampleGitSource::default());
    let (view, cx) = mount(cx, git.clone());
    view.update(cx, |v, cx| v.select(ROWS, false, cx));
    cx.run_until_parked();
    let blocks = view.read_with(cx, |v, _| v.state().diff.inline.block_count());
    assert_eq!(blocks, 2);
    assert_eq!(view.read_with(cx, |v, _| v.state().current), Some(0));
    view.update(cx, |v, cx| v.step_block(1, cx));
    assert_eq!(view.read_with(cx, |v, _| v.state().current), Some(1));
    view.update(cx, |v, cx| v.step_block(1, cx));
    assert_eq!(view.read_with(cx, |v, _| (v.state().current, v.state().edge)), (Some(1), Some(1)));
    view.update(cx, |v, cx| v.step_block(1, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| (v.state().selected.clone(), v.state().current)), (Some("apps/win/src/features/rail/view.rs".to_owned()), Some(0)));
    view.update(cx, |v, cx| v.step_block(-1, cx));
    view.update(cx, |v, cx| v.step_block(-1, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| (v.state().selected.clone(), v.state().current)), (Some(ROWS.to_owned()), Some(1)));
    assert!(git.log().is_empty());
    view.update(cx, |v, cx| v.request_revert(1, cx));
    assert!(view.read_with(cx, |v, _| matches!(&v.state().confirm, Some(Confirm::RevertBlock { block: 1, preview, .. }) if !preview.is_empty())));
    assert!(git.log().is_empty());
    view.update(cx, |v, cx| v.cancel_pending(cx));
    assert!(git.log().is_empty());
    view.update(cx, |v, cx| v.request_revert(1, cx));
    view.update(cx, |v, cx| v.confirm_pending(cx));
    cx.run_until_parked();
    assert!(git.log().last().is_some_and(|l| l.starts_with("apply Discard")));
    view.update(cx, |v, cx| v.request_revert(77, cx));
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_none()));
}

#[gpui::test]
fn staged_side_has_no_block_revert(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx, Arc::new(SampleGitSource::default()));
    view.update(cx, |v, cx| v.set_side(orrery_win::vm::git::GitDiffSide::Staged, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| !v.state().can_revert_blocks()));
    view.update(cx, |v, cx| v.request_revert(0, cx));
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_none()));
    let _ = GitPatchAction::Discard;
}

#[gpui::test]
fn twenty_thousand_lines_load_fold_expand_and_render(cx: &mut TestAppContext) {
    let text = big_text(20_000);
    let started = Instant::now();
    let built = build_diff(&text, "big.txt");
    let build_ms = started.elapsed().as_millis();
    assert!(built.inline.items.len() > 1_000 && built.inline.items.len() < 20_000 && built.inline.block_count() == 400);
    assert!(built.inline.items.iter().any(|i| matches!(i, DiffItem::Fold { .. })));
    assert!(build_ms < 15_000, "build took {build_ms} ms");
    let (view, cx) = mount(cx, Arc::new(BigGit(text)));
    let started = Instant::now();
    view.update(cx, |v, cx| v.select("big.txt", false, cx));
    cx.run_until_parked();
    assert!(started.elapsed().as_secs() < 30);
    let before = view.read_with(cx, |v, _| v.state().diff.inline.items.len());
    let key = view.read_with(cx, |v, _| {
        v.state().diff.inline.items.iter().find_map(|i| if let DiffItem::Fold { hunk, line, .. } = i { Some(orrery_win::ui::kit::diff_fold_key(*hunk, *line)) } else { None }).expect("fold")
    });
    view.update(cx, |v, cx| v.expand_fold(&key, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.state().diff.inline.items.len() > before));
    view.update(cx, |v, cx| v.step_block(-1, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| (v.state().current, v.state().edge)), (Some(0), Some(-1)));
}

#[gpui::test]
fn expanded_folds_survive_reload_and_reset_on_side_change(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx, Arc::new(BigGit(big_text(2_000))));
    view.update(cx, |v, cx| v.select("big.txt", false, cx));
    cx.run_until_parked();
    let len = |cx: &mut VisualTestContext| view.read_with(cx, |v, _| v.state().diff.inline.items.len());
    let folded = len(cx);
    let key = view.read_with(cx, |v, _| {
        v.state().diff.inline.items.iter().find_map(|i| if let DiffItem::Fold { hunk, line, .. } = i { Some(orrery_win::ui::kit::diff_fold_key(*hunk, *line)) } else { None }).expect("fold")
    });
    view.update(cx, |v, cx| v.expand_fold(&key, cx));
    let opened = len(cx);
    assert!(opened > folded);
    view.update(cx, |v, cx| v.select("big.txt", true, cx));
    cx.run_until_parked();
    assert_eq!(len(cx), opened);
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    assert_eq!(len(cx), opened);
    view.update(cx, |v, cx| v.expand_fold(&key, cx));
    assert_eq!(len(cx), opened);
    view.update(cx, |v, cx| v.set_side(orrery_win::vm::git::GitDiffSide::Staged, cx));
    cx.run_until_parked();
    assert_eq!(len(cx), folded);
}

#[gpui::test]
fn revert_confirm_is_dropped_when_context_changes(cx: &mut TestAppContext) {
    let git = Arc::new(SampleGitSource::default());
    let (view, cx) = mount(cx, git.clone());
    view.update(cx, |v, cx| v.select(ROWS, false, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.request_revert(0, cx));
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_some()));
    view.update(cx, |v, cx| v.set_side(orrery_win::vm::git::GitDiffSide::Staged, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.confirm_pending(cx));
    cx.run_until_parked();
    assert!(git.log().iter().all(|l| !l.starts_with("apply")));
}
