use super::branches;
use super::exec::{exec_git, ExecOpts};
use super::gate::{self, denied};
use super::ipc_git::MODULE;
use super::{commit, secrets};
use crate::{arg, Ctx, Desk, DeskError};
use serde_json::{json, Value};
use std::path::Path;

pub const PUSH_CHECK: &str = "desk:git-push-check";
pub const PUSH_PINNED: &str = "desk:git-push-pinned";
pub const COMMIT_CHECK: &str = "desk:git-commit-check";
pub const COMMIT_PINNED: &str = "desk:git-commit-pinned";
const TRIES: usize = 3;

fn field<'a>(req: &'a Value, key: &str) -> &'a Value {
    req.get(key).unwrap_or(&Value::Null)
}

fn stale() -> Value {
    json!({"ok": false, "error": "stale"})
}

fn target_print(root: &str, remote: &Value) -> Option<String> {
    let name = remote.as_str().filter(|r| !r.is_empty() && !r.starts_with('-'))?;
    let res = exec_git(Path::new(root), &["remote", "get-url", "--push", "--all", name], &ExecOpts::timeout(20_000));
    res.ok().then(|| commit::digest(&res.stdout))
}

fn without(req: &Value, keys: &[&str]) -> Value {
    let mut out = req.as_object().cloned().unwrap_or_default();
    for k in keys {
        out.remove(*k);
    }
    Value::Object(out)
}

pub fn check_staged(root: &str, mut scan: impl FnMut() -> Option<Value>) -> Value {
    for _ in 0..TRIES {
        let Some(tree) = commit::staged_print(root) else { return json!({"ok": false, "error": "failed"}) };
        let stop = scan();
        if commit::staged_print(root).as_ref() != Some(&tree) {
            continue;
        }
        let mut out = stop.unwrap_or_else(|| json!({"ok": true}));
        out["tree"] = json!(tree);
        return out;
    }
    stale()
}

fn push_check(ctx: &Ctx, req: &Value) -> Value {
    let Some(repo) = gate::repo_of(ctx, field(req, "root")) else { return denied() };
    let Some(head) = branches::push_head(&repo, field(req, "ref")) else { return denied() };
    if field(req, "head") != &json!(head.hash) {
        return stale();
    }
    let Some(target) = target_print(&repo, field(req, "remote")) else { return json!({"ok": false, "error": "invalid"}) };
    let stop = if field(req, "scan") == &json!(true) { secrets::blocked(&secrets::scan_push_strict(&repo, Some(&head), field(req, "remote"), field(req, "branch"))) } else { None };
    let mut out = stop.unwrap_or_else(|| json!({"ok": true}));
    out["target"] = json!(target);
    out
}

pub fn register(desk: &mut Desk) {
    let (push, write) = (desk.caller(), desk.caller());
    desk.on(MODULE, PUSH_CHECK, |ctx, args| Ok(push_check(ctx, arg(args, 0))));
    desk.on(MODULE, PUSH_PINNED, move |ctx, args| {
        let req = arg(args, 0);
        let Some(repo) = gate::repo_of(ctx, field(req, "root")) else { return Ok(denied()) };
        if !field(req, "head").is_string() || target_print(&repo, field(req, "remote")).map(Value::from).as_ref() != Some(field(req, "target")) {
            return Ok(stale());
        }
        push.call(ctx, "ccm:git-push", json!([without(req, &["scan", "target"])]))
    });
    desk.on(MODULE, COMMIT_CHECK, |ctx, args| {
        let req = arg(args, 0);
        let Some(repo) = gate::repo_of(ctx, field(req, "root")) else { return Ok(denied()) };
        let scan = field(req, "scan") == &json!(true);
        Ok(check_staged(&repo, || if scan { secrets::blocked(&secrets::scan_staged_strict(&repo)) } else { None }))
    });
    desk.on(MODULE, COMMIT_PINNED, move |ctx, args| -> Result<Value, DeskError> {
        let req = arg(args, 0);
        let Some(repo) = gate::repo_of(ctx, field(req, "root")) else { return Ok(denied()) };
        if commit::staged_print(&repo).map(Value::from).as_ref() != Some(field(req, "tree")) {
            return Ok(stale());
        }
        let mut out = write.call(ctx, "ccm:git-commit", json!([without(req, &["scan", "tree"])]))?;
        if out["ok"] == json!(true) {
            out["next"] = out["hash"].as_str().filter(|h| !h.is_empty()).map(commit::clean_print).into();
        }
        Ok(out)
    });
}

#[cfg(test)]
#[path = "ipc_guard_tests.rs"]
mod tests;
