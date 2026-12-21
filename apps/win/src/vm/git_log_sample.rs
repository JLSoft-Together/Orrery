use super::git_log::{GitLogSource, LogDiff, parse_page, parse_refs};
use super::git_range::{RangeFile, RangeInfo};
use core_vm::git_refs::{LogPage, LogQuery, RefsOk};
use serde_json::{Value, json};

pub const SAMPLE_PAGE: usize = 500;
const AUTHORS: [&str; 3] = ["Ada Lovelace", "Linus T", "Grace Hopper"];

pub struct SampleGitLogSource {
    total: usize,
    ahead: usize,
    behind: usize,
}

impl Default for SampleGitLogSource {
    fn default() -> Self {
        SampleGitLogSource { total: 1200, ahead: 0, behind: 0 }
    }
}

pub fn sample_hash(i: usize) -> String {
    format!("{:040x}", i + 1)
}

impl SampleGitLogSource {
    pub fn with_total(total: usize) -> SampleGitLogSource {
        SampleGitLogSource { total, ahead: 0, behind: 0 }
    }

    pub fn with_ahead(total: usize, ahead: usize) -> SampleGitLogSource {
        SampleGitLogSource { total, ahead, behind: 0 }
    }

    pub fn with_ahead_behind(total: usize, ahead: usize, behind: usize) -> SampleGitLogSource {
        SampleGitLogSource { total, ahead, behind }
    }

    fn parents(&self, i: usize) -> Vec<String> {
        let mut out = Vec::new();
        if i + 1 < self.total {
            out.push(sample_hash(i + 1));
        }
        if i % 7 == 3 && i + 3 < self.total {
            out.push(sample_hash(i + 3));
        }
        out
    }

    fn row(&self, i: usize) -> Value {
        let refs = match i {
            0 if self.ahead == 0 => "HEAD -> main, origin/main",
            0 => "HEAD -> main",
            i if i == self.ahead => "origin/main",
            5 => "tag: v1.0",
            _ => "",
        };
        json!({
            "hash": sample_hash(i),
            "parents": self.parents(i),
            "author": AUTHORS[i % AUTHORS.len()],
            "email": "dev@example.com",
            "time": 1_765_000_000_i64 - (i as i64) * 3600,
            "refs": refs,
            "subject": if i % 7 == 3 { format!("Merge branch side-{i}") } else { format!("Commit number {i}") },
        })
    }

    fn matching(&self, q: &LogQuery) -> Vec<usize> {
        let text = q.text.as_deref().map(str::to_lowercase);
        (0..self.total)
            .filter(|i| {
                let c = self.row(*i);
                let subject = c["subject"].as_str().unwrap_or_default().to_lowercase();
                let author = c["author"].as_str().unwrap_or_default();
                text.as_ref().is_none_or(|t| subject.contains(t)) && q.author.as_deref().is_none_or(|a| a == author)
            })
            .collect()
    }
}

impl GitLogSource for SampleGitLogSource {
    fn refs(&self, root: &str) -> Result<RefsOk, String> {
        let head = sample_hash(0);
        let up = sample_hash(self.ahead);
        let local = if self.ahead == 0 && self.behind == 0 {
            json!({ "ref": "refs/heads/main", "name": "main", "hash": head })
        } else {
            json!({ "ref": "refs/heads/main", "name": "main", "hash": head, "upstream": "origin/main", "ahead": self.ahead, "behind": self.behind })
        };
        parse_refs(json!({
            "ok": true,
            "root": root,
            "head": { "branch": "main", "hash": head },
            "local": [local],
            "remotes": [{ "name": "origin", "refs": [{ "ref": "refs/remotes/origin/main", "name": "main", "hash": up }] }],
            "tags": [{ "ref": "refs/tags/v1.0", "name": "v1.0", "hash": sample_hash(5) }],
            "me": "Ada Lovelace",
        }))
    }

    fn page(&self, _: &str, query: &LogQuery) -> Result<LogPage, String> {
        if query.text.as_deref() == Some("(") && query.regex {
            return Err("failed".to_owned());
        }
        let hits = self.matching(query);
        let skip = usize::try_from(query.skip).unwrap_or(0).min(hits.len());
        let commits: Vec<Value> = hits.iter().skip(skip).take(SAMPLE_PAGE).map(|i| self.row(*i)).collect();
        parse_page(json!({ "ok": true, "commits": commits, "more": hits.len() > skip + SAMPLE_PAGE }))
    }

    fn commit(&self, _: &str, hash: &str) -> Value {
        let Some(i) = (0..self.total).find(|i| sample_hash(*i) == hash) else { return json!({ "ok": false, "error": "missing" }) };
        let c = self.row(i);
        json!({
            "ok": true,
            "hash": hash,
            "parents": c["parents"],
            "author": c["author"],
            "email": c["email"],
            "authorTime": c["time"],
            "committer": c["author"],
            "committerEmail": c["email"],
            "commitTime": c["time"],
            "message": format!("{}\n\nBody of commit {i}.", c["subject"].as_str().unwrap_or_default()),
            "files": [
                { "kind": "modified", "path": "src/lib.rs", "added": 3, "removed": 1, "binary": false },
                { "kind": "added", "path": "src/new/mod.rs", "added": 12, "removed": 0, "binary": false },
                { "kind": "renamed", "path": "docs/b.md", "origPath": "docs/a.md", "added": 1, "removed": 1, "binary": false },
            ],
            "truncated": false,
        })
    }

    fn contains(&self, _: &str, _: &str) -> Result<Vec<String>, String> {
        Ok(vec!["main".to_owned(), "origin/main".to_owned()])
    }

    fn range(&self, _: &str, _: &str, _: &str, _: &str) -> Result<RangeInfo, String> {
        let file = |kind, path: &str, orig: Option<&str>, a, r| RangeFile { kind, path: path.to_owned(), orig: orig.map(str::to_owned), added: Some(a), removed: Some(r) };
        Ok(RangeInfo {
            base: sample_hash(self.ahead + 1),
            files: vec![file('M', "src/lib.rs", None, 3, 1), file('A', "src/new/mod.rs", None, 12, 0), file('R', "docs/b.md", Some("docs/a.md"), 1, 1)],
            truncated: false,
        })
    }

    fn range_diff(&self, root: &str, _: &str, _: &str, path: &str, orig: Option<&str>) -> Result<LogDiff, String> {
        self.diff(root, "", path, orig)
    }

    fn diff(&self, _: &str, _: &str, path: &str, _: Option<&str>) -> Result<LogDiff, String> {
        let text = format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1,3 +1,4 @@\n keep\n-old line\n+new line\n+extra line\n tail\n");
        Ok(LogDiff { text, binary: false, too_large: false })
    }
}
