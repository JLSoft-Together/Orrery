use super::blobs::hidden_text;
use super::walk::{walk, Rules};
use super::{report, Allow, Scan, MAX_COMMITS, MAX_DIFF, MAX_HITS, SCAN_BUDGET};
use crate::preview::branches::{push_range, PushHead};
use crate::preview::exec::{exec_git, ExecOpts};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant};

const DIFF_FLAGS: [&str; 6] = ["-U0", "--no-color", "--no-ext-diff", "--no-textconv", "--src-prefix=a/", "--dst-prefix=b/"];
const ARGS_MAX: usize = 8000;

fn failed() -> Value {
    json!({"ok": false, "error": "failed"})
}

struct Job<'a> {
    root: &'a str,
    deadline: Instant,
    left: usize,
}

impl Job<'_> {
    fn diff(&mut self, args: &[&str], rules: Rules) -> Result<(Scan, bool), &'static str> {
        let wait = self.deadline.saturating_duration_since(Instant::now());
        if wait < Duration::from_millis(1) {
            return Err("timeout");
        }
        let res = exec_git(Path::new(self.root), args, &ExecOpts::timeout(wait.as_millis() as u64).with_max(self.left));
        if res.timed_out {
            return Err("timeout");
        }
        if !res.ok() && !res.truncated {
            return Err("failed");
        }
        self.left = self.left.saturating_sub(res.stdout.len());
        Ok((walk(&res.stdout, rules, self.deadline)?, res.truncated))
    }
}

fn batches<'a>(paths: &[&'a str]) -> Vec<Vec<&'a str>> {
    let (mut out, mut size): (Vec<Vec<&str>>, usize) = (Vec::new(), usize::MAX);
    for p in paths {
        if size.saturating_add(p.len()) > ARGS_MAX {
            out.push(Vec::new());
            size = 0;
        }
        size += p.len() + 3;
        if let Some(last) = out.last_mut() {
            last.push(p);
        }
    }
    out
}

fn run_scan(root: &str, args: &[&str], allow: &Allow, strict: bool) -> Value {
    let mut job = Job { root, deadline: Instant::now() + SCAN_BUDGET, left: MAX_DIFF };
    let (mut scan, mut cut) = match job.diff(args, Rules { allow, strict, only: None }) {
        Ok(v) => v,
        Err(e) => return json!({"ok": false, "error": e}),
    };
    if scan.binary.is_empty() || scan.truncated {
        return report(&scan, cut);
    }
    let found = hidden_text(root, &scan.binary, job.deadline);
    cut |= !found.complete;
    let mut paths: Vec<&str> = found.text.iter().map(|b| b.path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    let mut seen = 0;
    for batch in batches(&paths) {
        let mut again = vec![args[0], "--text"];
        if args[0] == "log" {
            again.push("--full-history");
        }
        again.extend(&args[1..]);
        again.extend(batch);
        match job.diff(&again, Rules { allow, strict, only: Some(&found.text) }) {
            Ok((s, c)) => {
                cut |= c || s.truncated;
                seen += s.reread;
                let room = MAX_HITS.saturating_sub(scan.hits.len());
                cut |= s.hits.len() > room;
                scan.hits.extend(s.hits.into_iter().take(room));
            }
            Err(_) => cut = true,
        }
    }
    cut |= seen < found.text.len();
    report(&scan, cut)
}

fn line_of(root: &str, args: &[&str]) -> Option<String> {
    let res = exec_git(Path::new(root), args, &ExecOpts::timeout(20_000));
    let line = res.stdout.lines().next().unwrap_or("").trim().to_owned();
    (res.ok() && !line.is_empty()).then_some(line)
}

fn shared_base(root: &str, head: &str, not: &str) -> Option<String> {
    let res = exec_git(Path::new(root), &["rev-list", "--topo-order", "--reverse", head, "--not", not, "--"], &ExecOpts::timeout(20_000));
    if !res.ok() || res.truncated {
        return None;
    }
    match res.stdout.lines().next() {
        Some(first) => line_of(root, &["rev-parse", "--verify", "-q", &format!("{first}^")]),
        None => Some(head.to_owned()),
    }
}

fn shared_allow(root: &str, base: Option<String>) -> Allow {
    base.map(|b| Allow::load_at(root, &b)).unwrap_or_default()
}

pub fn scan_staged(root: &str) -> Value {
    staged(root, &Allow::load(root), false)
}

pub fn scan_staged_strict(root: &str) -> Value {
    let head = line_of(root, &["rev-parse", "--verify", "-q", "HEAD"]);
    staged(root, &shared_allow(root, head.and_then(|h| shared_base(root, &h, "--remotes"))), true)
}

fn staged(root: &str, allow: &Allow, strict: bool) -> Value {
    let mut args = vec!["diff", "--cached", "--diff-filter=ACMRT"];
    args.extend(DIFF_FLAGS);
    args.push("--");
    run_scan(root, &args, allow, strict)
}

pub fn scan_push(root: &str, head: Option<&PushHead>, remote: &Value, branch: &Value) -> Value {
    let Some((head, not)) = head.zip(push_range(root, remote, branch)) else { return failed() };
    push(root, &head.hash, &not, &Allow::load(root), false)
}

pub fn scan_push_strict(root: &str, head: Option<&PushHead>, remote: &Value, branch: &Value) -> Value {
    let Some((head, not)) = head.zip(push_range(root, remote, branch)) else { return failed() };
    let base = if not.starts_with("refs/remotes/") { Some(not.clone()) } else { shared_base(root, &head.hash, &not) };
    push(root, &head.hash, &not, &shared_allow(root, base), true)
}

fn push(root: &str, head: &str, not: &str, allow: &Allow, strict: bool) -> Value {
    let limit = (MAX_COMMITS + 1).to_string();
    let mut args = vec!["log", "-p", "--root", "--no-merges", "--format=%x01%H %h", "-n", limit.as_str()];
    args.extend(DIFF_FLAGS);
    args.extend([head, "--not", not, "--"]);
    run_scan(root, &args, allow, strict)
}
