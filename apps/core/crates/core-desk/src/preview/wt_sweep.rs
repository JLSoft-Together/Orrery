use super::exec::{exec_git, ExecOpts, ExecResult};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs::Metadata;
use std::path::Path;

pub const IDLE_DAYS: f64 = 14.0;
const DAY_MS: f64 = 86_400_000.0;
const WALK_MAX: usize = 200_000;
const ROOTS_MAX: usize = 200;
const PICK_MAX: usize = 100;
const READ_MS: u64 = 20_000;
const MUTATE_MS: u64 = 120_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wt {
    pub path: String,
    pub branch: Option<String>,
    pub head: String,
    pub locked: bool,
    pub prunable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    None,
    Found,
    TooBig,
}

#[derive(Debug, Clone, Default)]
pub struct Activity {
    pub sessions: Vec<(String, f64)>,
    pub busy: Vec<String>,
}

impl Activity {
    pub fn from_req(req: &Value) -> Self {
        let sessions = req.get("sessions").and_then(Value::as_array).into_iter().flatten().filter_map(|s| Some((s.get("cwd")?.as_str()?.to_string(), s.get("at")?.as_f64()?))).collect();
        let busy = req.get("busy").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
        Activity { sessions, busy }
    }

    fn last_in(&self, dir: &str) -> Option<f64> {
        self.sessions.iter().filter(|(c, _)| inside(c, dir)).map(|(_, at)| *at).fold(None, |m, at| Some(m.map_or(at, |x: f64| x.max(at))))
    }

    fn held(&self, dir: &str) -> bool {
        self.busy.iter().any(|b| inside(b, dir))
    }
}

pub fn key(p: &str) -> String {
    let s = p.replace('\\', "/");
    let s = s.trim_end_matches('/').to_string();
    if cfg!(windows) { s.to_lowercase() } else { s }
}

pub fn inside(child: &str, parent: &str) -> bool {
    let (c, p) = (key(child), key(parent));
    !p.is_empty() && (c == p || c.starts_with(&format!("{p}/")))
}

pub fn parse_porcelain(text: &str) -> Vec<Wt> {
    let text = text.replace("\r\n", "\n");
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let lines: Vec<&str> = block.split('\n').filter(|l| !l.is_empty()).collect();
        let Some(path) = lines.iter().find_map(|l| l.strip_prefix("worktree ")) else { continue };
        let flag = |name: &str| lines.iter().any(|l| *l == name || l.starts_with(&format!("{name} ")));
        out.push(Wt {
            path: path.to_string(),
            branch: lines.iter().find_map(|l| l.strip_prefix("branch ")).map(|b| b.strip_prefix("refs/heads/").unwrap_or(b).to_string()),
            head: lines.iter().find_map(|l| l.strip_prefix("HEAD ")).unwrap_or("").to_string(),
            locked: flag("locked"),
            prunable: flag("prunable"),
        });
    }
    out
}

fn git(dir: &str, args: &[&str], ms: u64) -> ExecResult {
    exec_git(Path::new(dir), args, &ExecOpts::timeout(ms))
}

fn has_ref(main: &str, r: &str) -> bool {
    git(main, &["show-ref", "--verify", "--quiet", r], READ_MS).ok()
}

pub fn base_branch(main: &str, main_branch: Option<&str>) -> Option<String> {
    let head = git(main, &["symbolic-ref", "--quiet", "--short", "refs/remotes/origin/HEAD"], READ_MS);
    let remote = head.ok().then(|| head.stdout.trim().strip_prefix("origin/").map(str::to_string)).flatten();
    let mut cands: Vec<String> = remote.into_iter().collect();
    cands.extend(["main", "master"].map(String::from));
    cands.into_iter().find(|b| has_ref(main, &format!("refs/heads/{b}"))).or_else(|| main_branch.map(str::to_string))
}

fn merged_into(main: &str, rev: &str, base: &str) -> Option<String> {
    let local = format!("refs/heads/{base}");
    let remote = format!("refs/remotes/origin/{base}");
    for (target, name) in [(local, base.to_string()), (remote, format!("origin/{base}"))] {
        if has_ref(main, &target) && git(main, &["merge-base", "--is-ancestor", rev, &target], READ_MS).ok() {
            return Some(name);
        }
    }
    None
}

fn is_clean(path: &str) -> Option<bool> {
    let r = git(path, &["status", "--porcelain", "--untracked-files=normal"], READ_MS);
    r.ok().then(|| r.stdout.trim().is_empty())
}

