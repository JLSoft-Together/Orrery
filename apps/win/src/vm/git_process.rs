use super::git::{GitBranch, GitChangeKind, GitDiffSide, GitError, GitFileChange, GitNumstat, GitPatchAction, GitSource, GitWorktree, parse_branches, parse_status, parse_worktrees, whitespace_args};
use super::git_numstat;
use super::git_exec::{Env, Run, exec_stream};
use super::git_flow::{CancelFlag, CommitReq, ConflictFile, HeadInfo, IndexStamp, TreeGuard};
use super::secret_diff::scan_reader;
use super::secret_guard::SecretHit;
use super::secret_staged::SCAN_FAILED;
use core_vm::diff::DiffWhitespace;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use super::git_exec::{GitOutput, MAX_OUTPUT};

pub const GIT_TIMEOUT: Duration = Duration::from_secs(10);
pub const COMMIT_TIMEOUT: Duration = Duration::from_secs(180);
const DIFF: [&str; 8] = ["diff", "-U3", "--no-color", "--no-ext-diff", "--no-textconv", "--submodule=short", "--src-prefix=a/", "--dst-prefix=b/"];

pub struct ProcessGitSource {
    pub(super) timeout: Duration,
    tops: Mutex<HashMap<String, (PathBuf, String)>>,
    data_dir: Option<PathBuf>,
}

impl Default for ProcessGitSource {
    fn default() -> Self {
        ProcessGitSource { timeout: GIT_TIMEOUT, tops: Mutex::new(HashMap::new()), data_dir: None }
    }
}

fn repo_marker(repo: &str) -> Option<PathBuf> {
    Path::new(repo).ancestors().find(|p| p.join(".git").exists()).map(Path::to_path_buf)
}

impl ProcessGitSource {
    pub fn with_data_dir(dir: PathBuf) -> ProcessGitSource {
        ProcessGitSource { data_dir: Some(dir), ..ProcessGitSource::default() }
    }

    pub(super) fn data_dir(&self) -> PathBuf {
        self.data_dir.clone().unwrap_or_else(super::core_env::data_dir)
    }

    pub fn exec(&self, repo: &str, args: &[&str], input: Option<&str>, timeout: Duration) -> Result<GitOutput, GitError> {
        super::git_exec::exec(&Run { repo, args, input: input.map(str::to_owned), timeout, cancel: None, env: Env::Plain })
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
        let marker = repo_marker(repo);
        if let (Some(m), Some((at, top))) = (&marker, self.tops.lock().get(repo))
            && m == at
        {
            return Ok(top.clone());
        }
        let top = self.run(repo, &["rev-parse", "--show-toplevel"], &[0])?.trim().to_owned();
        if top.is_empty() {
            return Err(GitError::NotRepository);
        }
        if let Some(m) = marker {
            self.tops.lock().insert(repo.to_owned(), (m, top.clone()));
        }
        Ok(top)
    }

