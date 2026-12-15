use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GitChangeKind {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Conflicted,
    TypeChanged,
}

impl GitChangeKind {
    pub fn letter(self) -> &'static str {
        match self {
            GitChangeKind::Modified => "M",
            GitChangeKind::Added => "A",
            GitChangeKind::Deleted => "D",
            GitChangeKind::Renamed => "R",
            GitChangeKind::Untracked => "U",
            GitChangeKind::Conflicted => "!",
            GitChangeKind::TypeChanged => "T",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitFileChange {
    pub path: String,
    pub old_path: Option<String>,
    pub kind: GitChangeKind,
    pub staged: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitWorktree {
    pub path: String,
    pub branch: Option<String>,
    pub bare: bool,
    pub detached: bool,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum GitError {
    #[error("git unavailable")]
    Unavailable,
    #[error("not a repository")]
    NotRepository,
    #[error("git timed out")]
    TimedOut,
    #[error("git failed ({0})")]
    Failed(i32),
}

pub trait GitSource: Send + Sync {
    fn status(&self, repo: &str) -> Result<Vec<GitFileChange>, GitError>;
    fn diff(&self, repo: &str, change: &GitFileChange) -> Result<String, GitError>;
    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError>;
}

pub struct UnavailableGitSource;

impl GitSource for UnavailableGitSource {
    fn status(&self, _: &str) -> Result<Vec<GitFileChange>, GitError> {
        Err(GitError::Unavailable)
    }

    fn diff(&self, _: &str, _: &GitFileChange) -> Result<String, GitError> {
        Err(GitError::Unavailable)
    }

    fn worktrees(&self, _: &str) -> Result<Vec<GitWorktree>, GitError> {
        Err(GitError::Unavailable)
    }
}

fn kind(x: char, y: char) -> GitChangeKind {
    if x == '?' && y == '?' {
        return GitChangeKind::Untracked;
    }
    if x == 'U' || y == 'U' || (x == 'A' && y == 'A') || (x == 'D' && y == 'D') {
        return GitChangeKind::Conflicted;
    }
    if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
        return GitChangeKind::Renamed;
    }
    if x == 'D' || y == 'D' {
        return GitChangeKind::Deleted;
    }
    if x == 'A' {
        return GitChangeKind::Added;
    }
    if x == 'T' || y == 'T' {
        return GitChangeKind::TypeChanged;
    }
    GitChangeKind::Modified
}

pub fn parse_status(raw: &str) -> Vec<GitFileChange> {
    let mut fields = raw.split('\0').filter(|f| !f.is_empty());
    let mut out = Vec::new();
    while let Some(entry) = fields.next() {
        let mut chars = entry.chars();
        let (Some(x), Some(y), Some(' ')) = (chars.next(), chars.next(), chars.next()) else { continue };
        let path: String = chars.collect();
        if path.is_empty() {
            continue;
        }
        let renamed = matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C');
        let old_path = if renamed { fields.next().map(str::to_owned) } else { None };
        out.push(GitFileChange { path, old_path, kind: kind(x, y), staged: x != ' ' && x != '?' });
    }
    out
}

pub fn parse_worktrees(raw: &str) -> Vec<GitWorktree> {
    let mut out = Vec::new();
    let mut cur: Option<GitWorktree> = None;
    for line in raw.lines() {
        if line.is_empty() {
            out.extend(cur.take());
        } else if let Some(p) = line.strip_prefix("worktree ") {
            out.extend(cur.take());
            cur = Some(GitWorktree { path: p.to_owned(), ..Default::default() });
        } else if let (Some(c), Some(r)) = (cur.as_mut(), line.strip_prefix("branch ")) {
            c.branch = Some(r.strip_prefix("refs/heads/").unwrap_or(r).to_owned());
        } else if let (Some(c), "bare") = (cur.as_mut(), line) {
            c.bare = true;
        } else if let (Some(c), "detached") = (cur.as_mut(), line) {
            c.detached = true;
        }
    }
    out.extend(cur);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_porcelain_z() {
        let raw = " M src/a.rs\0A  new.rs\0R  b.rs\0old_b.rs\0?? notes.md\0UU c.rs\0 D gone.rs\0";
        let v = parse_status(raw);
        assert_eq!(v.len(), 6);
        assert_eq!((v[0].kind, v[0].staged), (GitChangeKind::Modified, false));
        assert_eq!((v[1].kind, v[1].staged), (GitChangeKind::Added, true));
        assert_eq!((v[2].kind, v[2].old_path.as_deref()), (GitChangeKind::Renamed, Some("old_b.rs")));
        assert_eq!(v[3].kind, GitChangeKind::Untracked);
        assert_eq!(v[4].kind, GitChangeKind::Conflicted);
        assert_eq!(v[5].kind, GitChangeKind::Deleted);
        assert!(parse_status("").is_empty());
    }

    #[test]
    fn worktree_porcelain() {
        let raw =
            "worktree /r/app\nHEAD abc\nbranch refs/heads/main\n\nworktree /r/app-wt/feat\nHEAD def\nbranch refs/heads/feat/x\n\nworktree /r/app-wt/tmp\nHEAD 123\ndetached\n";
        let v = parse_worktrees(raw);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].branch.as_deref(), Some("main"));
        assert_eq!(v[1].path, "/r/app-wt/feat");
        assert_eq!(v[1].branch.as_deref(), Some("feat/x"));
        assert!(v[2].detached && v[2].branch.is_none());
    }
}
