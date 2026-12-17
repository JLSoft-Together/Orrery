#![allow(dead_code)]
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::vm::git::GitSource;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;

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
        (o.status.success(), String::from_utf8_lossy(&o.stdout).trim().to_owned())
    }

    pub fn git(&self, args: &[&str]) -> String {
        let (ok, out) = self.run(args);
        assert!(ok, "{args:?}");
        out
    }

    pub fn write(&self, name: &str, text: &str) {
        std::fs::write(self.dir.join(name), text).expect("write");
    }

    pub fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).expect("read")
    }

    pub fn save(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }

    pub fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn conflict(tag: &str, eol: &str) -> Repo {
        let r = Repo::new(tag);
        let body = |mid: &str| ["top", mid, "end", ""].join(eol);
        r.write("a.txt", &body("base"));
        r.write("other.txt", "one\n");
        r.save("base");
        r.git(&["checkout", "-q", "-b", "side"]);
        r.write("a.txt", &body("theirs"));
        r.save("side");
        r.git(&["checkout", "-q", "main"]);
        r.write("a.txt", &body("mine"));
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