    fn side_diff(&self, top: &str, change: &GitFileChange, side: GitDiffSide, ws: &[&str]) -> Result<String, GitError> {
        if change.kind == GitChangeKind::Untracked {
            return match side {
                GitDiffSide::Unstaged => self.run(top, &[&DIFF[..], &["--no-index", "--", "/dev/null", &change.path]].concat(), &[0, 1]),
                GitDiffSide::Staged => Ok(String::new()),
            };
        }
        let mut args = [&DIFF[..], &["-M"]].concat();
        args.extend_from_slice(ws);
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
            return self.side_diff(&top, change, GitDiffSide::Unstaged, &[]);
        }
        let mut args = [&DIFF[..], &["-M", "HEAD", "--"]].concat();
        if let Some(old) = &change.old_path {
            args.push(old);
        }
        args.push(&change.path);
        match self.run(&top, &args, &[0]) {
            Err(GitError::Failed(_)) => self.run(&top, &[&DIFF[..], &["--cached", "--", &change.path]].concat(), &[0]),
            other => other,
        }
    }

    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError> {
        self.run(repo, &["worktree", "list", "--porcelain"], &[0]).map(|s| parse_worktrees(&s))
    }

    fn numstat(&self, repo: &str) -> Result<GitNumstat, GitError> {
        let top = self.top_level(repo)?;
        let unstaged = self.run(&top, &git_numstat::ARGS, &[0])?;
        let staged = self.run(&top, &[&git_numstat::ARGS[..], &["--cached"]].concat(), &[0])?;
        Ok(GitNumstat::from_raw(&unstaged, &staged))
    }

    fn diff_side(&self, repo: &str, change: &GitFileChange, side: GitDiffSide) -> Result<String, GitError> {
        let top = self.top_level(repo)?;
        self.side_diff(&top, change, side, &[])
    }

    fn diff_side_ws(&self, repo: &str, change: &GitFileChange, side: GitDiffSide, ws: DiffWhitespace) -> Result<String, GitError> {
        let top = self.top_level(repo)?;
        self.side_diff(&top, change, side, whitespace_args(ws))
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

    fn intent_to_add(&self, repo: &str, change: &GitFileChange) -> Result<bool, GitError> {
        self.is_intent(repo, change)
    }

    fn scan_staged(&self, repo: &str, cancel: &CancelFlag) -> Result<Vec<SecretHit>, GitError> {
        let top = self.top_level(repo)?;
        let args = [&DIFF[..], &["--cached", "-M", "--text", "--unified=0"]].concat();
        let run = Run { repo: &top, args: &args, input: None, timeout: COMMIT_TIMEOUT, cancel: Some(cancel.as_ref()), env: Env::Plain };
        exec_stream(&run, scan_reader)?.map_err(|_| GitError::Blocked(SCAN_FAILED))
    }

    fn file_guard(&self, repo: &str, change: &GitFileChange) -> Result<u64, GitError> {
        self.guard_file(repo, change)
    }

    fn discard(&self, repo: &str, change: &GitFileChange, seen: u64) -> Result<(), GitError> {
        self.discard_change(repo, change, seen)
    }

    fn discard_staged(&self, repo: &str, change: &GitFileChange, seen: u64) -> Result<(), GitError> {
        self.discard_staged_change(repo, change, seen)
    }

    fn stamp(&self, repo: &str) -> Result<IndexStamp, GitError> {
        self.index_stamp(repo)
    }

    fn commit(&self, repo: &str, req: &CommitReq, cancel: &CancelFlag) -> Result<String, GitError> {
        self.commit_seen(repo, req, cancel)
    }

    fn amend_target(&self, repo: &str) -> Result<Option<HeadInfo>, GitError> {
        self.local_head(repo)
    }

    fn merge_state(&self, repo: &str) -> Result<Option<String>, GitError> {
        self.merge_kind(repo)
    }

    fn tree_guard(&self, repo: &str) -> Result<TreeGuard, GitError> {
        self.guard_tree(repo)
    }

    fn abort_merge(&self, repo: &str, seen: &TreeGuard) -> Result<(), GitError> {
        self.abort_seen(repo, seen)
    }

    fn stash(&self, repo: &str, name: &str, untracked: bool, seen: &TreeGuard) -> Result<(), GitError> {
        self.stash_seen(repo, name, untracked, seen)
    }

    fn read_conflict(&self, repo: &str, path: &str) -> Result<ConflictFile, GitError> {
        self.conflict_read(repo, path)
    }

    fn write_conflict(&self, repo: &str, path: &str, seen: &ConflictFile, next: &str) -> Result<ConflictFile, GitError> {
        self.conflict_write(repo, path, seen, next)
    }

    fn mark_resolved(&self, repo: &str, path: &str, seen: &ConflictFile) -> Result<(), GitError> {
        self.conflict_done(repo, path, seen)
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

    #[test]
    fn whitespace_flags_reach_git_diff() {
        let dir = std::env::temp_dir().join(format!("orrery-win-git-ws-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let sh = |args: &[&str]| std::process::Command::new("git").arg("-C").arg(&dir).args(args).output().is_ok_and(|o| o.status.success());
        if !sh(&["init", "-q", "-b", "main"]) {
            return;
        }
        sh(&["config", "user.email", "t@example.com"]);
        sh(&["config", "user.name", "t"]);
        sh(&["config", "commit.gpgsign", "false"]);
        std::fs::write(dir.join("a.txt"), "one\ntwo\nthree\n").expect("write");
        let repo = dir.to_string_lossy().into_owned();
        let git = ProcessGitSource::default();
        git.stage(&repo, &["a.txt".into()]).expect("stage");
        let req = CommitReq { message: "init".into(), amend: false, seen: git.stamp(&repo).expect("stamp") };
        git.commit(&repo, &req, &CancelFlag::default()).expect("commit");
        std::fs::write(dir.join("a.txt"), "one  \ntwo\nthree\n").expect("edit");
        let change = git.status(&repo).expect("status").remove(0);
        let plain = git.diff_side_ws(&repo, &change, GitDiffSide::Unstaged, DiffWhitespace::None).expect("plain");
        assert!(plain.contains("+one  "), "{plain}");
        for ws in [DiffWhitespace::Eol, DiffWhitespace::All, DiffWhitespace::AllBlank] {
            let text = git.diff_side_ws(&repo, &change, GitDiffSide::Unstaged, ws).expect("ws");
            assert!(!text.contains("@@"), "{ws:?} {text}");
        }
        let imports = git.diff_side_ws(&repo, &change, GitDiffSide::Unstaged, DiffWhitespace::Imports).expect("imports");
        assert_eq!(imports, plain);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
