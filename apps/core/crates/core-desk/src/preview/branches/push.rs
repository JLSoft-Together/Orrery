use super::super::exec::ExecResult;
use super::super::log::{parse_log, ref_ok, LOG_FORMAT};
use super::{check_branch_name, denied, failed, git, invalid, list_remotes, local, net, re, sanitize_git_error, Auth};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;

pub const PUSH_PREVIEW_MAX: usize = 100;

pub struct PushHead {
    pub name: String,
    pub hash: String,
}

pub fn push_head(root: &str, r: &Value) -> Option<PushHead> {
    let s = r.as_str().filter(|s| ref_ok(r) && s.starts_with("refs/heads/"))?;
    let name = &s["refs/heads/".len()..];
    if !check_branch_name(&json!(name)) {
        return None;
    }
    let spec = format!("{s}^{{commit}}");
    let res = git(root, &["rev-parse", "--verify", "-q", &spec], &local());
    let hash = res.stdout.trim().to_string();
    (res.ok() && !hash.is_empty()).then(|| PushHead { name: name.to_string(), hash })
}

fn valid_branch_name(root: &str, name: &Value) -> bool {
    check_branch_name(name) && git(root, &["check-ref-format", "--branch", name.as_str().unwrap_or("")], &local()).ok()
}

fn not_arg(root: &str, target: &str, to: &str) -> (String, bool) {
    let tracking = format!("refs/remotes/{target}/{to}");
    let exists = git(root, &["rev-parse", "--verify", "-q", &format!("{tracking}^{{commit}}")], &local()).ok();
    let not = if exists {
        tracking
    } else if target.contains(['?', '*', '[']) {
        "--remotes".to_string()
    } else {
        format!("--remotes={target}")
    };
    (not, exists)
}

pub fn push_range(root: &str, remote: &Value, branch: &Value) -> Option<String> {
    let remotes = list_remotes(root);
    let target = remote.as_str().filter(|x| remotes.iter().any(|r| r == x))?;
    if !valid_branch_name(root, branch) {
        return None;
    }
    Some(not_arg(root, target, branch.as_str()?).0)
}

pub fn push_preview(root: &str, r: &Value, remote: &Value, branch: &Value) -> Value {
    let Some(PushHead { name: local_name, hash }) = push_head(root, r) else { return denied() };
    let s = r.as_str().unwrap_or("");
    let remotes = list_remotes(root);
    if remotes.is_empty() {
        return json!({"ok": false, "error": "no-remote"});
    }
    let up = git(root, &["for-each-ref", "--format=%(upstream:remotename)%1f%(upstream:remoteref)%1f%(push:remotename)", s], &local());
    let line = up.stdout.trim().to_string();
    let mut it = line.split('\x1f');
    let (up_remote, up_ref, push_remote) = (it.next().unwrap_or(""), it.next().unwrap_or(""), it.next().unwrap_or(""));
    let up_branch = up_ref.strip_prefix("refs/heads/").unwrap_or("");
    let has = |n: &str| remotes.iter().any(|r| r == n);
    let has_upstream = has(up_remote) && !up_branch.is_empty();
    let target: Value = if remote.is_null() {
        json!(if has_upstream {
            up_remote.to_string()
        } else if has(push_remote) {
            push_remote.to_string()
        } else if has("origin") {
            "origin".to_string()
        } else {
            remotes[0].clone()
        })
    } else {
        remote.clone()
    };
    let Some(target) = target.as_str().filter(|t| has(t)).map(String::from) else { return invalid() };
    let to: Value = if branch.is_null() { json!(if has_upstream && target == up_remote { up_branch.to_string() } else { local_name.clone() }) } else { branch.clone() };
    if !valid_branch_name(root, &to) {
        return invalid();
    }
    let to = to.as_str().unwrap_or("").to_string();
    let (not, exists) = not_arg(root, &target, &to);
    let fmt = format!("--format={LOG_FORMAT}");
    let n = (PUSH_PREVIEW_MAX + 1).to_string();
    let log = git(root, &["log", "-z", &fmt, "-n", &n, &hash, "--not", &not, "--"], &local());
    if !log.ok() {
        return json!({"ok": false, "error": if log.timed_out { "timeout" } else { "failed" }, "detail": sanitize_git_error(&log.stderr)});
    }
    let commits = parse_log(&log.stdout);
    let more = commits.len() > PUSH_PREVIEW_MAX;
    json!({
        "ok": true, "head": hash, "local": local_name, "remotes": remotes, "remote": target, "branch": to,
        "upstream": has_upstream && target == up_remote && to == up_branch, "hasUpstream": has_upstream, "exists": exists,
        "commits": commits.into_iter().take(PUSH_PREVIEW_MAX).collect::<Vec<_>>(), "more": more,
    })
}

