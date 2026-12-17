use super::channels::{list_of, num_of, str_of};
use super::dto::ToolSpan;
use super::resume::parse_ms;
use serde_json::Value;
use std::collections::BTreeSet;

pub const TURN_FALLBACK_MS: i64 = 600_000;
pub const TURN_SLACK_MS: i64 = 5_000;
pub const MAX_TURN_PATHS: usize = 2000;
pub const COMMIT_SUBJECT_MAX: usize = 72;
pub const TURN_TOP: usize = 3;

pub fn edit_paths(spans: &[ToolSpan], terminal: &str, from: i64, to: Option<i64>) -> Vec<String> {
    let mut out = BTreeSet::new();
    for s in spans.iter().filter(|s| s.terminal_id == terminal && s.access.as_deref() == Some("edit")) {
        let (Some(p), Some(at)) = (s.path.as_deref(), parse_ms(&s.start)) else { continue };
        if at < from - TURN_SLACK_MS || to.is_some_and(|t| at > t + TURN_SLACK_MS) {
            continue;
        }
        if out.len() >= MAX_TURN_PATHS {
            break;
        }
        out.insert(p.to_owned());
    }
    out.into_iter().collect()
}

pub fn turn_start_of(turn_start: Option<i64>, at: i64) -> i64 {
    turn_start.unwrap_or(at - TURN_FALLBACK_MS)
}

fn strip_leading(mut s: &str) -> &str {
    loop {
        let t = s.trim_start();
        let next = if let Some(r) = t.strip_prefix('>') {
            r
        } else if t.starts_with('#') {
            t.trim_start_matches('#')
        } else if let Some(r) = ["- ", "* ", "+ ", "[ ] ", "[x] ", "[X] "].iter().find_map(|p| t.strip_prefix(p)) {
            r
        } else if let Some(pos) = t.find(['.', ')']).filter(|&p| p > 0 && t[..p].chars().all(|c| c.is_ascii_digit()) && t[p + 1..].starts_with(' ')) {
            &t[pos + 1..]
        } else {
            return t;
        };
        if next.len() == s.len() {
            return t;
        }
        s = next;
    }
}

fn unlink(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|c| open + c) else { break };
        let Some(end) = rest[close..].find(')').map(|e| close + e) else { break };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..close]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

fn clean(line: &str) -> String {
    let s = unlink(strip_leading(line));
    let s: String = s.chars().filter(|c| !matches!(c, '*' | '_' | '`')).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn trim_tail(s: &str) -> String {
    s.trim_end_matches(['.', ':', ';', ',', ' ']).to_owned()
}

fn cut(line: &str) -> String {
    if line.chars().count() <= COMMIT_SUBJECT_MAX {
        return line.to_owned();
    }
    let head: String = line.chars().take(COMMIT_SUBJECT_MAX).collect();
    let out = match head.rfind(' ') {
        Some(sp) if head[..sp].chars().count() >= COMMIT_SUBJECT_MAX / 2 => head[..sp].to_owned(),
        _ => head,
    };
    trim_tail(&out)
}

pub fn suggest_commit_message(reply: Option<&str>) -> String {
    let Some(reply) = reply else { return String::new() };
    let mut fence = false;
    for raw in reply.lines() {
        let t = raw.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let line = clean(raw);
        if line.is_empty() || (line.len() >= 3 && line.chars().all(|c| matches!(c, '-' | '=' | '_' | '*'))) {
            continue;
        }
        return cut(&trim_tail(&line));
    }
    String::new()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TurnFile {
    pub path: String,
    pub status: String,
    pub added: Option<u64>,
    pub removed: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TurnSummary {
    pub files: usize,
    pub added: u64,
    pub removed: u64,
    pub top: Vec<TurnFile>,
    pub more: usize,
}

pub fn parse_files(v: &Value) -> Vec<TurnFile> {
    list_of(v, "files")
        .iter()
        .filter_map(|f| {
            Some(TurnFile {
                path: str_of(f, "path")?.to_owned(),
                status: str_of(f, "status").unwrap_or("M").to_owned(),
                added: num_of(f, "added").map(|n| n as u64),
                removed: num_of(f, "removed").map(|n| n as u64),
            })
        })
        .collect()
}

pub fn turn_summary(files: &[TurnFile]) -> Option<TurnSummary> {
    if files.is_empty() {
        return None;
    }
    let added = files.iter().filter_map(|f| f.added).sum();
    let removed = files.iter().filter_map(|f| f.removed).sum();
    let top: Vec<TurnFile> = files.iter().take(TURN_TOP).cloned().collect();
    Some(TurnSummary { files: files.len(), added, removed, more: files.len() - top.len(), top })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(t: &str, path: &str, access: &str, start: &str) -> ToolSpan {
        ToolSpan { terminal_id: t.into(), path: Some(path.into()), access: Some(access.into()), start: start.into(), ..Default::default() }
    }

    #[test]
    fn edit_paths_keep_turn_window_and_terminal() {
        let from = parse_ms("2026-12-15T10:00:00Z").unwrap();
        let spans = vec![
            span("a", "/r/x.rs", "edit", "2026-12-15T10:01:00Z"),
            span("a", "/r/y.rs", "read", "2026-12-15T10:01:00Z"),
            span("b", "/r/z.rs", "edit", "2026-12-15T10:01:00Z"),
            span("a", "/r/old.rs", "edit", "2026-12-15T09:00:00Z"),
            span("a", "/r/x.rs", "edit", "2026-12-15T10:02:00Z"),
        ];
        assert_eq!(edit_paths(&spans, "a", from, None), vec!["/r/x.rs".to_owned()]);
        assert_eq!(turn_start_of(None, 1_000_000), 400_000);
    }

    #[test]
    fn commit_message_from_first_real_line() {
        assert_eq!(suggest_commit_message(Some("```\ncode\n```\n## Fixed the **login** bug.\nmore")), "Fixed the login bug");
        assert_eq!(suggest_commit_message(Some("---\n- [x] Add [docs](http://x) for queue:")), "Add docs for queue");
        assert_eq!(suggest_commit_message(Some("1. Step one")), "Step one");
        assert_eq!(suggest_commit_message(None), "");
        let long = "word ".repeat(30);
        let out = suggest_commit_message(Some(&long));
        assert!(out.chars().count() <= COMMIT_SUBJECT_MAX && !out.ends_with(' '));
    }

    #[test]
    fn parse_files_reads_status_and_counts() {
        let v = serde_json::json!({ "ok": true, "files": [{ "path": "a.rs", "status": "A", "added": 4, "removed": 0 }, { "path": "b.bin" }, { "status": "M" }] });
        let f = parse_files(&v);
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].status.as_str(), f[0].added, f[0].removed), ("A", Some(4), Some(0)));
        assert_eq!((f[1].status.as_str(), f[1].added), ("M", None));
        assert!(parse_files(&serde_json::json!({ "ok": false })).is_empty());
    }

    #[test]
    fn summary_counts_top_three() {
        let f = |p: &str| TurnFile { path: p.into(), status: "M".into(), added: Some(2), removed: Some(1) };
        let s = turn_summary(&[f("a"), f("b"), f("c"), f("d")]).unwrap();
        assert_eq!((s.files, s.added, s.removed, s.top.len(), s.more), (4, 8, 4, 3, 1));
        assert!(turn_summary(&[]).is_none());
    }
}
