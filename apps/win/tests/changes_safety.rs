use super::git_support;

use git_support::{Repo, mount};
use gpui::TestAppContext;
use orrery_win::features::changes::model::Note;
use orrery_win::vm::git::{GitChangeKind, GitDiffSide, GitError, GitFileChange, GitSource, GitWorktree};
use orrery_win::vm::git_flow::{CONFLICTS, CancelFlag, CommitReq, IndexStamp};
use orrery_win::vm::git_process::ProcessGitSource;
use std::sync::Arc;

const ODD: &str = "[ab].txt";

#[test]
fn bracket_names_never_match_other_files() {
    let r = Repo::new("glob");
    for f in [ODD, "a.txt", "b.txt"] {
        r.write(f, "one\n");
    }
    r.save("base");
    for f in [ODD, "a.txt", "b.txt"] {
        r.write(f, "two\n");
    }
    let (git, repo) = (ProcessGitSource::default(), r.path());
    git.stage(&repo, &[ODD.into()]).expect("stage");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), ODD);
    r.git(&["add", "-A"]);
    git.unstage(&repo, &[ODD.into()]).expect("unstage");
    assert_eq!(r.git(&["diff", "--name-only"]), ODD);
    r.git(&["reset", "-q"]);
    let change = GitFileChange::new(ODD, GitChangeKind::Modified, false);
    assert!(!git.diff_side(&repo, &change, GitDiffSide::Unstaged).expect("diff").contains("a/a.txt"));
    let seen = git.file_guard(&repo, &change).expect("guard");
    git.discard(&repo, &change, seen).expect("discard");
    assert_eq!((r.read(ODD), r.read("a.txt"), r.read("b.txt")), ("one\n".into(), "two\n".into(), "two\n".into()));
}

#[cfg(feature = "host")]
#[test]
fn discarding_an_untracked_bracket_file_keeps_its_neighbours() {
    let r = Repo::new("trash");
    r.write("base", "x\n");
    r.save("base");
    for f in [ODD, "a.txt", "b.txt"] {
        r.write(f, "new\n");
    }
    let (git, repo) = (ProcessGitSource::default(), r.path());
    let change = GitFileChange::new(ODD, GitChangeKind::Untracked, false);
    let seen = git.file_guard(&repo, &change).expect("guard");
    git.discard(&repo, &change, seen).expect("discard");
    assert!(!r.dir.join(ODD).exists());
    assert!(r.dir.join("a.txt").exists() && r.dir.join("b.txt").exists());
}

struct NoStagedDiff(ProcessGitSource);

impl GitSource for NoStagedDiff {
    fn status(&self, repo: &str) -> Result<Vec<GitFileChange>, GitError> {
        self.0.status(repo)
    }

    fn diff(&self, repo: &str, change: &GitFileChange) -> Result<String, GitError> {
        self.0.diff(repo, change)
    }

    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError> {
        self.0.worktrees(repo)
    }

    fn diff_side(&self, _: &str, _: &GitFileChange, _: GitDiffSide) -> Result<String, GitError> {
        Err(GitError::TimedOut)
    }

    fn stamp(&self, repo: &str) -> Result<IndexStamp, GitError> {
        self.0.stamp(repo)
    }

    fn commit(&self, repo: &str, req: &CommitReq, cancel: &CancelFlag) -> Result<String, GitError> {
        self.0.commit(repo, req, cancel)
    }
}

#[gpui::test]
fn a_failed_secret_scan_stops_the_commit_and_keeps_the_draft(cx: &mut TestAppContext) {
    let r = Repo::new("scan");
    r.write("a.txt", "one\n");
    r.save("base");
    r.write("a.txt", "two\n");
    r.git(&["add", "-A"]);
    let before = r.head();
    let (view, cx) = mount(cx, &r, Arc::new(NoStagedDiff(ProcessGitSource::default())));
    view.update(cx, |v, cx| {
        v.set_commit_message("Change a", cx);
        v.commit(cx);
    });
    cx.run_until_parked();
    assert_eq!(r.head(), before);
    view.read_with(cx, |v, cx| {
        assert_eq!(v.state().note, Some(Note::Key("changes.err.scan")));
        assert!(!v.state().busy && !v.state().flow.committing);
        assert_eq!(v.commit_message(cx), "Change a");
    });
}

#[gpui::test]
fn stage_all_and_toggle_leave_conflicts_alone(cx: &mut TestAppContext) {
    let r = Repo::conflict("stage", "\n");
    r.write("other.txt", "two\n");
    let unmerged = r.git(&["ls-files", "-u"]);
    assert!(!unmerged.is_empty());
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    view.update(cx, |v, cx| v.stage_all(true, cx));
    cx.run_until_parked();
    assert_eq!(r.git(&["ls-files", "-u"]), unmerged);
    assert!(r.git(&["diff", "--cached", "--name-only"]).contains("other.txt"));
    view.update(cx, |v, cx| v.stage_all(false, cx));
    cx.run_until_parked();
    assert_eq!(r.git(&["ls-files", "-u"]), unmerged);
    view.update(cx, |v, cx| v.toggle_stage("a.txt", cx));
    cx.run_until_parked();
    assert_eq!(r.git(&["ls-files", "-u"]), unmerged);
    view.read_with(cx, |v, _| assert_eq!(v.state().note, Some(Note::Key(CONFLICTS))));
}