pub fn push_rejection(stdout: &str) -> Option<Value> {
    static PAREN: OnceLock<Regex> = OnceLock::new();
    let line = stdout.split('\n').map(|l| l.trim_end_matches('\r')).find(|l| l.starts_with("!\t"))?;
    let summary = line.split('\t').nth(2).unwrap_or("");
    if summary.to_lowercase().contains("remote rejected") {
        let inner = re(&PAREN, r"\((.*)\)").captures(summary).map(|c| c[1].to_string()).unwrap_or_else(|| summary.to_string());
        return Some(json!({"ok": false, "error": "remote-rejected", "detail": sanitize_git_error(&inner)}));
    }
    Some(json!({"ok": false, "error": "non-ff", "detail": sanitize_git_error(summary)}))
}

type Run<'a> = &'a dyn Fn(&[&str]) -> ExecResult;

fn write_upstream(run: Run, name: &str, remote: &str, branch: &str) -> ExecResult {
    let merge = format!("refs/heads/{branch}");
    let auto = run(&["config", "--get", "branch.autoSetupRebase"]);
    let mut wanted = vec![("remote", remote), ("merge", merge.as_str())];
    if auto.ok() && matches!(auto.stdout.trim(), "always" | "remote") {
        wanted.push(("rebase", "true"));
    }
    let mut undo: Vec<(String, Vec<String>)> = Vec::new();
    let mut last = ExecResult::default();
    for (key, value) in wanted {
        let key = format!("branch.{name}.{key}");
        let old = run(&["config", "--local", "--get-all", &key]);
        last = run(&["config", "--local", "--replace-all", &key, value]);
        if !last.ok() {
            for (key, values) in undo.iter().rev() {
                run(&["config", "--local", "--unset-all", key]);
                for v in values {
                    run(&["config", "--local", "--add", key, v]);
                }
            }
            return last;
        }
        undo.push((key, old.stdout.lines().map(String::from).collect()));
    }
    last
}

pub fn push_commit(root: &str, head: &PushHead, remote: &Value, branch: &Value, set_upstream: &Value, auth: Auth) -> Value {
    let remotes = list_remotes(root);
    if remotes.is_empty() {
        return json!({"ok": false, "error": "no-remote"});
    }
    let Some(remote) = remote.as_str().filter(|x| remotes.iter().any(|r| r == x)) else { return invalid() };
    if !valid_branch_name(root, branch) {
        return invalid();
    }
    let b = branch.as_str().unwrap_or("");
    let spec = format!("{}:refs/heads/{b}", head.hash);
    let res = git(root, &["push", "--porcelain", remote, &spec], &net(auth, Some(remote)));
    if res.ok() {
        if set_upstream == &json!(true) {
            let up = write_upstream(&|args| git(root, args, &local()), &head.name, remote, b);
            if !up.ok() {
                return json!({"ok": true, "detail": sanitize_git_error(&up.stderr)});
            }
        }
        return json!({"ok": true});
    }
    if !res.timed_out {
        if let Some(v) = push_rejection(&res.stdout) {
            return v;
        }
    }
    failed(&res, "failed")
}

#[cfg(test)]
#[path = "push_tests.rs"]
mod tests;
