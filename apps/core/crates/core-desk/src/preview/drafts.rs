use super::files::{decode_utf8, random_hex, real_roots, rename_retry};
use super::gate::denied;
use super::history::sha1_hex;
use super::ipc_files::{history_on, write_roots, MODULE};
use super::paths::{dirname, is_absolute, real_or_null, resolve_str, root_key, root_of};
use crate::util::{basename, mtime_ms, now_ms};
use crate::{arg, Desk, DeskEnv};
use core_store::secret::is_secret_path;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const DRAFT_MAX_BYTES: usize = 2 * 1024 * 1024;
pub const DRAFT_KEEP: usize = 50;
pub const DRAFT_MAX_AGE_MS: f64 = 14.0 * 24.0 * 60.0 * 60.0 * 1000.0;
pub const DRAFT_SEEN_GRACE_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;
const MAX_DISK_BYTES: u64 = 8 * 1024 * 1024;
const MAX_STORED_BYTES: u64 = 16 * 1024 * 1024;

fn fail(error: &str) -> Value {
    json!({"ok": false, "error": error})
}

fn field<'a>(req: &'a Value, key: &str) -> &'a str {
    req.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn number(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn owner_of(req: &Value) -> Option<&str> {
    Some(field(req, "owner")).filter(|o| o.len() == 16 && o.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

fn owners(req: &Value, key: &str) -> Vec<String> {
    req.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

fn owner_in(name: &str) -> Option<&str> {
    name.strip_suffix(".json")?.rsplit_once('-').map(|(_, o)| o)
}

fn age_of(file: &Path, now: f64) -> Option<f64> {
    std::fs::metadata(file).ok().filter(|m| m.is_file()).map(|m| now - mtime_ms(&m))
}

fn real_of(path: &str) -> Option<String> {
    if path.len() > 4096 || !is_absolute(path) {
        return None;
    }
    if let Some(real) = real_or_null(path) {
        return Some(real);
    }
    let full = resolve_str(path);
    let parent = dirname(&full);
    Some(match real_or_null(&parent) {
        Some(p) => Path::new(&p).join(basename(&full)).to_string_lossy().into_owned(),
        None => full,
    })
}

fn inside(real: &str, roots: &[String]) -> bool {
    let mut all = real_roots(roots);
    if real_or_null(real).is_none() {
        all.extend(roots.iter().cloned());
    }
    root_of(real, &all).is_some() && !Path::new(real).is_dir()
}

fn mark(text: &str) -> String {
    sha1_hex(&text.trim_start_matches('\u{feff}').replace('\r', ""))
}

enum Disk {
    Missing,
    Unreadable,
    Text(String, f64),
}

fn disk_of(real: &str) -> Disk {
    let Ok(meta) = std::fs::metadata(real) else { return Disk::Missing };
    if !meta.is_file() || meta.len() > MAX_DISK_BYTES {
        return Disk::Unreadable;
    }
    match std::fs::read(real).ok().and_then(|b| decode_utf8(&b)) {
        Some(text) => Disk::Text(mark(&text), mtime_ms(&meta)),
        None => Disk::Unreadable,
    }
}

fn private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn private_write(target: &Path, bytes: &[u8]) -> bool {
    let mut temp = target.as_os_str().to_owned();
    temp.push(format!(".{}.tmp", random_hex(4)));
    let temp = PathBuf::from(temp);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let written = opts.open(&temp).and_then(|mut f| f.write_all(bytes));
    let done = written.is_ok() && rename_retry(&temp, target, 5).is_ok();
    if !done {
        let _ = std::fs::remove_file(&temp);
    }
    done
}

fn load(file: &Path) -> Option<Value> {
    std::fs::metadata(file).ok().filter(|m| m.is_file() && m.len() <= MAX_STORED_BYTES)?;
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

pub struct DraftStore {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl DraftStore {
    pub fn new(data_dir: PathBuf) -> Self {
        DraftStore { dir: data_dir.join("drafts"), lock: Mutex::new(()) }
    }

    fn prefix(real: &str) -> String {
        sha1_hex(&root_key(real))
    }

    pub fn file_of(&self, real: &str, owner: &str) -> PathBuf {
        self.dir.join(format!("{}-{owner}.json", Self::prefix(real)))
    }

    pub fn write(&self, req: &Value, roots: &[String]) -> Value {
        self.write_at(req, roots, now_ms())
    }

    fn write_at(&self, req: &Value, roots: &[String], now: f64) -> Value {
        let (Some(owner), Some(text)) = (owner_of(req), req.get("text").and_then(Value::as_str)) else { return fail("denied") };
        let path = field(req, "path");
        let Some(real) = real_of(path).filter(|r| inside(r, roots)) else { return fail("denied") };
        if is_secret_path(&real) || is_secret_path(path) {
            return fail("secret");
        }
        if text.len() > DRAFT_MAX_BYTES {
            return fail("too-large");
        }
        let _g = self.lock.lock().unwrap();
        if private_dir(&self.dir).is_err() {
            return fail("failed");
        }
        let target = self.file_of(&real, owner);
        let old = load(&target);
        let seq = number(req, "seq");
        if old.as_ref().is_some_and(|o| number(o, "seq") > seq) {
            return fail("stale");
        }
        let base_mtime = number(req, "baseMtime");
        let base_hash = match disk_of(&real) {
            Disk::Text(hash, mtime) if (mtime - base_mtime).abs() <= 0.5 => hash,
            _ => old.as_ref().filter(|o| (number(o, "baseMtime") - base_mtime).abs() <= 0.5).map(|o| field(o, "baseHash").to_owned()).unwrap_or_default(),
        };
        let root = field(req, "root");
        let stored = json!({"path": real, "root": root, "owner": owner, "time": now as u64, "seq": seq, "baseMtime": base_mtime, "baseHash": base_hash, "text": text});
        if !private_write(&target, stored.to_string().as_bytes()) {
            return fail("failed");
        }
        let _ = std::fs::remove_file(target.with_extension("seen"));
        if req.get("exit").and_then(Value::as_bool) != Some(true) {
            let mut live = owners(req, "live");
            live.push(owner.to_owned());
            self.prune(now, &live);
        }
        json!({"ok": true})
    }

    fn names(&self) -> Vec<String> {
        crate::fs_tree::read_names(&self.dir)
    }

    fn drop_draft(file: &Path) -> std::io::Result<()> {
        std::fs::remove_file(file)?;
        let _ = std::fs::remove_file(file.with_extension("seen"));
        Ok(())
    }

    fn prune(&self, now: f64, live: &[String]) {
        let mut total = 0usize;
        let mut spare = Vec::new();
        for name in self.names() {
            let file = self.dir.join(&name);
            let Some(age) = age_of(&file, now) else { continue };
            let Some(owner) = owner_in(&name) else {
                let orphan = name.ends_with(".seen") && !file.with_extension("json").exists();
                if orphan || (name.ends_with(".tmp") && age > DRAFT_MAX_AGE_MS) {
                    let _ = std::fs::remove_file(&file);
                }
                continue;
            };
            if live.iter().any(|o| o == owner) {
                total += 1;
                continue;
            }
            let seen = age_of(&file.with_extension("seen"), now);
            if age > DRAFT_MAX_AGE_MS && seen.is_some_and(|s| s > DRAFT_SEEN_GRACE_MS) {
                let _ = Self::drop_draft(&file);
                continue;
            }
            total += 1;
            spare.push((seen.is_none(), age, file));
        }
        spare.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        for (_, _, file) in spare.into_iter().take(total.saturating_sub(DRAFT_KEEP)) {
            let _ = Self::drop_draft(&file);
        }
    }

    pub fn list(&self, req: &Value, roots: &[String]) -> Value {
        self.list_at(req, roots, now_ms())
    }

    fn list_at(&self, req: &Value, roots: &[String], now: f64) -> Value {
        let only = match req.get("path").and_then(Value::as_str) {
            Some(p) => match real_of(p).filter(|r| inside(r, roots)) {
                Some(real) => Some(real),
                None => return fail("denied"),
            },
            None => None,
        };
        let (live, seen) = (owners(req, "live"), owners(req, "seen"));
        let _g = self.lock.lock().unwrap();
        let disk = only.as_deref().map(disk_of);
        let prefix = only.as_deref().map(Self::prefix);
        let ours = |name: &String| owner_in(name).is_some() && prefix.as_deref().is_none_or(|p| name.starts_with(p));
        for name in self.names().into_iter().filter(|n| ours(n)) {
            let marker = self.dir.join(&name).with_extension("seen");
            if !marker.exists() && owner_in(&name).is_some_and(|o| seen.iter().any(|s| s == o) && !live.iter().any(|l| l == o)) {
                private_write(&marker, b"");
            }
        }
        self.prune(now, &live);
        let mut rows = Vec::new();
        for name in self.names().into_iter().filter(|n| ours(n)) {
            let file = self.dir.join(&name);
            let Some(v) = load(&file) else { continue };
            let text = field(&v, "text");
            let mut row = json!({"path": field(&v, "path"), "root": field(&v, "root"), "owner": field(&v, "owner"), "time": number(&v, "time") as u64, "seq": number(&v, "seq") as u64, "baseMtime": number(&v, "baseMtime"), "size": text.len()});
            match &disk {
                Some(Disk::Text(hash, _)) if *hash == mark(text) => {
                    if !live.iter().any(|o| o == field(&v, "owner")) {
                        let _ = Self::drop_draft(&file);
                    }
                    continue;
                }
                Some(Disk::Text(hash, _)) => row["changed"] = json!(hash != field(&v, "baseHash")),
                Some(Disk::Unreadable) => row["changed"] = json!(true),
                Some(Disk::Missing) => row["missing"] = json!(true),
                None => {}
            }
            rows.push(row);
        }
        rows.sort_by(|a, b| number(b, "time").total_cmp(&number(a, "time")));
        json!({"ok": true, "drafts": rows})
    }

    pub fn read(&self, req: &Value, roots: &[String]) -> Value {
        let Some(owner) = owner_of(req) else { return fail("denied") };
        let Some(real) = real_of(field(req, "path")).filter(|r| inside(r, roots)) else { return fail("denied") };
        let _g = self.lock.lock().unwrap();
        let Some(v) = load(&self.file_of(&real, owner)) else { return fail("missing") };
        json!({"ok": true, "text": field(&v, "text"), "time": number(&v, "time") as u64})
    }

    pub fn delete(&self, req: &Value) -> Value {
        let Some(owner) = owner_of(req) else { return fail("denied") };
        let Some(real) = real_of(field(req, "path")) else { return fail("denied") };
        let _g = self.lock.lock().unwrap();
        let file = self.file_of(&real, owner);
        if load(&file).is_some_and(|o| number(&o, "seq") > number(req, "seq")) {
            return fail("stale");
        }
        match Self::drop_draft(&file) {
            Ok(()) => json!({"ok": true}),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => json!({"ok": true}),
            Err(_) => fail("failed"),
        }
    }
}

pub(super) fn register(desk: &mut Desk, env: &DeskEnv) {
    let store = Arc::new(DraftStore::new(env.data_dir.clone()));
    let s = store.clone();
    desk.on(MODULE, "ccm:draft-write", move |ctx, args| {
        if !history_on(ctx) {
            return Ok(denied());
        }
        Ok(s.write(arg(args, 0), &write_roots(ctx)))
    });
    let s = store.clone();
    desk.on(MODULE, "ccm:draft-list", move |ctx, args| {
        if !history_on(ctx) {
            return Ok(denied());
        }
        Ok(s.list(arg(args, 0), &write_roots(ctx)))
    });
    let s = store.clone();
    desk.on(MODULE, "ccm:draft-read", move |ctx, args| {
        if !history_on(ctx) {
            return Ok(denied());
        }
        Ok(s.read(arg(args, 0), &write_roots(ctx)))
    });
    desk.on(MODULE, "ccm:draft-delete", move |ctx, args| {
        if !history_on(ctx) {
            return Ok(denied());
        }
        Ok(store.delete(arg(args, 0)))
    });
}

#[cfg(test)]
#[path = "drafts_tests.rs"]
mod tests;
