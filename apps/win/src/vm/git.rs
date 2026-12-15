use thiserror::Error;

pub use super::git_parse::{commit_summary, parse_branches, parse_status, parse_worktrees};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitStageState {
    Unstaged,
    Partial,
    Staged,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitFileChange {
    pub path: String,
    pub old_path: Option<String>,
    pub kind: GitChangeKind,
    pub staged: bool,
    pub unstaged: bool,
}

impl GitFileChange {
    pub fn new(path: &str, kind: GitChangeKind, staged: bool) -> GitFileChange {
        GitFileChange { path: path.to_owned(), old_path: None, kind, staged, unstaged: !staged }
    }

    pub fn stage_state(&self) -> GitStageState {
        match (self.staged, self.unstaged) {
            (true, true) => GitStageState::Partial,
            (true, false) => GitStageState::Staged,
            _ => GitStageState::Unstaged,
        }
    }

    pub fn paths(&self) -> Vec<String> {
        std::iter::once(self.path.clone()).chain(self.old_path.clone()).collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitWorktree {
    pub path: String,
    pub branch: Option<String>,
    pub bare: bool,
    pub detached: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitBranch {
    pub name: String,
    pub current: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GitDiffSide {
    Unstaged,
    Staged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitPatchAction {
    Stage,
    Unstage,
    Discard,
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
    #[error("{0}")]
    Rejected(String),
    #[error("invalid name")]
    InvalidName,
}

pub trait GitSource: Send + Sync {
    fn status(&self, repo: &str) -> Result<Vec<GitFileChange>, GitError>;
    fn diff(&self, repo: &str, change: &GitFileChange) -> Result<String, GitError>;
    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError>;

    fn diff_side(&self, repo: &str, change: &GitFileChange, _side: GitDiffSide) -> Result<String, GitError> {
        self.diff(repo, change)
    }

    fn branches(&self, _repo: &str) -> Result<Vec<GitBranch>, GitError> {
        Err(GitError::Unavailable)
    }

    fn stage(&self, _repo: &str, _paths: &[String]) -> Result<(), GitError> {
        Err(GitError::Unavailable)
    }

    fn unstage(&self, _repo: &str, _paths: &[String]) -> Result<(), GitError> {
        Err(GitError::Unavailable)
    }

    fn apply(&self, _repo: &str, _patch: &str, _action: GitPatchAction) -> Result<(), GitError> {
        Err(GitError::Unavailable)
    }

    fn discard(&self, _repo: &str, _change: &GitFileChange) -> Result<(), GitError> {
        Err(GitError::Unavailable)
    }

    fn commit(&self, _repo: &str, _message: &str) -> Result<String, GitError> {
        Err(GitError::Unavailable)
    }

    fn switch_branch(&self, _repo: &str, _name: &str) -> Result<(), GitError> {
        Err(GitError::Unavailable)
    }

    fn add_worktree(&self, _repo: &str, _path: &str, _branch: &str) -> Result<(), GitError> {
        Err(GitError::Unavailable)
    }
}

pub fn worktree_path(repo: &str, branch: &str) -> String {
    let repo = repo.trim_end_matches(['/', '\\']);
    let sep = if repo.contains('\\') && !repo.contains('/') { '\\' } else { '/' };
    let (parent, leaf) = repo.rsplit_once(['/', '\\']).unwrap_or(("", repo));
    format!("{parent}{sep}{leaf}-wt{sep}{}", branch.replace('/', "-"))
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

pub const REF_NAME_MAX: usize = 120;

pub fn is_valid_ref_name(name: &str) -> bool {
    if name.is_empty() || name.chars().count() > REF_NAME_MAX || name == "@" || name == "HEAD" {
        return false;
    }
    if name.starts_with(['-', '/']) || name.ends_with(['/', '.']) || name.ends_with(".lock") {
        return false;
    }
    if name.contains("..") || name.contains("//") || name.contains("@{") {
        return false;
    }
    if name.chars().any(|c| matches!(c, ' ' | '~' | '^' | ':' | '?' | '*' | '[' | '\\') || c.is_control()) {
        return false;
    }
    name.split('/').all(|p| !p.is_empty() && !p.starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_state_and_paths() {
        let mut c = GitFileChange::new("a.rs", GitChangeKind::Modified, true);
        assert_eq!(c.stage_state(), GitStageState::Staged);
        c.unstaged = true;
        assert_eq!(c.stage_state(), GitStageState::Partial);
        c.old_path = Some("b.rs".into());
        assert_eq!(c.paths(), ["a.rs", "b.rs"]);
        assert_eq!(GitFileChange::new("x", GitChangeKind::Untracked, false).stage_state(), GitStageState::Unstaged);
    }

    #[test]
    fn worktree_paths_sit_next_to_repo() {
        assert_eq!(worktree_path("/w/app", "feat/x"), "/w/app-wt/feat-x");
        assert_eq!(worktree_path("/w/app/", "fix"), "/w/app-wt/fix");
        assert_eq!(worktree_path("C:\\w\\app", "a/b"), "C:\\w\\app-wt\\a-b");
    }

    #[test]
    fn ref_names() {
        for ok in ["main", "feat/native-ui", "fix-1.2", "a_b"] {
            assert!(is_valid_ref_name(ok), "{ok}");
        }
        for bad in ["", "-x", "a..b", "a b", "x.lock", "a/", "/a", "HEAD", "a~1", "a^", "a:b", "a//b", "a/.b", "x\u{7}"] {
            assert!(!is_valid_ref_name(bad), "{bad}");
        }
    }
}
