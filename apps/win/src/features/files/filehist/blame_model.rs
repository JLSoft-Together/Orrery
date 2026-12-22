use crate::vm::channels::Reply;
use crate::vm::remote_model::age;
use core_vm::derive::local::Zone;
use core_vm::git_view::{BlameData, blame_rows};
use gpui::SharedString;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub hash: String,
    pub title: SharedString,
    pub author: Option<String>,
    pub ago: Option<(&'static str, u64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Blame {
    pub root: String,
    pub cells: Vec<Cell>,
}

fn error_key(v: &Value) -> &'static str {
    match v.get("error").and_then(Value::as_str) {
        Some("untracked") => "filehist.blame.err.untracked",
        Some("not-repo") => "filehist.blame.err.notRepo",
        Some("too-large") => "filehist.blame.err.tooLarge",
        Some("denied") => "filehist.blame.err.denied",
        _ => "filehist.blame.err.failed",
    }
}

pub fn is_cancelled(reply: &Reply) -> bool {
    reply.as_ref().is_ok_and(|v| v.get("error").and_then(Value::as_str) == Some("cancelled"))
}

fn titles(data: &BlameData, locale: &str, uncommitted: &str, zone: &dyn Zone) -> HashMap<String, SharedString> {
    let unique: BTreeSet<&String> = data.lines.iter().collect();
    let once = BlameData { root: String::new(), commits: data.commits.clone(), lines: unique.into_iter().cloned().collect() };
    blame_rows(&once, locale, uncommitted, zone).into_iter().map(|r| (r.hash, SharedString::from(r.title))).collect()
}

pub fn parse_blame(reply: &Reply, locale: &str, uncommitted: &str, zone: &dyn Zone, now_secs: u64) -> Result<Blame, &'static str> {
    let Ok(v) = reply else { return Err("filehist.blame.err.failed") };
    if v.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(error_key(v));
    }
    let data: BlameData = serde_json::from_value(v.clone()).map_err(|_| "filehist.blame.err.failed")?;
    let titles = titles(&data, locale, uncommitted, zone);
    let cells = data
        .lines
        .iter()
        .enumerate()
        .map(|(i, hash)| {
            let commit = data.commits.get(hash).filter(|_| !hash.is_empty() && !hash.bytes().all(|b| b == b'0'));
            let first = i == 0 || data.lines[i - 1] != *hash;
            Cell {
                author: first.then(|| commit.map_or_else(|| uncommitted.to_owned(), |c| c.author.clone())),
                ago: commit.filter(|c| first && c.time > 0).map(|c| age(now_secs, (c.time / 1000).max(0) as u64)),
                hash: if commit.is_some() { hash.clone() } else { String::new() },
                title: titles.get(hash).cloned().unwrap_or_default(),
            }
        })
        .collect();
    Ok(Blame { root: data.root, cells })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::ChannelError;
    use crate::vm::git_log::local_offset_min;
    use serde_json::json;

    fn run(v: Value) -> Result<Blame, &'static str> {
        parse_blame(&Ok(v), "en", "Uncommitted", &local_offset_min, 100_000)
    }

    #[test]
    fn runs_of_one_commit_label_the_first_line_only() {
        let h = "a".repeat(40);
        let out = run(json!({"ok": true, "root": "/r", "commits": {h.clone(): {"author": "Ann", "time": 13_600_000, "summary": "s"}}, "lines": [h, h, ""]})).expect("blame");
        assert_eq!(out.cells[0].author.as_deref(), Some("Ann"));
        assert_eq!(out.cells[0].ago, Some(("remote.ago.day", 1)));
        assert_eq!((out.cells[1].author.clone(), out.cells[1].hash.len()), (None, 40));
        assert_eq!((out.cells[2].author.as_deref(), out.cells[2].hash.as_str()), (Some("Uncommitted"), ""));
        assert!(out.cells[0].title.contains("Ann"));
    }

    #[test]
    fn every_failure_has_its_own_message() {
        for (e, k) in [("untracked", "untracked"), ("not-repo", "notRepo"), ("too-large", "tooLarge"), ("denied", "denied"), ("cancelled", "failed")] {
            assert_eq!(run(json!({"ok": false, "error": e})), Err(format!("filehist.blame.err.{k}").leak() as &str));
        }
        assert_eq!(parse_blame(&Err(ChannelError::Offline), "en", "u", &local_offset_min, 0), Err("filehist.blame.err.failed"));
    }
}
