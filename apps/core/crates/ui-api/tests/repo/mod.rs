use core_desk::{Ctx, Desk, DeskEnv, DeskError, DeskIo};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

pub const SECRET: &str = "ghp_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6";

pub fn init_env() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for (k, v) in [
            ("GIT_AUTHOR_DATE", "2024-01-01T00:00:00Z"),
            ("GIT_COMMITTER_DATE", "2024-01-01T00:00:00Z"),
            ("GIT_AUTHOR_NAME", "Tester"),
            ("GIT_AUTHOR_EMAIL", "t@example.com"),
            ("GIT_COMMITTER_NAME", "Tester"),
            ("GIT_COMMITTER_EMAIL", "t@example.com"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_TERMINAL_PROMPT", "0"),
        ] {
            std::env::set_var(k, v);
        }
    });
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").current_dir(dir).args(args).output().expect("git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub struct Repo {
    pub base: PathBuf,
    pub root: PathBuf,
    pub wt: PathBuf,
    pub ids: std::cell::RefCell<Vec<String>>,
    pub tokens: std::cell::RefCell<Vec<String>>,
}

impl Repo {
    pub fn new(name: &str) -> Repo {
        init_env();
        let base = PathBuf::from(core_desk::claude::strip_verbatim(&std::env::temp_dir().canonicalize().unwrap())).join(format!("ui-api-git-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (root, wt, origin) = (base.join("main"), base.join("wt"), base.join("origin.git"));
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "core.autocrlf", "false"]);
        std::fs::write(root.join("a.txt"), "one\ntwo\n").unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "first"]);
        git(&base, &["init", "-q", "--bare", "-b", "main", origin.to_str().unwrap()]);
        git(&root, &["remote", "add", "origin", origin.to_str().unwrap()]);
        git(&root, &["push", "-q", "-u", "origin", "main"]);
        git(&root, &["worktree", "add", "-q", "-b", "feature", wt.to_str().unwrap()]);
        std::fs::write(wt.join("f.txt"), "feature\n").unwrap();
        std::fs::write(wt.join("a.txt"), "one\ntwo\nthree\n").unwrap();
        git(&wt, &["add", "-A"]);
        git(&wt, &["commit", "-q", "-m", "feature work"]);
        std::fs::write(root.join("a.txt"), "one\ntwo\nlocal\n").unwrap();
        std::fs::write(root.join("u.txt"), "untracked\n").unwrap();
        Repo { base, root, wt, ids: Default::default(), tokens: Default::default() }
    }

    pub fn r(&self) -> String {
        self.root.to_string_lossy().to_string()
    }

    pub fn w(&self) -> String {
        self.wt.to_string_lossy().to_string()
    }

    pub fn head(&self) -> String {
        git(&self.root, &["rev-parse", "HEAD"])
    }

    pub fn id(&self, i: usize) -> String {
        self.ids.borrow().get(i).cloned().unwrap_or_default()
    }

    pub fn token(&self, i: usize) -> String {
        self.tokens.borrow().get(i).cloned().unwrap_or_default()
    }

    pub fn write(&self, rel: &str, text: &str) {
        std::fs::write(self.root.join(rel), text).unwrap();
    }
}

pub struct Io {
    pub base: PathBuf,
    pub confirm: bool,
    pub github: bool,
}

impl DeskIo for Io {
    fn emit(&self, _: &str, _: Value) {}
    fn host(&self, _: u64, method: &str, params: Value) -> Result<Value, DeskError> {
        let inside = |v: &Value| v.as_str().filter(|s| Path::new(s).starts_with(&self.base)).map(|s| json!(s)).unwrap_or(Value::Null);
        Ok(match method {
            "preview.repoOf" => inside(&params["root"]),
            "preview.registerRepo" => inside(&params["dir"]),
            "preview.checkDir" => inside(&params["dir"]),
            "preview.allowed" => match inside(&params["path"]) {
                Value::Null => Value::Null,
                p => json!({"real": p, "roots": [self.base.join("main").to_string_lossy()]}),
            },
            "preview.caps" => json!({"trash": true, "confirmGit": true, "confirmRun": true, "history": true, "github": self.github}),
            "preview.sender" => json!(7),
            "preview.trash" => {
                let ok = params["path"].as_str().map(|p| std::fs::remove_file(p).is_ok()).unwrap_or(false);
                json!(ok)
            }
            "preview.confirm" => json!(self.confirm),
            "github.confirmRemove" => json!(self.confirm),
            _ => Value::Null,
        })
    }
}

pub fn desk(register: impl Fn(&mut Desk, &DeskEnv), data: &Path, typed: impl Fn(&mut Desk, &DeskEnv)) -> Desk {
    let env = DeskEnv { data_dir: data.to_path_buf(), ..DeskEnv::default() };
    std::fs::create_dir_all(data).unwrap();
    let mut d = Desk::new();
    register(&mut d, &env);
    typed(&mut d, &env);
    d
}

pub fn run(desk: &Desk, io: &Io, channel: &str, args: Value) -> Value {
    match desk.dispatch_with(&Ctx::new(io, 1), channel, args) {
        Ok(v) => v,
        Err(e) => json!({"__err": e.to_string()}),
    }
}

pub fn norm(v: &Value, subs: &[(String, &str)]) -> Value {
    match v {
        Value::String(s) => {
            let mut out = s.clone();
            for (from, to) in subs {
                out = out.replace(from.as_str(), to);
            }
            if out.len() >= 7 && out.len() <= 64 && out.bytes().all(|b| b.is_ascii_hexdigit()) {
                out = "<hex>".into();
            }
            Value::String(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| norm(x, subs)).collect()),
        Value::Object(m) => Value::Object(
            m.iter()
                .map(|(k, x)| {
                    let volatile = matches!(k.as_str(), "at" | "time" | "since" | "addedAt" | "authorTime" | "commitTime" | "lastSession");
                    (k.clone(), if volatile && x.is_number() { json!(0) } else { norm(x, subs) })
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

pub mod script;
