use crate::common::{same, tmp};
use core_desk::{Ctx, Desk, DeskEnv, DeskError, DeskIo};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

pub struct World {
    pub root: PathBuf,
    pub data: PathBuf,
}

pub fn world() -> &'static World {
    static W: OnceLock<World> = OnceLock::new();
    W.get_or_init(|| {
        let base = tmp("pv");
        std::fs::create_dir_all(base.join("home")).unwrap();
        std::fs::create_dir_all(base.join("claude")).unwrap();
        let base = PathBuf::from(core_desk::claude::strip_verbatim(&std::fs::canonicalize(&base).unwrap()));
        let w = World { root: base.join("proj"), data: base.join("data") };
        std::env::set_var("HOME", base.join("home"));
        std::env::set_var("CLAUDE_CONFIG_DIR", base.join("claude"));
        w
    })
}

pub fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    world();
    g
}

pub fn reset() {
    let w = world();
    let _ = std::fs::remove_dir_all(&w.root);
    let _ = std::fs::remove_dir_all(&w.data);
    let put = |rel: &str, text: &str| {
        let p = w.root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    put("a.txt", "hello\nworld\n");
    put("sub/c.txt", "needle here\nother\n");
    put("b.md", "# title\n");
    put(".claude/commands/deploy.md", "# deploy the thing\nbody\n");
    put("package.json", r#"{"scripts": {"build": "echo hi"}}"#);
    put("Makefile", "hi:\n\techo hi\n");
    put(".env", "A=1\nB=\n");
    put(".env.example", "A=1\nB=2\nC=3\n");
    put("bin.dat", "\u{0}\u{1}\u{2}");
    std::fs::create_dir_all(&w.data).unwrap();
}

pub struct Host {
    pub confirm: bool,
}

fn inside(root: &Path, v: &Value) -> Option<String> {
    let p = Path::new(v.as_str()?);
    p.starts_with(root).then(|| p.to_string_lossy().trim_end_matches('/').to_string())
}

impl DeskIo for Host {
    fn emit(&self, _: &str, _: Value) {}

    fn host(&self, _: u64, method: &str, params: Value) -> Result<Value, DeskError> {
        let w = world();
        let root = w.root.clone();
        let r = root.to_string_lossy().to_string();
        Ok(match method {
            "preview.roots" | "preview.writeRoots" => json!([r]),
            "preview.editableFile" => match inside(&root, &params["file"]) {
                Some(real) => json!({"real": real, "root": r}),
                None => Value::Null,
            },
            "preview.explorerRoot" | "preview.checkDir" => match inside(&root, params.get("root").or(params.get("dir")).unwrap_or(&Value::Null)) {
                Some(real) => json!(real),
                None => Value::Null,
            },
            "preview.allowed" => match inside(&root, &params["path"]) {
                Some(real) => json!({"real": real, "roots": [r]}),
                None => Value::Null,
            },
            "preview.caps" => json!({"history": true, "trash": true, "confirmReplace": true, "confirmPermRules": true, "confirmDenyRules": true, "claudeConfigDir": std::env::var("CLAUDE_CONFIG_DIR").unwrap()}),
            "preview.trash" => json!(std::fs::remove_file(params["path"].as_str().unwrap_or("")).is_ok()),
            "preview.confirm" => json!(self.confirm),
            "preview.sender" => json!(1),
            "preview.invalidate" => json!(true),
            _ => Value::Null,
        })
    }
}

pub fn mask(v: &mut Value) {
    match v {
        Value::Object(m) => {
            for (k, x) in m.iter_mut() {
                if matches!(k.as_str(), "mtimeMs" | "time" | "id" | "ms" | "timeMs") && x.is_number() {
                    *x = json!(0);
                } else if k == "id" && x.is_string() {
                    *x = json!("<id>");
                } else {
                    mask(x);
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(mask),
        _ => {}
    }
}

pub fn desks(register_old: impl Fn(&mut Desk, &DeskEnv), register_new: impl Fn(&mut Desk, &DeskEnv)) -> (Desk, Desk) {
    let w = world();
    let mk = |sub: &str| DeskEnv { data_dir: w.data.join(sub), ..DeskEnv::default() };
    let (mut old, mut new) = (Desk::new(), Desk::new());
    register_old(&mut old, &mk("old"));
    register_new(&mut new, &mk("new"));
    (old, new)
}

pub fn under_root(text: &str) -> String {
    let w = world();
    text.replace(&w.root.to_string_lossy().to_string(), "<ROOT>").replace(&w.root.parent().unwrap().to_string_lossy().to_string(), "<BASE>")
}

pub fn with_root(text: &str) -> String {
    let root = serde_json::to_string(&*world().root.to_string_lossy()).unwrap();
    text.replace("<ROOT>", &root[1..root.len() - 1])
}

pub fn run(desk: &Desk, confirm: bool, channel: &str, args: &Value) -> Result<Value, DeskError> {
    desk.dispatch_with(&Ctx::new(&Host { confirm }, 1), channel, args.clone())
}

pub fn compare(label: &str, a: Result<Value, DeskError>, b: Result<Value, DeskError>) -> Option<Value> {
    match (a, b) {
        (Ok(mut x), Ok(mut y)) => {
            mask(&mut x);
            mask(&mut y);
            let mut diffs = Vec::new();
            same(&x, &y, "$", &mut diffs);
            assert!(diffs.is_empty(), "{label}: {diffs:?}");
            Some(x)
        }
        (Err(_), Err(_)) => None,
        (x, y) => panic!("{label}: old {x:?} new {y:?}"),
    }
}

pub fn run_both(old: &Desk, new: &Desk, confirm: bool, channel: &str, args: Value) -> Option<Value> {
    let args = serde_json::from_str::<Value>(&with_root(&args.to_string())).unwrap();
    let label = format!("{channel} {args} confirm={confirm}");
    reset();
    let a = run(old, confirm, channel, &args);
    let after_old = snapshot();
    reset();
    let b = run(new, confirm, channel, &args);
    let after_new = snapshot();
    assert_eq!(after_old, after_new, "{label}: files after");
    compare(&label, a, b)
}

fn snapshot() -> Vec<(String, String)> {
    let w = world();
    let mut out = Vec::new();
    let mut stack = vec![w.root.clone()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if !p.to_string_lossy().ends_with(".tmp") {
                out.push((p.strip_prefix(&w.root).unwrap().to_string_lossy().to_string(), std::fs::read_to_string(&p).unwrap_or_default()));
            }
        }
    }
    out.sort();
    out
}

pub fn write_fixture(name: &str, args: &Value, output: &Value) {
    if std::env::var("CONTRACT_WRITE").is_err() {
        return;
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contract").join(name);
    let body = json!({"args": serde_json::from_str::<Value>(&under_root(&args.to_string())).unwrap(), "output": serde_json::from_str::<Value>(&under_root(&output.to_string())).unwrap()});
    std::fs::write(path, serde_json::to_string(&body).unwrap() + "\n").unwrap();
}
