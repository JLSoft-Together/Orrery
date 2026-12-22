use super::atomic_file::replace_atomically;
use super::checkpoints_wt::file_hash;
use super::exec::ExecOpts;
use super::worktrees::{err, err_d, git};
use super::wt_take::{flag_blocker, index_entry, pin, plain_rel, Taken};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;

const MAX_RECORDS: usize = 32;
const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;

#[derive(Default)]
pub struct TakeUndo {
    inner: Mutex<Vec<(String, Taken)>>,
}

pub type Remove<'a> = &'a dyn Fn(&str) -> Result<(), String>;

fn new_token() -> Option<String> {
    let mut raw = [0u8; 16];
    getrandom::fill(&mut raw).ok()?;
    Some(raw.iter().map(|b| format!("{b:02x}")).collect())
}

impl TakeUndo {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<(String, Taken)>> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn remember(&self, taken: Taken) -> Option<String> {
        let token = new_token()?;
        let mut g = self.lock();
        g.retain(|(_, t)| !(t.root == taken.root && t.rel == taken.rel));
        g.push((token.clone(), taken));
        while g.len() > MAX_RECORDS || g.iter().map(|(_, t)| t.size()).sum::<usize>() > MAX_TOTAL_BYTES {
            g.remove(0);
        }
        Some(token)
    }

    pub fn undo(&self, root: &str, token: &Value, remove: Remove) -> Value {
        let Some(token) = token.as_str() else { return err("denied") };
        let record = {
            let mut g = self.lock();
            let Some(ix) = g.iter().position(|(k, t)| k == token && t.root == root) else { return err("expired") };
            g.remove(ix)
        };
        let res = restore(&record.1, remove);
        if res["ok"] != json!(true) {
            let mut g = self.lock();
            if !g.iter().any(|(_, t)| t.root == record.1.root && t.rel == record.1.rel) {
                g.push(record);
            }
        }
        res
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn unchanged(t: &Taken) -> Option<Value> {
    match file_hash(&t.abs) {
        Ok(Some(h)) if h == t.after => None,
        Ok(_) => Some(err("changed")),
        Err(code) => Some(err(code)),
    }
}

fn restore(t: &Taken, remove: Remove) -> Value {
    if !plain_rel(&t.rel) {
        return err("denied");
    }
    if pin(&t.root, &t.rel) != t.pin {
        return err_d("stale", "HEAD moved since the take");
    }
    if let Some(e) = flag_blocker(&t.root, &t.rel) {
        return e;
    }
    match index_entry(&t.root, &t.rel) {
        Ok(e) if e == t.index_after => {}
        Ok(_) => return err("changed"),
        Err(v) => return v,
    }
    let pending = match file_hash(&t.abs) {
        Ok(Some(h)) if h == t.after => true,
        Ok(Some(h)) if h == t.before_hash() => false,
        Ok(_) => return err("changed"),
        Err(code) => return err(code),
    };
    if pending {
        if let Some(refused) = put_file_back(t, remove) {
            return refused;
        }
    }
    let res = match &t.index_before {
        Some((mode, oid)) => git(&t.root, &["update-index", "--add", "--cacheinfo", &format!("{mode},{oid},{}", t.rel)], &ExecOpts::timeout(30_000)),
        None => git(&t.root, &["update-index", "--force-remove", "--", &t.rel], &ExecOpts::timeout(30_000)),
    };
    if !res.ok() {
        return err_d("failed", &res.stderr);
    }
    json!({"ok": true})
}

fn put_file_back(t: &Taken, remove: Remove) -> Option<Value> {
    let path = Path::new(&t.abs);
    match &t.before {
        Some(b) => {
            if let Some(parent) = path.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    return Some(err_d("failed", &e.to_string()));
                }
            }
            if let Some(refused) = unchanged(t) {
                return Some(refused);
            }
            if let Err(e) = replace_atomically(path, &b.bytes, b.perms.clone()) {
                return Some(err_d("failed", &e));
            }
        }
        None => {
            if let Err(e) = remove(&t.abs) {
                return Some(err_d("failed", &e));
            }
            for d in &t.made {
                let _ = std::fs::remove_dir(d);
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "wt_take_undo_tests.rs"]
mod tests;
