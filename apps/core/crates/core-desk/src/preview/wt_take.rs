use super::checkpoints_wt::{file_hash, hex_sha1, ABSENT};
use super::exec::ExecOpts;
use super::paths::safe_repo_path;
use super::worktrees::{err, err_d, git, known_branch};
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const MAX_UNDO_BYTES: u64 = 16 * 1024 * 1024;

pub type Entry = Option<(String, String)>;

pub struct Before {
    pub bytes: Vec<u8>,
    pub perms: std::fs::Permissions,
}

pub struct Taken {
    pub root: String,
    pub rel: String,
    pub abs: String,
    pub before: Option<Before>,
    pub index_before: Entry,
    pub made: Vec<PathBuf>,
    pub after: String,
    pub index_after: Entry,
    pub pin: [String; 2],
}

impl Taken {
    pub fn size(&self) -> usize {
        self.before.as_ref().map(|b| b.bytes.len()).unwrap_or(0)
    }

    pub fn before_hash(&self) -> String {
        self.before.as_ref().map(|b| hex_sha1(&b.bytes)).unwrap_or_else(|| ABSENT.to_string())
    }
}

pub fn plain_rel(rel: &str) -> bool {
    rel.split('/').all(|s| !s.is_empty() && s != ".")
}

pub struct Seen {
    hash: Result<Option<String>, &'static str>,
    index: Result<Entry, Value>,
}

impl Seen {
    pub fn of(root: &str, rel: &str, abs: &str) -> Seen {
        Seen { hash: file_hash(abs), index: index_entry(root, rel) }
    }

    pub fn holds(&self, root: &str, rel: &str, abs: &str) -> bool {
        self.hash.is_ok() && self.index.is_ok() && Seen::of(root, rel, abs).hash == self.hash && index_entry(root, rel) == self.index
    }
}

fn z_entries<'a>(out: &'a str, rel: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    out.split('\0').filter_map(move |e| {
        let (head, path) = e.split_once('\t').or_else(|| e.split_once(' '))?;
        (path == rel).then_some(head)
    })
}

pub fn flag_blocker(root: &str, rel: &str) -> Option<Value> {
    let res = git(root, &["ls-files", "-v", "-z", "--", rel], &ExecOpts::max(256 * 1024));
    if !res.ok() {
        return Some(err_d("failed", &res.stderr));
    }
    let tag = z_entries(&res.stdout, rel).next()?.chars().next()?;
    if tag == 'S' || tag == 's' {
        return Some(err("skip-worktree"));
    }
    tag.is_ascii_lowercase().then(|| err("assume-unchanged"))
}

pub fn index_entry(root: &str, rel: &str) -> Result<Entry, Value> {
    let res = git(root, &["ls-files", "-s", "-z", "--", rel], &ExecOpts::max(256 * 1024));
    if !res.ok() {
        return Err(err_d("failed", &res.stderr));
    }
    let entry = z_entries(&res.stdout, rel).find_map(|head| {
        let parts: Vec<&str> = head.split(' ').collect();
        (parts.len() == 3 && parts[2] == "0").then(|| (parts[0].to_string(), parts[1].to_string()))
    });
    Ok(entry)
}

pub fn pin(root: &str, rel: &str) -> [String; 2] {
    let head = git(root, &["symbolic-ref", "-q", "HEAD"], &ExecOpts::max(4096)).stdout;
    let blob = git(root, &["rev-parse", "--verify", "-q", &format!("HEAD:{rel}")], &ExecOpts::max(4096)).stdout;
    [head, blob]
}

fn tracked(root: &str, rel: &str) -> bool {
    git(root, &["ls-files", "--error-unmatch", "--", rel], &ExecOpts::max(4096)).ok()
}

fn take_blocker(root: &str, rel: &str, abs: &str) -> Option<Value> {
    if let Some(e) = flag_blocker(root, rel) {
        return Some(e);
    }
    let dirty = git(root, &["status", "--porcelain", "--untracked-files=all", "--", rel], &ExecOpts::timeout(20_000));
    if !dirty.ok() {
        return Some(err_d("failed", &dirty.stderr));
    }
    let abs = Path::new(abs);
    let unseen = !tracked(root, rel) && abs.symlink_metadata().is_ok();
    let shadowed = Path::new(rel).ancestors().skip(1).filter(|p| !p.as_os_str().is_empty()).any(|p| std::fs::symlink_metadata(Path::new(root).join(p)).is_ok_and(|m| !m.is_dir()));
    (!dirty.stdout.trim().is_empty() || unseen || shadowed || abs.symlink_metadata().is_ok_and(|m| m.is_dir())).then(|| err("dirty"))
}

