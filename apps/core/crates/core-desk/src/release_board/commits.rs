use crate::git::run_git;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

pub const SHOWN_MAX: usize = 40;
const READ_MAX: usize = 200;
const SUBJECT_MAX: usize = 120;
const SEP: char = '\u{1f}';

pub fn kind_of(subject: &str) -> &'static str {
    let head = subject.split(':').next().unwrap_or("");
    if head.len() == subject.len() {
        return "other";
    }
    let ty = head.split('(').next().unwrap_or("").trim_end_matches('!').trim().to_ascii_lowercase();
    match ty.as_str() {
        "feat" => "feat",
        "fix" => "fix",
        _ => "other",
    }
}

fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(SUBJECT_MAX).collect::<String>().trim().to_string()
}

pub fn group(tag: Option<&str>, log: &str, total: Option<u64>) -> Value {
    let mut counts = [0u64; 3];
    let mut shown = Vec::new();
    let mut read = 0u64;
    for line in log.lines().filter(|l| !l.trim().is_empty()).take(READ_MAX) {
        let (hash, subject) = line.split_once(SEP).unwrap_or(("", line));
        let subject = clean(subject);
        let kind = kind_of(&subject);
        counts[match kind {
            "feat" => 0,
            "fix" => 1,
            _ => 2,
        }] += 1;
        read += 1;
        if shown.len() < SHOWN_MAX {
            shown.push(json!({"hash": clean(hash).chars().take(12).collect::<String>(), "kind": kind, "subject": subject}));
        }
    }
    json!({
        "available": true,
        "tag": tag.map(clean),
        "total": total.unwrap_or(read).max(read),
        "feat": counts[0],
        "fix": counts[1],
        "other": counts[2],
        "commits": shown,
    })
}

pub fn unavailable() -> Value {
    json!({"available": false, "tag": null, "total": 0, "feat": 0, "fix": 0, "other": 0, "commits": []})
}

pub fn read(dir: &str) -> Value {
    let cwd = Path::new(dir);
    let t = Duration::from_secs(5);
    let described = run_git(cwd, &["describe", "--tags", "--abbrev=0", "HEAD"], t);
    let tag = described.ok.then(|| described.stdout.trim().to_string()).filter(|s| !s.is_empty() && !s.starts_with('-'));
    let range = tag.as_ref().map(|t| format!("{t}..HEAD")).unwrap_or_else(|| "HEAD".to_string());
    let fmt = format!("--format=%h{SEP}%s");
    let log = run_git(cwd, &["log", "--no-merges", "-n", "200", &fmt, &range, "--"], t);
    if !log.ok {
        return unavailable();
    }
    let count = run_git(cwd, &["rev-list", "--count", "--no-merges", &range, "--"], t);
    let total = count.ok.then(|| count.stdout.trim().parse::<u64>().ok()).flatten();
    group(tag.as_deref(), &log.stdout, total)
}
