use std::collections::HashMap;
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use core_transcript::chat::edits::{self, Sources, Store, STRONG};
use core_transcript::chat::export::{self, Form, Meta};
use core_transcript::chat::page::{self as chat_page, Live, Poll};
use core_transcript::chat::{Agent, PAGE, PAGE_MAX};
use serde_json::{json, Value};

use crate::remote::chat_src::{page_of, Ask, Hub, Roots, ShellClean, Source, Target};
use crate::sync::lock;
use crate::ui::{SaveAs, UserDir};
use crate::HostCore;

const CHANNEL: &str = "ccm:chat";
const WATCH_MAX: usize = 4;
const KEY_MAX: usize = 200;
const GEN_MAX: usize = 64;
const ID_MAX: usize = 100;
const CWD_MAX: usize = 1024;
const LABEL_MAX: usize = 200;
const COMMITS_MAX: usize = 100;
const COMMIT_FILES_MAX: usize = 3000;
const COMMIT_PATH_MAX: usize = 1024;
const GIT_TIMEOUT: Duration = Duration::from_secs(10);

static INGEST: Mutex<()> = Mutex::new(());

pub fn handles(channel: &str) -> bool {
    channel == CHANNEL
}

struct Watch {
    key: String,
    gen: String,
    source: Option<Source>,
    live: Option<Live>,
}

#[derive(Default)]
pub struct DeskChat {
    hub: Hub,
    watches: Mutex<Vec<Watch>>,
}

static CHAT: LazyLock<DeskChat> = LazyLock::new(DeskChat::default);

pub fn dispatch(core: &HostCore, args: &[Value]) -> Result<Value, String> {
    let v = args.first().unwrap_or(&Value::Null);
    if v["op"] == "commits" {
        let dir = core.data_dir.join("edits");
        return Ok(commits(&dir, &Roots::from_env(), v, &git_files));
    }
    let reply = CHAT.op(&Roots::from_env(), v);
    if v["op"] != "export" || reply["ok"] != true {
        return Ok(reply);
    }
    Ok(match v["dest"].as_str().unwrap_or("text") {
        "save" => save(core, &reply),
        "telegram" => send(core, v, &reply),
        _ => reply,
    })
}

fn save(core: &HostCore, reply: &Value) -> Value {
    let ui = core.ui();
    let req = SaveAs {
        title: None,
        start: ui.user_dir(UserDir::Download),
        name: Some(reply["name"].as_str().unwrap_or("session.md").to_owned()),
        filters: vec![("Markdown".into(), vec!["md".into()])],
    };
    let Some(file) = ui.save_as(&req) else { return json!({ "ok": true, "saved": false }) };
    if std::fs::write(&file, reply["text"].as_str().unwrap_or("")).is_err() {
        return fail("write");
    }
    json!({ "ok": true, "saved": true, "path": file.to_string_lossy(), "cut": reply["cut"] })
}

