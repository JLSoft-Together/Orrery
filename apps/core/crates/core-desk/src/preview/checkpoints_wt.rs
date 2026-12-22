use super::changes::MAX_DIFF_BYTES;
use super::checkpoints::{detail, err, CheckpointStore};
use super::exec::exec_git;
use super::paths::safe_repo_path;
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::path::Path;

pub const WORKTREE: &str = "worktree";
pub const ABSENT: &str = "absent";
const MAX_HASH_BYTES: u64 = 32 * 1024 * 1024;

pub fn is_worktree(to: &Value) -> bool {
    to.as_str() == Some(WORKTREE)
}

pub fn file_hash(abs: &str) -> Result<Option<String>, &'static str> {
    let path = Path::new(abs);
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Some(ABSENT.into())),
        Err(_) => return Err("failed"),
        Ok(m) if m.len() > MAX_HASH_BYTES => return Ok(None),
        Ok(_) => {}
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Some(ABSENT.into())),
        Err(_) => return Err("failed"),
    };
    Ok(Some(Sha1::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect()))
}

pub fn refuse_if_changed(abs: &str, expect: &Value) -> Option<Value> {
    match expect {
        Value::Null => None,
        Value::String(want) => match file_hash(abs) {
            Ok(Some(now)) if &now == want => None,
            Ok(_) => Some(err("changed")),
            Err(code) => Some(err(code)),
        },
        _ => Some(err("denied")),
    }
}

impl CheckpointStore {
    pub fn file_diff_worktree(&self, root: &str, from: &Value, rel: &Value) -> Value {
        let from = self.known(root, from);
        let safe = safe_repo_path(root, rel);
        let (Some(from), Some(safe)) = (from, safe) else { return err("unknown") };
        let Some(_busy) = self.enter(root) else { return err("busy") };
        let hash = match file_hash(&safe.abs) {
            Ok(Some(h)) => h,
            Ok(None) => return json!({"ok": true, "text": "", "tooLarge": true}),
            Err(code) => return err(code),
        };
        self.git(root, &["add", "-A", "--", &safe.rel], 60_000);
        let o = self.opts(root, 20_000, None).with_max(MAX_DIFF_BYTES);
        let res = exec_git(Path::new(root), &["diff", "--cached", "--no-ext-diff", "--no-textconv", "--no-renames", &from, "--", &safe.rel], &o);
        if res.truncated {
            return json!({"ok": true, "text": "", "tooLarge": true});
        }
        if !res.ok() {
            return json!({"ok": false, "error": "failed", "detail": detail(&res.stderr)});
        }
        json!({"ok": true, "text": res.stdout, "tooLarge": false, "hash": hash})
    }
}

#[cfg(test)]
#[path = "checkpoints_wt_tests.rs"]
mod tests;
