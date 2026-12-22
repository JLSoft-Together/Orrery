use super::exec::{exec_git, ExecOpts, ExecResult};
use super::paths::{root_key, safe_repo_path};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::io::Read;
use std::path::Path;
use std::sync::Mutex;

const KEEP: usize = 100;

fn err(e: &str) -> Value {
    json!({"ok": false, "error": e})
}

fn failed(res: &ExecResult) -> Value {
    json!({"ok": false, "error": "failed", "detail": crate::js::slice(res.stderr.trim(), 400)})
}

fn git(root: &str, args: &[&str], o: &ExecOpts) -> ExecResult {
    exec_git(Path::new(root), args, o)
}

pub fn flagged(root: &str, rel: &str) -> bool {
    git(root, &["ls-files", "-v", "--", rel], &ExecOpts::max(64 * 1024)).stdout.lines().any(|l| l.starts_with(|c: char| c == 'S' || c.is_ascii_lowercase()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Disk {
    Absent,
    Link(std::path::PathBuf),
    File { sha: [u8; 20], len: u64 },
}

fn disk(abs: &str) -> Option<Disk> {
    let path = Path::new(abs);
    let meta = match std::fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Disk::Absent),
        Err(_) => return None,
    };
    if meta.file_type().is_symlink() {
        return std::fs::read_link(path).ok().map(Disk::Link);
    }
    if !meta.is_file() {
        return None;
    }
    let mut file = std::fs::File::open(path).ok()?;
    let mut sha = Sha1::new();
    let mut buf = [0u8; 32 * 1024];
    let mut len = 0u64;
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            return Some(Disk::File { sha: sha.finalize().into(), len });
        }
        sha.update(&buf[..n]);
        len += n as u64;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Shot {
    head: String,
    committed: String,
    index: String,
    disk: Disk,
}

fn shot(root: &str, rel: &str, abs: &str) -> Option<Shot> {
    let line = |args: &[&str]| git(root, args, &ExecOpts::max(64 * 1024)).stdout.trim().to_string();
    let index = git(root, &["ls-files", "-s", "-z", "--", rel], &ExecOpts::max(64 * 1024));
    if !index.ok() {
        return None;
    }
    Some(Shot { head: line(&["symbolic-ref", "-q", "HEAD"]), committed: line(&["rev-parse", "--verify", "-q", &format!("HEAD:{rel}")]), index: index.stdout, disk: disk(abs)? })
}

pub struct Before {
    shot: Shot,
    blob: Option<String>,
}

pub fn before(root: &str, rel: &str, abs: &str) -> Option<Before> {
    let shot = shot(root, rel, abs)?;
    let blob = match &shot.disk {
        Disk::File { .. } => {
            let res = git(root, &["hash-object", "-w", "--no-filters", "--", rel], &ExecOpts::timeout(60_000));
            Some(res.stdout.trim().to_string()).filter(|s| res.ok() && !s.is_empty()).map(Some)?
        }
        _ => None,
    };
    Some(Before { shot, blob })
}

struct Entry {
    root: String,
    rel: String,
    before: Before,
    after: Shot,
}

#[derive(Default)]
pub struct TakeLog {
    entries: Mutex<Vec<Entry>>,
}

impl TakeLog {
    pub fn record(&self, root: &str, rel: &str, abs: &str, before: Before) {
        let after = shot(root, rel, abs);
        let mut list = self.entries.lock().unwrap();
        let key = root_key(root);
        list.retain(|e| e.root != key || e.rel != rel);
        let Some(after) = after else { return };
        list.push(Entry { root: key, rel: rel.to_string(), before, after });
        if list.len() > KEEP {
            list.remove(0);
        }
    }

    pub fn undo(&self, root: &str, rel: &Value, confirm: &dyn Fn(&str) -> bool) -> Value {
        let Some(safe) = safe_repo_path(root, rel) else { return err("denied") };
        let key = root_key(root);
        let after = {
            let list = self.entries.lock().unwrap();
            let Some(e) = list.iter().find(|e| e.root == key && e.rel == safe.rel) else { return err("unknown") };
            e.after.clone()
        };
        let untouched = || !flagged(root, &safe.rel) && shot(root, &safe.rel, &safe.abs).as_ref() == Some(&after);
        if !untouched() {
            return err("changed");
        }
        if !confirm(&safe.rel) {
            return err("cancelled");
        }
        let mut list = self.entries.lock().unwrap();
        let Some(at) = list.iter().position(|e| e.root == key && e.rel == safe.rel && e.after == after) else { return err("changed") };
        if !untouched() {
            return err("changed");
        }
        let res = put_back(root, &safe.rel, &safe.abs, &list[at].before);
        if res["ok"] == json!(true) {
            list.remove(at);
        }
        res
    }
}

fn put_back(root: &str, rel: &str, abs: &str, before: &Before) -> Value {
    if before.shot.disk == Disk::Absent {
        let res = git(root, &["rm", "-f", "-q", "--", rel], &ExecOpts::timeout(30_000));
        return if res.ok() { json!({"ok": true}) } else { failed(&res) };
    }
    let raw = match (&before.shot.disk, &before.blob) {
        (Disk::File { len, .. }, Some(blob)) => {
            let mut o = ExecOpts::timeout(60_000).with_max(*len as usize + 1);
            o.binary = true;
            let res = git(root, &["cat-file", "blob", blob], &o);
            match res.bytes.clone().filter(|b| res.ok() && b.len() as u64 == *len) {
                Some(b) => Some(b),
                None => return failed(&res),
            }
        }
        _ => None,
    };
    let res = git(root, &["restore", "--source=HEAD", "--staged", "--worktree", "--", rel], &ExecOpts::timeout(30_000));
    if !res.ok() {
        return failed(&res);
    }
    if let Some(raw) = raw.filter(|_| disk(abs).as_ref() != Some(&before.shot.disk)) {
        if let Err(e) = std::fs::write(abs, raw) {
            return json!({"ok": false, "error": "failed", "detail": e.to_string()});
        }
        let mut entry = before.shot.index.split([' ', '\t']);
        if let (Some(mode), Some(blob)) = (entry.next(), entry.next()) {
            let res = git(root, &["update-index", "--cacheinfo", mode, blob, rel], &ExecOpts::timeout(30_000));
            if !res.ok() {
                return failed(&res);
            }
        }
    }
    json!({"ok": true})
}

#[cfg(test)]
#[path = "take_undo_tests.rs"]
mod tests;