fn send(core: &HostCore, v: &Value, reply: &Value) -> Value {
    let caption = format!("{} session: {}", reply["label"].as_str().unwrap_or(""), reply["project"].as_str().unwrap_or(""));
    let args = json!({ "cwd": v["cwd"], "from": v["key"], "name": reply["name"], "text": reply["text"], "caption": caption });
    match core.call_inside("desk:tg-doc", args) {
        Ok(res) if res["ok"] == true => json!({ "ok": true, "sent": true, "cut": reply["cut"] }),
        Ok(res) => fail(res["error"].as_str().unwrap_or("failed")),
        Err(_) => fail("failed"),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Req {
    pub op: String,
    pub key: String,
    pub target: Target,
    pub session: String,
    pub gen: Option<String>,
    pub before: Option<u64>,
    pub limit: usize,
    pub form: Form,
    pub branch: String,
    pub project: String,
    pub turn: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub struct CommitAsk {
    pub hash: String,
    pub time: i64,
    pub files: Option<Vec<String>>,
}

fn hash_ok(h: &str) -> bool {
    (7..=64).contains(&h.len()) && h.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn parse_commits(v: &Value) -> Result<(String, Vec<CommitAsk>), &'static str> {
    let root = v["root"].as_str().filter(|r| !r.is_empty() && r.len() <= CWD_MAX && Path::new(r).is_absolute()).ok_or("invalid")?;
    let list = v["commits"].as_array().filter(|a| a.len() <= COMMITS_MAX).ok_or("invalid")?;
    let mut out = Vec::with_capacity(list.len());
    for c in list {
        let hash = c["hash"].as_str().filter(|h| hash_ok(h)).ok_or("invalid")?.to_ascii_lowercase();
        let time = c["time"].as_i64().filter(|t| *t > 0).ok_or("invalid")?;
        let files = match &c["files"] {
            Value::Null => None,
            Value::Array(a) if a.len() <= COMMIT_FILES_MAX => Some(a.iter().map(|f| f.as_str().filter(|p| !p.is_empty() && p.len() <= COMMIT_PATH_MAX).map(str::to_owned).ok_or("invalid")).collect::<Result<Vec<_>, _>>()?),
            _ => return Err("invalid"),
        };
        out.push(CommitAsk { hash, time, files });
    }
    Ok((root.to_owned(), out))
}

pub fn git_files(root: &str, hashes: &[String]) -> HashMap<String, Vec<String>> {
    let mut args: Vec<&str> = vec!["-c", "core.quotepath=off", "show", "--no-walk=unsorted", "--name-only", "--format=%x01%H"];
    args.extend(hashes.iter().map(String::as_str));
    let r = core_desk::git::run_git(Path::new(root), &args, GIT_TIMEOUT);
    if !r.ok {
        return HashMap::new();
    }
    parse_show(&r.stdout)
}

pub fn parse_show(out: &str) -> HashMap<String, Vec<String>> {
    let mut map = HashMap::new();
    for chunk in out.split('\u{1}').filter(|c| !c.trim().is_empty()) {
        let mut lines = chunk.lines();
        let Some(hash) = lines.next().map(str::trim).filter(|h| hash_ok(h)) else { continue };
        let files: Vec<String> = lines.map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect();
        map.insert(hash.to_ascii_lowercase(), files);
    }
    map
}

pub type FilesOf = dyn Fn(&str, &[String]) -> HashMap<String, Vec<String>>;

pub fn commits(dir: &Path, roots: &Roots, v: &Value, files_of: &FilesOf) -> Value {
    let (root, asks) = match parse_commits(v) {
        Ok(p) => p,
        Err(code) => return fail(code),
    };
    if !Path::new(&root).is_dir() {
        return fail("missing");
    }
    let need: Vec<String> = asks.iter().filter(|a| a.files.is_none()).map(|a| a.hash.clone()).collect();
    let fetched = if need.is_empty() { HashMap::new() } else { files_of(&root, &need) };
    let recs = {
        let _one = lock(&INGEST);
        let src = Sources { projects: roots.projects.clone(), sessions: roots.sessions.clone() };
        let since = asks.iter().map(|a| a.time * 1000).min().unwrap_or(0) - edits::BEFORE_MS;
        match Store::new(dir, &root).ingest_since(&src, core_transcript::time::now_ms(), since, &ShellClean) {
            Ok(r) => r,
            Err(_) => return fail("internal"),
        }
    };
    let fold = edits::fold(&root);
    let mut found = serde_json::Map::new();
    for a in &asks {
        let files = a.files.as_ref().or_else(|| fetched.get(&a.hash)).map(Vec::as_slice).unwrap_or(&[]);
        let (hits, more) = edits::match_commit(&recs, a.time * 1000, files, fold);
        if hits.is_empty() {
            continue;
        }
        let chips: Vec<Value> = hits
            .iter()
            .map(|h| json!({ "agent": h.agent, "session": h.session_id, "label": h.label, "cwd": h.cwd, "turn": h.turn, "score": (h.score * 100.0).round() / 100.0, "strong": h.score >= STRONG, "prompt": h.prompt, "at": h.end }))
            .collect();
        found.insert(a.hash.clone(), json!({ "chips": chips, "more": more }));
    }
    json!({ "ok": true, "commits": found })
}

fn fail(code: &str) -> Value {
    json!({ "ok": false, "code": code })
}

pub fn parse(v: &Value) -> Result<Req, &'static str> {
    let op = v["op"].as_str().filter(|o| matches!(*o, "page" | "poll" | "unwatch" | "export" | "seek")).ok_or("invalid")?;
    let key = v["key"].as_str().filter(|k| !k.is_empty() && k.len() <= KEY_MAX).ok_or("invalid")?;
    let agent = if op == "unwatch" { Some(Agent::Claude) } else { v["agent"].as_str().and_then(Agent::parse) }.ok_or("invalid")?;
    let session = v["session"].as_str().unwrap_or("");
    if session.len() > ID_MAX {
        return Err("invalid");
    }
    let cwd = v["cwd"].as_str().unwrap_or("");
    if cwd.len() > CWD_MAX {
        return Err("invalid");
    }
    let limit = match &v["limit"] {
        Value::Null => PAGE,
        l => l.as_u64().filter(|n| (1..=PAGE_MAX as u64).contains(n)).ok_or("invalid")? as usize,
    };
    let before = match &v["before"] {
        Value::Null => None,
        b => Some(b.as_u64().ok_or("invalid")?),
    };
    let gen = match &v["gen"] {
        Value::Null => None,
        g => Some(g.as_str().filter(|g| g.len() <= GEN_MAX).ok_or("invalid")?.to_owned()),
    };
    let form = match &v["form"] {
        Value::Null => Form::Full,
        f => f.as_str().and_then(Form::parse).ok_or("invalid")?,
    };
    let label = |k: &str| match &v[k] {
        Value::Null => Ok(String::new()),
        Value::String(s) if s.len() <= LABEL_MAX => Ok(s.trim().to_owned()),
        _ => Err("invalid"),
    };
    let (branch, project) = (label("branch")?, label("project")?);
    let turn = match &v["turn"] {
        Value::Null if op == "seek" => return Err("invalid"),
        Value::Null => None,
        t => Some(t.as_u64().ok_or("invalid")?),
    };
    Ok(Req { op: op.to_owned(), key: key.to_owned(), target: Target { agent, terminal: None, cwd: cwd.to_owned() }, session: session.to_owned(), gen, before, limit, form, branch, project, turn })
}

fn project_of(root: &str) -> String {
    root.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("").to_owned()
}

fn branch_of(root: &str) -> String {
    let git = std::path::Path::new(root).join(".git");
    let dir = match std::fs::read_to_string(&git) {
        Ok(link) => link.trim().strip_prefix("gitdir:").map(|d| std::path::PathBuf::from(d.trim())).unwrap_or(git),
        Err(_) => git,
    };
    let head = std::fs::read_to_string(dir.join("HEAD")).unwrap_or_default();
    head.trim().strip_prefix("ref: refs/heads/").unwrap_or("").to_owned()
}

fn terminal_of(r: &Req) -> Value {
    let field = match r.target.agent {
        Agent::Claude => "claudeSessionId",
        Agent::Codex => "codexSessionId",
    };
    json!({ "cwd": r.target.cwd, field: r.session })
}

impl DeskChat {
    fn source(&self, r: &Req, roots: &Roots) -> Option<Source> {
        if r.session.is_empty() {
            return None;
        }
        self.hub.source_of(&r.target, Some(&terminal_of(r)), roots)
    }

    pub fn op(&self, roots: &Roots, v: &Value) -> Value {
        let r = match parse(v) {
            Ok(r) => r,
            Err(code) => return fail(code),
        };
        match r.op.as_str() {
            "unwatch" => {
                self.unwatch(&r.key);
                json!({ "ok": true })
            }
            "poll" => self.poll(&r, roots),
            "export" => self.export(&r, roots),
            "seek" => self.seek(&r, roots),
            _ => self.page(&r, roots),
        }
    }

    fn seek(&self, r: &Req, roots: &Roots) -> Value {
        let turn = r.turn.unwrap_or(0);
        let Some(src) = self.source(r, roots) else { return fail("empty") };
        let latest = |missing: bool| {
            let live = Req { before: None, gen: None, ..r.clone() };
            let mut v = self.page(&live, roots);
            if v["ok"] == true {
                v["newer"] = Value::Null;
                v["turn"] = Value::from(turn);
                if missing {
                    v["missing"] = Value::Bool(true);
                }
            }
            v
        };
        match chat_page::turn_bounds(&src.path, r.target.agent, turn) {
            Ok(Some(Some(next))) => {
                let ask = Ask { pane: &r.key, target: &r.target, gen: None, before: Some(next), limit: r.limit, live: false };
                match page_of(&self.hub, &ask, Some(src)) {
                    Ok(p) => {
                        let mut v = p.reply;
                        v["newer"] = Value::from(next);
                        v["turn"] = Value::from(turn);
                        v
                    }
                    Err(code) => fail(code),
                }
            }
            Ok(Some(None)) => latest(false),
            Ok(None) => latest(true),
            Err(_) => fail("internal"),
        }
    }

    fn export(&self, r: &Req, roots: &Roots) -> Value {
        let Some(src) = self.source(r, roots) else { return fail("empty") };
        let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default();
        let project = if r.project.is_empty() { project_of(&src.root) } else { r.project.clone() };
        let branch = if r.branch.is_empty() { branch_of(&src.root) } else { r.branch.clone() };
        let meta = Meta { agent: r.target.agent, project: &project, branch: &branch, home: &home, platform: crate::ipc::files::platform() };
        match export::export(&src.path, &src.root, &meta, r.form, &ShellClean) {
            Ok(out) => json!({ "ok": true, "text": out.text, "cut": out.cut, "name": export::file_name(&meta, core_transcript::time::now_ms()), "label": export::label(r.target.agent), "project": project }),
            Err(_) => fail("internal"),
        }
    }

    fn unwatch(&self, key: &str) {
        lock(&self.watches).retain(|w| w.key != key);
    }

    #[cfg(test)]
    pub fn watching(&self) -> usize {
        lock(&self.watches).len()
    }

    fn page(&self, r: &Req, roots: &Roots) -> Value {
        let source = self.source(r, roots);
        let live = r.before.is_none();
        let ask = Ask { pane: &r.key, target: &r.target, gen: r.gen.as_deref(), before: r.before, limit: r.limit, live };
        let paged = match page_of(&self.hub, &ask, source) {
            Ok(p) => p,
            Err(code) => return fail(code),
        };
        if live {
            let mut watches = lock(&self.watches);
            watches.retain(|w| w.key != r.key);
            if watches.len() >= WATCH_MAX {
                watches.remove(0);
            }
            watches.push(Watch { key: r.key.clone(), gen: paged.gen.clone(), source: paged.source.clone(), live: paged.live });
        }
        paged.reply
    }

    fn poll(&self, r: &Req, roots: &Roots) -> Value {
        let now = self.source(r, roots);
        let mut watches = lock(&self.watches);
        let Some(at) = watches.iter().position(|w| w.key == r.key) else { return json!({ "ok": true, "reset": true }) };
        let w = &mut watches[at];
        let moved = now.as_ref().map(|s| &s.path) != w.source.as_ref().map(|s| &s.path);
        if moved || r.gen.as_deref().is_some_and(|g| g != w.gen) {
            watches.remove(at);
            return json!({ "ok": true, "reset": true });
        }
        let gen = w.gen.clone();
        let Some(live) = w.live.as_mut() else { return json!({ "ok": true, "gen": gen, "items": [] }) };
        match live.poll() {
            Ok(Poll::Items(items)) => {
                let items: Vec<Value> = items.iter().map(|i| i.to_json(&ShellClean)).collect();
                json!({ "ok": true, "gen": gen, "items": items })
            }
            Ok(Poll::Reset) => {
                if let Some(src) = &w.source {
                    self.hub.bump(src);
                }
                watches.remove(at);
                json!({ "ok": true, "reset": true })
            }
            Err(_) => json!({ "ok": true, "gen": gen, "items": [] }),
        }
    }
}

#[cfg(test)]
mod tests;