fn missing_dirs(root: &str, rel: &str) -> Vec<PathBuf> {
    Path::new(rel).ancestors().skip(1).filter(|p| !p.as_os_str().is_empty()).map(|p| Path::new(root).join(p)).filter(|p| p.symlink_metadata().is_err()).collect()
}

fn snapshot(abs: &str) -> Result<Option<Before>, ()> {
    let meta = match std::fs::symlink_metadata(abs) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
        Ok(m) => m,
    };
    if !meta.is_file() {
        return Err(());
    }
    let file = std::fs::File::open(abs).map_err(|_| ())?;
    let mut bytes = Vec::new();
    file.take(MAX_UNDO_BYTES + 1).read_to_end(&mut bytes).map_err(|_| ())?;
    if bytes.len() as u64 > MAX_UNDO_BYTES {
        return Err(());
    }
    Ok(Some(Before { bytes, perms: meta.permissions() }))
}

pub type Confirm<'a> = &'a dyn Fn(&str, &[String], &str, &str) -> bool;

pub fn take(root: &str, from: &Value, rel: &Value, delete: bool, confirm: Confirm) -> (Value, Option<Taken>) {
    let from = known_branch(root, from);
    let safe = safe_repo_path(root, rel);
    let (Some(from), Some(safe)) = (from, safe.filter(|s| plain_rel(&s.rel))) else { return (err("unknown"), None) };
    let spec = format!("refs/heads/{from}:{}", safe.rel);
    let present = git(root, &["cat-file", "-e", &spec], &ExecOpts::max(1024)).ok();
    let removing = !present && delete && tracked(root, &safe.rel);
    if !present && !removing {
        return (err("missing"), None);
    }
    let rev = |s: &str| git(root, &["rev-parse", "--verify", "-q", s], &ExecOpts::max(4096)).stdout;
    let pinned = || (pin(root, &safe.rel), rev(&spec));
    let first = pinned();
    if let Some(e) = take_blocker(root, &safe.rel, &safe.abs) {
        return (e, None);
    }
    let (kind, cmd) = if removing { ("takedelete", format!("git rm -- {}", safe.rel)) } else { ("take", format!("git checkout {from} -- {}", safe.rel)) };
    let cmds = vec![format!("cd {root}"), cmd];
    if !confirm(kind, &cmds, &from, &safe.rel) {
        return (err("cancelled"), None);
    }
    if let Some(e) = take_blocker(root, &safe.rel, &safe.abs) {
        return (e, None);
    }
    if pinned() != first {
        return (err("stale"), None);
    }
    let seen = Seen::of(root, &safe.rel, &safe.abs);
    let before = snapshot(&safe.abs);
    let index_before = index_entry(root, &safe.rel);
    let made = missing_dirs(root, &safe.rel);
    let same_bytes = match (&before, &seen.hash) {
        (Ok(Some(b)), Ok(Some(h))) => hex_sha1(&b.bytes) == *h,
        _ => true,
    };
    if !same_bytes || !seen.holds(root, &safe.rel, &safe.abs) || index_before != seen.index {
        return (err("dirty"), None);
    }
    let r = format!("refs/heads/{from}");
    let res = if removing { git(root, &["rm", "-q", "--", &safe.rel], &ExecOpts::timeout(30_000)) } else { git(root, &["checkout", &r, "--", &safe.rel], &ExecOpts::timeout(30_000)) };
    if !res.ok() {
        return (err_d("failed", &res.stderr), None);
    }
    let after = file_hash(&safe.abs);
    let index_after = index_entry(root, &safe.rel);
    let taken = match (before, index_before, after, index_after) {
        (Ok(before), Ok(index_before), Ok(Some(after)), Ok(index_after)) => {
            Some(Taken { root: root.to_string(), rel: safe.rel.clone(), abs: safe.abs.clone(), before, index_before, made, after, index_after, pin: first.0 })
        }
        _ => None,
    };
    (json!({"ok": true}), taken)
}

#[cfg(test)]
#[path = "worktrees_take_tests.rs"]
pub(crate) mod tests;
