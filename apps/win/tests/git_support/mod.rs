#![allow(dead_code)]
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::vm::git::{GitDiffSide, GitError, GitFileChange, GitSource, GitWorktree};
use orrery_win::vm::git_flow::{CancelFlag, CommitReq, HeadInfo, IndexStamp};
use orrery_win::vm::git_process::ProcessGitSource;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub struct Repo {
    pub dir: PathBuf,
}

impl Repo {
    pub fn new(tag: &str) -> Repo {
        let dir = std::env::temp_dir().join(format!("orrery-win-git8-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let r = Repo { dir };
        r.git(&["init", "-q", "-b", "main"]);
        for (k, v) in [("user.email", "t@example.com"), ("user.name", "t"), ("commit.gpgsign", "false"), ("core.autocrlf", "false"), ("core.hooksPath", ".git/hooks")] {
            r.git(&["config", k, v]);
        }
        r
    }

    pub fn path(&self) -> String {
        self.dir.to_string_lossy().into_owned()
    }

    pub fn run(&self, args: &[&str]) -> (bool, String) {
        let o = Command::new("git").arg("-C").arg(&self.dir).args(args).env("GIT_EDITOR", "true").output().expect("git");
        (o.status.success(), String::from_utf8_lossy(&o.stdout).trim_end().to_owned())
    }

    pub fn git(&self, args: &[&str]) -> String {
        let (ok, out) = self.run(args);
        assert!(ok, "{args:?}");
        out
    }

    pub fn write(&self, name: &str, text: &str) {
        self.write_bytes(name, text.as_bytes());
    }

    pub fn write_bytes(&self, name: &str, bytes: &[u8]) {
        let path = self.dir.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(path, bytes).expect("write");
    }

    pub fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).expect("read")
    }

    pub fn bytes(&self, name: &str) -> Vec<u8> {
        std::fs::read(self.dir.join(name)).expect("read")
    }

    pub fn hook(&self, name: &str, body: &str) {
        self.write(&format!(".git/hooks/{name}"), &format!("#!/bin/sh\n{body}\n"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(self.dir.join(".git/hooks").join(name), std::fs::Permissions::from_mode(0o755)).expect("mode");
        }
    }

    pub fn save(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }

    pub fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn conflict(tag: &str, eol: &str) -> Repo {
        let body = |mid: &str| ["top", mid, "end", ""].join(eol);
        Repo::conflict_of(tag, &body("base"), &body("mine"), &body("theirs"))
    }

    pub fn conflict_of(tag: &str, base: &str, mine: &str, theirs: &str) -> Repo {
        let r = Repo::new(tag);
        r.write("a.txt", base);
        r.write("other.txt", "one\n");
        r.save("base");
        r.git(&["checkout", "-q", "-b", "side"]);
        r.write("a.txt", theirs);
        r.save("side");
        r.git(&["checkout", "-q", "main"]);
        r.write("a.txt", mine);
        r.save("main");
        assert!(!r.run(&["merge", "side"]).0);
        r
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub fn mount<'a>(cx: &'a mut TestAppContext, repo: &Repo, git: Arc<dyn GitSource>) -> (Entity<ChangesView>, &'a mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let deps = ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
    let path = repo.path();
    let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new(path, deps, cx));
    vcx.run_until_parked();
    (view, vcx)
}

pub fn pick(view: &Entity<ChangesView>, cx: &mut VisualTestContext, path: &str) {
    view.update(cx, |v, cx| v.select(path, true, cx));
    cx.run_until_parked();
}

pub fn confirm(view: &Entity<ChangesView>, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| v.confirm_pending(cx));
    cx.run_until_parked();
}

#[derive(Default)]
pub struct Failing {
    pub git: ProcessGitSource,
    pub status: AtomicBool,
    pub diffs: AtomicUsize,
}

impl GitSource for Failing {
    fn status(&self, repo: &str) -> Result<Vec<GitFileChange>, GitError> {
        if self.status.load(Ordering::SeqCst) { Err(GitError::TimedOut) } else { self.git.status(repo) }
    }

    fn diff(&self, repo: &str, change: &GitFileChange) -> Result<String, GitError> {
        self.git.diff(repo, change)
    }

    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError> {
        self.git.worktrees(repo)
    }

    fn diff_side(&self, repo: &str, change: &GitFileChange, side: GitDiffSide) -> Result<String, GitError> {
        self.diffs.fetch_add(1, Ordering::SeqCst);
        self.git.diff_side(repo, change, side)
    }

    fn stamp(&self, repo: &str) -> Result<IndexStamp, GitError> {
        self.git.stamp(repo)
    }

    fn amend_target(&self, repo: &str) -> Result<Option<HeadInfo>, GitError> {
        self.git.amend_target(repo)
    }

    fn commit(&self, repo: &str, req: &CommitReq, cancel: &CancelFlag) -> Result<String, GitError> {
        self.git.commit(repo, req, cancel)
    }
}
