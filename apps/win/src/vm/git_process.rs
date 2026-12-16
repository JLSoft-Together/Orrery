use super::git::{GitBranch, GitChangeKind, GitDiffSide, GitError, GitFileChange, GitPatchAction, GitSource, GitWorktree, parse_branches, parse_status, parse_worktrees};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const GIT_TIMEOUT: Duration = Duration::from_secs(10);
pub const COMMIT_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_OUTPUT: usize = 8 << 20;
const MAX_ERR: usize = 1 << 14;
const POLL: Duration = Duration::from_millis(15);

pub struct ProcessGitSource {
    pub(super) timeout: Duration,
    tops: Mutex<HashMap<String, String>>,
}

impl Default for ProcessGitSource {
    fn default() -> Self {
        ProcessGitSource { timeout: GIT_TIMEOUT, tops: Mutex::new(HashMap::new()) }
    }
}

pub struct GitOutput {
    pub code: i32,
    pub out: String,
    pub err: String,
}

fn command(repo: &str, args: &[&str], with_input: bool) -> Command {
    let mut c = Command::new("git");
    c.arg("-C").arg(repo).args(args);
    c.env("GIT_OPTIONAL_LOCKS", "0").env("GIT_TERMINAL_PROMPT", "0").env("GIT_EDITOR", "true").env("LC_ALL", "C");
    c.stdin(if with_input { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

fn drain(mut r: impl Read + Send + 'static, cap: usize) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = r.by_ref().take(cap as u64).read_to_end(&mut buf);
        let _ = std::io::copy(&mut r, &mut std::io::sink());
        buf
    })
}

impl ProcessGitSource {
    pub fn exec(&self, repo: &str, args: &[&str], input: Option<&str>, timeout: Duration) -> Result<GitOutput, GitError> {
        let mut child = command(repo, args, input.is_some()).spawn().map_err(|_| GitError::Unavailable)?;
        if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
            let _ = stdin.write_all(text.as_bytes());
        }
        let out = drain(child.stdout.take().ok_or(GitError::Unavailable)?, MAX_OUTPUT);
        let err = drain(child.stderr.take().ok_or(GitError::Unavailable)?, MAX_ERR);
        let deadline = Instant::now() + timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(s)) => break s,
                Ok(None) if Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(GitError::TimedOut);
                }
                Ok(None) => std::thread::sleep(POLL),
                Err(_) => return Err(GitError::Unavailable),
            }
        };
        let text = |h: std::thread::JoinHandle<Vec<u8>>| String::from_utf8_lossy(&h.join().unwrap_or_default()).into_owned();
        Ok(GitOutput { code: status.code().unwrap_or(-1), out: text(out), err: text(err) })
    }

    pub fn run(&self, repo: &str, args: &[&str], ok_codes: &[i32]) -> Result<String, GitError> {
        let o = self.exec(repo, args, None, self.timeout)?;
        if o.code == 128 {
            return Err(GitError::NotRepository);
        }
        if !ok_codes.contains(&o.code) {
            return Err(GitError::Failed(o.code));
        }
        Ok(o.out)
    }

    pub fn top_level(&self, repo: &str) -> Result<String, GitError> {
        if let Some(t) = self.tops.lock().get(repo) {
            return Ok(t.clone());
        }
        let top = self.run(repo, &["rev-parse", "--show-toplevel"], &[0])?.trim().to_owned();
        if top.is_empty() {
            return Err(GitError::NotRepository);
        }
        self.tops.lock().insert(repo.to_owned(), top.clone());
        Ok(top)
    }

    fn side_diff(&self, top: &str, change: &GitFileChange, side: GitDiffSide) -> Result<String, GitError> {
        if change.kind == GitChangeKind::Untracked {
            return match side {
                GitDiffSide::Unstaged => self.run(top, &["diff", "--no-color", "--no-index", "--", "/dev/null", &change.path], &[0, 1]),
                GitDiffSide::Staged => Ok(String::new()),
            };
        }
        let mut args = vec!["diff", "--no-color", "-M"];
        if side == GitDiffSide::Staged {
            args.push("--cached");
        }
        args.push("--");
        if let Some(old) = change.old_path.as_deref().filter(|_| side == GitDiffSide::Staged) {
            args.push(old);
        }
        args.push(&change.path);
        self.run(top, &args, &[0])
    }
}

impl GitSource for ProcessGitSource {
    fn status(&self, repo: &str) -> Result<Vec<GitFileChange>, GitError> {
        let top = self.top_level(repo)?;
        self.run(&top, &["status", "--porcelain=v1", "-z", "--untracked-files=all"], &[0]).map(|s| parse_status(&s))
    }

    fn diff(&self, repo: &str, change: &GitFileChange) -> Result<String, GitError> {
        let top = self.top_level(repo)?;
        if change.kind == GitChangeKind::Untracked {
            return self.side_diff(&top, change, GitDiffSide::Unstaged);
        }
        let mut args = vec!["diff", "--no-color", "-M", "HEAD", "--"];
        if let Some(old) = &change.old_path {
            args.push(old);
        }
        args.push(&change.path);
        match self.run(&top, &args, &[0]) {
            Err(GitError::Failed(_)) => self.run(&top, &["diff", "--no-color", "--cached", "--", &change.path], &[0]),
            other => other,
        }
    }

    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError> {
        self.run(repo, &["worktree", "list", "--porcelain"], &[0]).map(|s| parse_worktrees(&s))
    }

    fn diff_side(&self, repo: &str, change: &GitFileChange, side: GitDiffSide) -> Result<String, GitError> {
        let top = self.top_level(repo)?;
        self.side_diff(&top, change, side)
    }

    fn branches(&self, repo: &str) -> Result<Vec<GitBranch>, GitError> {
        self.run(repo, &["for-each-ref", "--format=%(HEAD)%00%(refname:short)", "refs/heads"], &[0]).map(|s| parse_branches(&s))
    }

    fn stage(&self, repo: &str, paths: &[String]) -> Result<(), GitError> {
        self.stage_paths(repo, paths)
    }

    fn unstage(&self, repo: &str, paths: &[String]) -> Result<(), GitError> {
        self.unstage_paths(repo, paths)
    }

    fn apply(&self, repo: &str, patch: &str, action: GitPatchAction) -> Result<(), GitError> {
        self.apply_patch(repo, patch, action)
    }

    fn discard(&self, repo: &str, change: &GitFileChange) -> Result<(), GitError> {
        self.discard_change(repo, change)
    }

    fn commit(&self, repo: &str, message: &str) -> Result<String, GitError> {
        self.commit_message(repo, message)
    }

    fn switch_branch(&self, repo: &str, name: &str) -> Result<(), GitError> {
        self.switch_to(repo, name)
    }

    fn add_worktree(&self, repo: &str, path: &str, branch: &str) -> Result<(), GitError> {
        self.worktree_add(repo, path, branch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_git_reads_this_repo() {
        let repo = env!("CARGO_MANIFEST_DIR");
        let git = ProcessGitSource::default();
        match git.worktrees(repo) {
            Ok(list) => assert!(!list.is_empty()),
            Err(GitError::Unavailable) => {}
            Err(e) => panic!("{e}"),
        }
        if let Ok(top) = git.top_level(repo) {
            assert!(std::path::Path::new(repo).starts_with(std::path::Path::new(&top)));
            assert!(git.branches(repo).is_ok_and(|b| b.iter().filter(|b| b.current).count() <= 1));
        }
        let tmp = std::env::temp_dir();
        assert!(matches!(git.status(&tmp.to_string_lossy()), Err(GitError::NotRepository | GitError::Unavailable)));
    }
}
