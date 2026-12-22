use super::{desk, norm, run, Io, Repo};
use core_desk::{Desk, DeskEnv};
use serde_json::Value;
use std::path::Path;

pub enum Step {
    Call(&'static str, Box<dyn Fn(&Repo) -> Value>),
    Act(Box<dyn Fn(&Repo)>),
}

pub fn call(channel: &'static str, f: impl Fn(&Repo) -> Value + 'static) -> Step {
    Step::Call(channel, Box::new(f))
}

pub fn act(f: impl Fn(&Repo) + 'static) -> Step {
    Step::Act(Box::new(f))
}

pub struct Outcome {
    pub channel: &'static str,
    pub args: Value,
    pub out: Value,
}

pub fn play(desk: &Desk, repo: &Repo, steps: &[Step], io: &Io) -> Vec<Outcome> {
    let base_str = repo.base.to_string_lossy().to_string();
    let subs = [(base_str.clone(), "<B>"), (base_str.replace("\\", "/"), "<B>")];
    let mut out = Vec::new();
    for step in steps {
        match step {
            Step::Act(f) => f(repo),
            Step::Call(channel, f) => {
                let args = f(repo);
                let value = run(desk, io, channel, args.clone());
                if let Some(id) = value.get("id").and_then(Value::as_str) {
                    repo.ids.borrow_mut().push(id.to_string());
                }
                if let Some(token) = value.get("undo").and_then(Value::as_str) {
                    repo.tokens.borrow_mut().push(token.to_string());
                }
                out.push(Outcome { channel, args: norm(&args, &subs), out: norm(&value, &subs) });
            }
        }
    }
    out
}

pub fn pair(
    name: &str,
    old: impl Fn(&mut Desk, &DeskEnv),
    new: impl Fn(&mut Desk, &DeskEnv),
    steps: &dyn Fn() -> Vec<Step>,
    confirm: bool,
    github: bool,
) -> (Vec<Outcome>, Vec<Outcome>) {
    let one = |label: &str, typed: bool| {
        let repo = Repo::new(&format!("{name}-{label}"));
        let data = repo.base.join("data");
        let d = desk(&old, &data, |d, env| if typed { new(d, env) });
        let io = Io { base: repo.base.clone(), confirm, github };
        let outs = play(&d, &repo, &steps(), &io);
        let _ = std::fs::remove_dir_all(&repo.base);
        outs
    };
    (one("old", false), one("new", true))
}

pub fn fixture_path(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contract").join(name)
}

pub fn record(outs: &[Outcome]) {
    if std::env::var("UI_API_RECORD").is_err() {
        return;
    }
    let mut seen = std::collections::BTreeSet::new();
    for o in outs {
        let failed = o.out.get("ok") == Some(&Value::Bool(false)) || o.out.get("__err").is_some();
        let base = o.channel.replace(':', "_");
        let file = if failed { format!("{base}.fail.json") } else { format!("{base}.json") };
        if o.out.get("__err").is_some() || !seen.insert(file.clone()) {
            continue;
        }
        let body = serde_json::json!({"args": o.args, "output": o.out});
        std::fs::write(fixture_path(&file), serde_json::to_string_pretty(&body).unwrap() + "\n").unwrap();
    }
}
