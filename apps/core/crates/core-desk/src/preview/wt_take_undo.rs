use super::atomic_file::replace_atomically;
use super::checkpoints_wt::file_hash;
use super::exec::ExecOpts;
use super::worktrees::{err, err_d, git};
use super::wt_take::{index_entry, pin, Taken};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;

const MAX_RECORDS: usize = 32;
const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;

#[derive(Default)]
pub struct TakeUndo {
    inner: Mutex<(u64, Vec<(String, Taken)>)>,
}

pub type Remove<'a> = &'a dyn Fn(&str) -> Result<(), String>;

impl TakeUndo {
    pub fn remember(&self, taken: Taken) -> String {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.0 += 1;
        let token = format!("take-{}", g.0);
        g.1.retain(|(_, t)| !(t.root == taken.root && t.rel == taken.rel));
        g.1.push((token.clone(), taken));
        while g.1.len() > MAX_RECORDS || g.1.iter().map(|(_, t)| t.size()).sum::<usize>() > MAX_TOTAL_BYTES {
            g.1.remove(0);
        }
        token
    }

    pub fn undo(&self, root: &str, token: &Value, remove: Remove) -> Value {
        let Some(token) = token.as_str() else { return err("denied") };
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let Some(ix) = g.1.iter().position(|(k, t)| k == token && t.root == root) else { return err("expired") };
        let res = restore(&g.1[ix].1, remove);
        if res["ok"] == json!(true) {
            g.1.remove(ix);
        }
        res
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).1.len()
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
    if pin(&t.root, &t.rel) != t.pin {
        return err_d("stale", "HEAD moved since the take");
    }
    match index_entry(&t.root, &t.rel) {
        Ok(e) if e == t.index_after => {}
        Ok(_) => return err("changed"),
        Err(v) => return v,
    }
    if let Some(refused) = unchanged(t) {
        return refused;
    }
    let path = Path::new(&t.abs);
    match &t.before {
        Some(b) => {
            if let Some(parent) = path.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    return err_d("failed", &e.to_string());
                }
            }
            if let Some(refused) = unchanged(t) {
                return refused;
            }
            if let Err(e) = replace_atomically(path, &b.bytes, b.perms.clone()) {
                return err_d("failed", &e);
            }
        }
        None => {
            if let Err(e) = remove(&t.abs) {
                return err_d("failed", &e);
            }
            for d in &t.made {
                let _ = std::fs::remove_dir(d);
            }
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

#[cfg(test)]
#[path = "wt_take_undo_tests.rs"]
mod tests;
