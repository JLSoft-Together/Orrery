use super::git::GitError;
use super::git_exec::{Env, MAX_OUTPUT, Run, exec};
use super::git_log::LogDiff;
use super::git_numstat;
use std::time::Duration;

pub const RANGE_TIMEOUT: Duration = Duration::from_secs(30);
pub const FILES_MAX: usize = 2000;
const DIFF: [&str; 8] = ["diff", "-U3", "--no-color", "--no-ext-diff", "--no-textconv", "--src-prefix=a/", "--dst-prefix=b/", "-M"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeFile {
    pub kind: char,
    pub path: String,
    pub orig: Option<String>,
    pub added: Option<usize>,
    pub removed: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RangeInfo {
    pub base: String,
    pub files: Vec<RangeFile>,
    pub truncated: bool,
}

pub fn is_hash(s: &str) -> bool {
    (7..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn parse_name_status(raw: &str) -> Vec<RangeFile> {
    let mut out = Vec::new();
    let mut fields = raw.split('\0');
    while let Some(status) = fields.next() {
        let Some(letter) = status.trim_start_matches('\n').chars().next() else { continue };
        let Some(first) = fields.next() else { break };
        let (path, orig) = if matches!(letter, 'R' | 'C') {
            let Some(to) = fields.next() else { break };
            (to.to_owned(), Some(first.to_owned()))
        } else {
            (first.to_owned(), None)
        };
        out.push(RangeFile { kind: letter, path, orig, added: None, removed: None });
    }
    out
}

fn run(repo: &str, args: &[&str]) -> Result<String, GitError> {
    let o = exec(&Run { repo, args, input: None, timeout: RANGE_TIMEOUT, cancel: None, env: Env::Plain })?;
    if o.code != 0 {
        return Err(GitError::Failed(o.code));
    }
    Ok(o.out)
}

pub fn merge_base(repo: &str, a: &str, b: &str) -> Result<String, GitError> {
    if !is_hash(a) || !is_hash(b) {
        return Err(GitError::InvalidName);
    }
    let base = run(repo, &["merge-base", a, b])?.trim().to_owned();
    if is_hash(&base) { Ok(base) } else { Err(GitError::Failed(1)) }
}

pub fn range(repo: &str, head: &str, other: &str, tip: &str) -> Result<RangeInfo, GitError> {
    let base = merge_base(repo, head, other)?;
    if !is_hash(tip) {
        return Err(GitError::InvalidName);
    }
    let names = run(repo, &["diff", "--name-status", "-z", "-M", "--no-ext-diff", "--no-textconv", &base, tip])?;
    let mut files = parse_name_status(&names);
    let truncated = files.len() > FILES_MAX;
    files.truncate(FILES_MAX);
    if let Ok(raw) = run(repo, &[&git_numstat::ARGS[..], &[&base, tip]].concat()) {
        let counts = git_numstat::parse(&raw);
        for f in &mut files {
            if let Some((a, r)) = counts.get(&f.path) {
                (f.added, f.removed) = (Some(*a), Some(*r));
            }
        }
    }
    Ok(RangeInfo { base, files, truncated })
}

pub fn range_diff(repo: &str, from: &str, to: &str, path: &str, orig: Option<&str>) -> Result<LogDiff, GitError> {
    if !is_hash(from) || !is_hash(to) || path.starts_with('-') {
        return Err(GitError::InvalidName);
    }
    let mut args: Vec<&str> = DIFF.to_vec();
    args.extend([from, to, "--", path]);
    args.extend(orig.filter(|o| !o.starts_with('-')));
    let out = run(repo, &args)?;
    let binary = out.lines().any(|l| l.starts_with("Binary files ") || l.starts_with("GIT binary patch"));
    Ok(LogDiff { too_large: out.len() >= MAX_OUTPUT, text: if binary { String::new() } else { out }, binary })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_status_reads_plain_and_renamed_records() {
        let f = parse_name_status("M\0a.rs\0A\0dir/b c.rs\0R100\0old.rs\0new.rs\0D\0gone.rs\0");
        let got: Vec<(char, &str, Option<&str>)> = f.iter().map(|f| (f.kind, f.path.as_str(), f.orig.as_deref())).collect();
        assert_eq!(got, [('M', "a.rs", None), ('A', "dir/b c.rs", None), ('R', "new.rs", Some("old.rs")), ('D', "gone.rs", None)]);
    }

    #[test]
    fn only_hex_ids_reach_git() {
        assert!(is_hash("abcdef0123456789abcdef0123456789abcdef01"));
        assert!(!is_hash("--upload-pack=x"));
        assert!(!is_hash("main"));
        assert_eq!(merge_base("/nope", "--x", "abcdef0"), Err(GitError::InvalidName));
        assert_eq!(range_diff("/nope", "abcdef0", "abcdef1", "-p", None), Err(GitError::InvalidName));
    }
}
