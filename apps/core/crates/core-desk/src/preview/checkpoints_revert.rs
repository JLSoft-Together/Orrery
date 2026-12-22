use super::changes::hunk_patch_for;
use super::checkpoints::{err, CheckpointStore};
use super::checkpoints_wt::{file_hash, hex_sha1, refuse_if_changed};
use super::hunk_apply;
use super::paths::safe_repo_path;
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

const MAX_REVERT_BYTES: u64 = 256 * 1024 * 1024;
const MAX_HASH_BYTES: u64 = 32 * 1024 * 1024;
const REF_TRIES: usize = 6;

fn stale(why: &str) -> Value {
    json!({"ok": false, "error": "stale", "detail": why})
}

fn temp_sibling(abs: &Path) -> std::path::PathBuf {
    let name = abs.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    abs.with_file_name(format!(".{name}.orrery-revert-{}-{nanos}", std::process::id()))
}

fn replace_atomically(abs: &Path, bytes: &[u8], perms: std::fs::Permissions) -> Result<(), String> {
    let tmp = temp_sibling(abs);
    let written = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::set_permissions(&tmp, perms)?;
        std::fs::rename(&tmp, abs)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}

pub(super) fn revert_file(abs: &str, patch: &str, expect: &Value, before_replace: &dyn Fn()) -> Value {
    let path = Path::new(abs);
    let meta = match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => m,
        _ => {
            if let Some(refused) = refuse_if_changed(abs, expect) {
                return refused;
            }
            return stale("not a regular file");
        }
    };
    let want = match expect {
        Value::Null => None,
        Value::String(s) => Some(s.as_str()),
        _ => return err("denied"),
    };
    if want.is_some() && meta.len() > MAX_HASH_BYTES {
        return err("changed");
    }
    if meta.len() > MAX_REVERT_BYTES {
        return err("failed");
    }
    let Ok(bytes) = std::fs::read(path) else { return err("failed") };
    let hash = hex_sha1(&bytes);
    if want.is_some_and(|w| w != hash) {
        return err("changed");
    }
    let Some(next) = hunk_apply::revert(&bytes, patch) else { return stale("hunk does not match the file") };
    before_replace();
    if file_hash(abs) != Ok(Some(hash)) {
        return err("changed");
    }
    match replace_atomically(path, &next, meta.permissions()) {
        Ok(()) => json!({"ok": true}),
        Err(e) => json!({"ok": false, "error": "failed", "detail": super::checkpoints::detail(&e)}),
    }
}

impl CheckpointStore {
    pub fn revert_hunk(&self, root: &str, rel: &Value, patch: &Value, expect: &Value) -> Value {
        let Some(safe) = safe_repo_path(root, rel) else { return err("denied") };
        let Some(text) = hunk_patch_for(&safe.rel, patch) else { return err("denied") };
        let Some(_busy) = self.enter(root) else { return err("busy") };
        revert_file(&safe.abs, &text, expect, &|| {})
    }

    fn highest_seq(&self, root: &str) -> u64 {
        let res = self.git(root, &["for-each-ref", "--format=%(refname)", "refs/cp/"], 15_000);
        res.stdout.lines().filter_map(|l| l.strip_prefix("refs/cp/")).filter_map(|n| n.parse::<u64>().ok()).max().unwrap_or(0)
    }

    pub(super) fn create_ref(&self, root: &str, id: &str, next: &mut dyn FnMut() -> u64) -> Result<String, String> {
        let mut floor = 0u64;
        let mut last = String::new();
        for _ in 0..REF_TRIES {
            let name = format!("refs/cp/{:013}", next().max(floor));
            let res = self.git(root, &["update-ref", &name, id, ""], 60_000);
            if res.ok() {
                return Ok(name);
            }
            last = res.stderr;
            floor = self.highest_seq(root) + 1;
        }
        Err(last)
    }
}

#[cfg(test)]
#[path = "checkpoints_revert_tests.rs"]
mod tests;