fn last_commit(main: &str, rev: &str) -> Option<(String, f64, String)> {
    let r = git(main, &["log", "-1", "--format=%h%x1f%ct%x1f%s", rev, "--"], READ_MS);
    let line = r.stdout.trim().to_string();
    let mut parts = line.splitn(3, '\u{1f}');
    let (sha, at, subject) = (parts.next()?, parts.next()?, parts.next().unwrap_or(""));
    let secs: f64 = at.parse().ok()?;
    r.ok().then(|| (sha.to_string(), secs * 1000.0, crate::js::slice(subject, 120)))
}

fn is_link(md: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        md.file_attributes() & 0x400 != 0 || md.file_type().is_symlink()
    }
    #[cfg(not(windows))]
    {
        md.file_type().is_symlink()
    }
}

pub fn link_check(root: &Path, max: usize) -> Link {
    match std::fs::symlink_metadata(root) {
        Ok(md) if is_link(&md) => return Link::Found,
        Ok(_) => {}
        Err(_) => return Link::Found,
    }
    let mut stack = vec![root.to_path_buf()];
    let mut seen = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { return Link::Found };
        for entry in rd {
            let Ok(entry) = entry else { return Link::Found };
            seen += 1;
            if seen > max {
                return Link::TooBig;
            }
            let Ok(md) = entry.metadata() else { return Link::Found };
            if is_link(&md) {
                return Link::Found;
            }
            if md.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    Link::None
}

pub struct Facts {
    pub branch: Option<String>,
    pub merged: Option<String>,
    pub clean: Option<bool>,
    pub link: Link,
    pub locked: bool,
    pub missing: bool,
    pub is_base: bool,
    pub last_commit: Option<f64>,
}

pub fn verdict(f: &Facts, last_session: Option<f64>, held: bool, now: f64) -> (bool, Vec<&'static str>, Option<f64>) {
    let mut why = Vec::new();
    if f.missing {
        why.push("missing");
    }
    if f.locked {
        why.push("locked");
    }
    if f.is_base {
        why.push("base");
    }
    if f.merged.is_none() {
        why.push("notMerged");
    }
    match f.clean {
        Some(true) => {}
        Some(false) => why.push("dirty"),
        None => why.push("unknown"),
    }
    match f.link {
        Link::None => {}
        Link::Found => why.push("link"),
        Link::TooBig => why.push("tooBig"),
    }
    if held {
        why.push("open");
    }
    let last = [last_session, f.last_commit].into_iter().flatten().fold(None, |m: Option<f64>, x| Some(m.map_or(x, |y| y.max(x))));
    let idle = last.map(|l| ((now - l) / DAY_MS).floor().max(0.0));
    if idle.is_some_and(|d| d < IDLE_DAYS) {
        why.push("recent");
    }
    (why.is_empty(), why, idle)
}

pub fn list_of(dir: &str) -> Option<Vec<Wt>> {
    let r = git(dir, &["worktree", "list", "--porcelain"], READ_MS);
    r.ok().then(|| parse_porcelain(&r.stdout)).filter(|l| !l.is_empty())
}

fn row(main: &Wt, base: Option<&str>, wt: &Wt, act: &Activity, now: f64) -> Value {
    let missing = wt.prunable || !Path::new(&wt.path).is_dir();
    let rev = wt.branch.as_ref().map(|b| format!("refs/heads/{b}")).unwrap_or_else(|| wt.head.clone());
    let is_base = base.is_some() && wt.branch.as_deref() == base;
    let merged = match (base, missing || rev.is_empty()) {
        (Some(b), false) if !is_base => merged_into(&main.path, &rev, b),
        _ => None,
    };
    let commit = if rev.is_empty() { None } else { last_commit(&main.path, &rev) };
    let facts = Facts {
        branch: wt.branch.clone(),
        clean: if missing { None } else { is_clean(&wt.path) },
        link: if missing { Link::None } else { link_check(Path::new(&wt.path), WALK_MAX) },
        merged,
        locked: wt.locked,
        missing,
        is_base,
        last_commit: commit.as_ref().map(|c| c.1),
    };
    let session = act.last_in(&wt.path);
    let (ok, why, idle) = verdict(&facts, session, act.held(&wt.path), now);
    json!({
        "root": main.path,
        "path": wt.path,
        "branch": facts.branch,
        "base": base,
        "mergedInto": facts.merged,
        "clean": facts.clean,
        "lastCommit": commit.map(|(sha, at, subject)| json!({"sha": sha, "at": at, "subject": subject})),
        "lastSession": session,
        "idleDays": idle,
        "eligible": ok,
        "reasons": why,
    })
}

pub fn scan_repo(dir: &str, act: &Activity, now: f64) -> Option<Value> {
    let list = list_of(dir)?;
    let main = &list[0];
    let base = base_branch(&main.path, main.branch.as_deref());
    let rows: Vec<Value> = list.iter().skip(1).map(|wt| row(main, base.as_deref(), wt, act, now)).collect();
    Some(json!({"root": main.path, "base": base, "worktrees": rows}))
}

pub fn scan(roots: &[String], act: &Activity, now: f64) -> Value {
    let mut seen = HashSet::new();
    let mut repos = Vec::new();
    for dir in roots.iter().take(ROOTS_MAX).filter(|d| Path::new(d).is_dir()) {
        let Some(list) = list_of(dir) else { continue };
        if !seen.insert(key(&list[0].path)) || list.len() < 2 {
            continue;
        }
        if let Some(r) = scan_repo(&list[0].path, act, now) {
            repos.push(r);
        }
    }
    json!({"ok": true, "repos": repos, "idleDays": IDLE_DAYS})
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn first_line(t: &str) -> String {
    crate::js::slice(t.trim().lines().next().unwrap_or(""), 200)
}

fn still_safe(path: &str) -> bool {
    is_clean(path) == Some(true) && link_check(Path::new(path), WALK_MAX) == Link::None
}

pub fn remove(paths: &[String], act: &Activity, now: f64, confirm: &dyn Fn(&Value) -> bool) -> Value {
    let paths: Vec<&String> = paths.iter().take(PICK_MAX).collect();
    if paths.is_empty() {
        return json!({"ok": false, "error": "invalid"});
    }
    let mut picked: Vec<Value> = Vec::new();
    let mut skipped: Vec<Value> = Vec::new();
    for p in &paths {
        let found = list_of(p).and_then(|l| scan_repo(&l[0].path, act, now)).and_then(|r| r["worktrees"].as_array().and_then(|a| a.iter().find(|w| key(&s(w, "path")) == key(p)).cloned()));
        match found {
            Some(w) if w["eligible"] == json!(true) => {
                if !picked.iter().any(|x| key(&s(x, "path")) == key(p)) {
                    picked.push(w);
                }
            }
            Some(w) => skipped.push(json!({"path": p, "reasons": w["reasons"]})),
            None => skipped.push(json!({"path": p, "reasons": ["unknown"]})),
        }
    }
    if picked.is_empty() {
        return json!({"ok": false, "error": "nothing", "skipped": skipped});
    }
    let mut lines = Vec::new();
    for w in &picked {
        let (root, path, branch) = (s(w, "root"), s(w, "path"), s(w, "branch"));
        lines.push(format!("git -C \"{root}\" worktree remove -- \"{path}\""));
        if !branch.is_empty() {
            lines.push(format!("git -C \"{root}\" branch -d -- {branch}"));
        }
    }
    if !confirm(&json!({"kind": "wtsweep", "a": picked.len().to_string(), "b": "", "lines": lines})) {
        return json!({"ok": false, "error": "cancelled"});
    }
    let mut results = Vec::new();
    for w in &picked {
        let (root, path, branch) = (s(w, "root"), s(w, "path"), s(w, "branch"));
        if !still_safe(&path) {
            results.push(json!({"path": path, "removed": false, "error": "changed"}));
            continue;
        }
        let r = git(&root, &["worktree", "remove", "--", &path], MUTATE_MS);
        if !r.ok() {
            results.push(json!({"path": path, "removed": false, "error": "git", "detail": first_line(&r.stderr)}));
            continue;
        }
        let mut out = json!({"path": path, "removed": true, "branch": "none"});
        if !branch.is_empty() {
            let d = git(&root, &["branch", "-d", "--", &branch], MUTATE_MS);
            out["branch"] = json!(if d.ok() { "deleted" } else { "kept" });
            if !d.ok() {
                out["detail"] = json!(first_line(&d.stderr));
            }
        }
        results.push(out);
    }
    json!({"ok": true, "results": results, "skipped": skipped})
}

#[cfg(test)]
#[path = "wt_sweep_tests.rs"]
mod tests;
