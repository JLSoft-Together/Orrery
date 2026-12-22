use super::git::{GitChangeKind, GitError, GitFileChange, GitPatchAction, GitSource, commit_summary, is_valid_ref_name};
use super::git_exec::{Env, Run, exec};
use super::git_flow::{CANCELLED, CONFLICTS, CancelFlag, CommitReq, LOSSY, MOVED, NOTHING, PUSHED, STOPPED, is_lossy};
use super::git_host;
use super::git_process::{COMMIT_TIMEOUT, ProcessGitSource};

pub const WRITE_COMMANDS: [&str; 5] = ["add", "restore", "rm", "apply", "commit"];
pub const SWITCH_COMMAND: &str = "switch";
pub const WORKTREE_COMMAND: &str = "worktree";
pub const WRITE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(130);
pub const COMMIT_MAX: usize = 20_000;

const PATHS_FROM_STDIN: [&str; 2] = ["--pathspec-from-file=-", "--pathspec-file-nul"];

fn with_stdin_paths(args: &[&str]) -> Vec<String> {
    args.iter().chain(&PATHS_FROM_STDIN).map(|s| (*s).to_owned()).collect()
}

pub fn stage_args() -> Vec<String> {
    with_stdin_paths(&["add"])
}

pub fn unstage_args() -> Vec<String> {
    with_stdin_paths(&["restore", "--staged"])
}

pub fn unstage_first_args() -> Vec<String> {
    with_stdin_paths(&["rm", "--cached", "-f", "-q"])
}

pub fn apply_args(action: GitPatchAction) -> Vec<String> {
    let a: &[&str] = match action {
        GitPatchAction::Stage => &["apply", "--cached", "--whitespace=nowarn", "-"],
        GitPatchAction::Unstage => &["apply", "--cached", "--reverse", "--whitespace=nowarn", "-"],
        GitPatchAction::Discard => &["apply", "--reverse", "--whitespace=nowarn", "-"],
    };
    a.iter().map(|s| (*s).to_owned()).collect()
}

pub fn discard_args(change: &GitFileChange) -> Vec<String> {
    ["restore", "--worktree", "--"].iter().map(|s| (*s).to_owned()).chain(std::iter::once(change.path.clone())).collect()
}

pub fn discard_staged_args(paths: &[&str]) -> Vec<String> {
    ["restore", "--staged", "--worktree", "--source=HEAD", "--"].iter().map(|s| (*s).to_owned()).chain(paths.iter().map(|p| (*p).to_owned())).collect()
}

pub fn unstage_head_args(paths: &[&str]) -> Vec<String> {
    ["restore", "--staged", "--source=HEAD", "--"].iter().map(|s| (*s).to_owned()).chain(paths.iter().map(|p| (*p).to_owned())).collect()
}

pub fn drop_added_args(path: &str) -> Vec<String> {
    ["rm", "--cached", "-f", "-q", "--", path].iter().map(|s| (*s).to_owned()).collect()
}

pub fn commit_args(message: &str, amend: bool) -> Option<Vec<String>> {
    let m = message.trim();
    if m.is_empty() || m.len() > COMMIT_MAX || m.contains('\0') {
        return None;
    }
    let mut a = vec!["commit".to_owned()];
    if amend {
        a.push("--amend".to_owned());
    }
    a.extend(["-m".to_owned(), m.to_owned()]);
    Some(a)
}

pub fn switch_args(name: &str) -> Option<Vec<String>> {
    is_valid_ref_name(name).then(|| vec![SWITCH_COMMAND.to_owned(), name.to_owned()])
}

pub fn worktree_add_args(path: &str, branch: &str, existing: bool) -> Option<Vec<String>> {
    if !is_valid_ref_name(branch) || !std::path::Path::new(path).is_absolute() || path.starts_with('-') {
        return None;
    }
    let a: Vec<&str> = if existing { vec![WORKTREE_COMMAND, "add", path, branch] } else { vec![WORKTREE_COMMAND, "add", "-b", branch, path] };
    Some(a.into_iter().map(str::to_owned).collect())
}

pub(super) fn first_lines(s: &str) -> String {
    s.lines().filter(|l| !l.trim().is_empty()).take(3).collect::<Vec<_>>().join("\n")
}

impl ProcessGitSource {
    pub(super) fn write(&self, repo: &str, args: &[String], input: Option<&str>) -> Result<String, GitError> {
        self.write_for(repo, args, input, Env::Plain)
    }

    fn write_for(&self, repo: &str, args: &[String], input: Option<&str>, env: Env) -> Result<String, GitError> {
        let top = self.top_level(repo)?;
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let o = exec(&Run { repo: &top, args: &refs, input: input.map(str::to_owned), timeout: WRITE_TIMEOUT, cancel: None, env })?;
        if o.code != 0 {
            let msg = first_lines(&o.err);
            return Err(GitError::Rejected(if msg.is_empty() { format!("git {} exit {}", refs[0], o.code) } else { msg }));
        }
        Ok(o.out)
    }

    pub(super) fn stage_paths(&self, repo: &str, paths: &[String]) -> Result<(), GitError> {
        if paths.is_empty() {
            return Ok(());
        }
        self.write(repo, &stage_args(), Some(&paths.join("\0"))).map(drop)
    }

    pub(super) fn unstage_paths(&self, repo: &str, paths: &[String]) -> Result<(), GitError> {
        if paths.is_empty() {
            return Ok(());
        }
        let first = self.head_id(&self.top_level(repo)?)?.is_empty();
        let args = if first { unstage_first_args() } else { unstage_args() };
        self.write(repo, &args, Some(&paths.join("\0"))).map(drop)
    }

    pub(super) fn apply_patch(&self, repo: &str, patch: &str, action: GitPatchAction) -> Result<(), GitError> {
        if is_lossy(patch) {
            return Err(GitError::Blocked(LOSSY));
        }
        self.write(repo, &apply_args(action), Some(patch)).map(drop)
    }

    pub(super) fn discard_change(&self, repo: &str, change: &GitFileChange, seen: u64) -> Result<(), GitError> {
        if change.kind == GitChangeKind::Conflicted {
            return Err(GitError::Blocked(CONFLICTS));
        }
        if self.guard_file(repo, change)? != seen {
            return Err(GitError::Blocked(MOVED));
        }
        if change.kind == GitChangeKind::Untracked {
            return git_host::trash(&self.abs(repo, &change.path)?);
        }
        self.write(repo, &discard_args(change), None).map(drop)
    }

    pub(super) fn discard_staged_change(&self, repo: &str, change: &GitFileChange, seen: u64) -> Result<(), GitError> {
        if change.kind == GitChangeKind::Conflicted {
            return Err(GitError::Blocked(CONFLICTS));
        }
        if self.guard_file(repo, change)? != seen {
            return Err(GitError::Blocked(MOVED));
        }
        let new_file = matches!(change.kind, GitChangeKind::Added | GitChangeKind::Untracked | GitChangeKind::Renamed);
        let path = [change.path.as_str()];
        let step = match self.trash_unless(repo, &change.path, change.unstaged) {
            Err(e) => Err(e),
            Ok(()) if new_file => self.write(repo, &drop_added_args(&change.path), None).map(drop),
            Ok(()) if change.unstaged => self.write(repo, &unstage_head_args(&path), None).map(drop),
            Ok(()) => self.write(repo, &discard_staged_args(&path), None).map(drop),
        };
        let mut first = step.err();
        if let (GitChangeKind::Renamed, Some(old)) = (change.kind, change.old_path.as_deref())
            && let Err(e) = self.old_name_back(repo, old)
        {
            first.get_or_insert(e);
        }
        first.map_or(Ok(()), Err)
    }

    fn old_name_back(&self, repo: &str, old: &str) -> Result<(), GitError> {
        let taken = std::fs::symlink_metadata(self.abs(repo, old)?).is_ok();
        self.write(repo, &if taken { unstage_head_args(&[old]) } else { discard_staged_args(&[old]) }, None).map(drop)
    }

    fn trash_unless(&self, repo: &str, path: &str, keep: bool) -> Result<(), GitError> {
        if keep {
            return Ok(());
        }
        let abs = self.abs(repo, path)?;
        if std::fs::symlink_metadata(&abs).is_ok() {
            git_host::trash(&abs)?;
        }
        Ok(())
    }

    pub(super) fn commit_seen(&self, repo: &str, req: &CommitReq, cancel: &CancelFlag) -> Result<String, GitError> {
        let args = commit_args(&req.message, req.amend).ok_or(GitError::InvalidName)?;
        let top = self.top_level(repo)?;
        let merge = git_host::merge_state(&top)?;
        if req.amend && (merge.is_some() || !git_host::head_unpushed(&top)) {
            return Err(GitError::Blocked(PUSHED));
        }
        let now = self.index_stamp(repo)?;
        if now != req.seen {
            return Err(GitError::Blocked(MOVED));
        }
        if !req.amend && !now.staged && merge.as_deref() != Some("merge") {
            return Err(GitError::Blocked(NOTHING));
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        match exec(&Run { repo: &top, args: &refs, input: None, timeout: COMMIT_TIMEOUT, cancel: Some(cancel.as_ref()), env: Env::Hooks }) {
            Ok(o) if o.code == 0 => Ok(self.head_line(&top).unwrap_or_else(|_| commit_summary(&o.out))),
            Ok(o) => {
                let msg = [&o.err, &o.out].into_iter().map(|s| first_lines(s)).find(|m| !m.is_empty());
                Err(GitError::Rejected(msg.unwrap_or_else(|| format!("git commit exit {}", o.code))))
            }
            Err(e) => {
                if self.landed(&top, &now.head, req.amend) {
                    return self.head_line(&top);
                }
                Err(if e == GitError::Blocked(CANCELLED) { GitError::Blocked(STOPPED) } else { e })
            }
        }
    }

    pub(super) fn worktree_add(&self, repo: &str, path: &str, branch: &str) -> Result<(), GitError> {
        if std::path::Path::new(path).exists() {
            return Err(GitError::Rejected(format!("exists: {path}")));
        }
        let existing = self.branches(repo).map(|b| b.iter().any(|b| b.name == branch)).unwrap_or(false);
        let args = worktree_add_args(path, branch, existing).ok_or(GitError::InvalidName)?;
        self.write_for(repo, &args, None, Env::Hooks).map(drop)
    }

    pub(super) fn switch_to(&self, repo: &str, name: &str) -> Result<(), GitError> {
        let args = switch_args(name).ok_or(GitError::InvalidName)?;
        self.write_for(repo, &args, None, Env::Hooks).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::git::{GitDiffSide, GitSource};
    use crate::vm::git_patch::DiffPatch;
    use std::path::Path;

    #[test]
    fn writes_only_use_allowed_commands() {
        let all = [
            stage_args(),
            unstage_args(),
            unstage_first_args(),
            apply_args(GitPatchAction::Stage),
            apply_args(GitPatchAction::Unstage),
            apply_args(GitPatchAction::Discard),
            discard_args(&GitFileChange::new("a", GitChangeKind::Modified, false)),
            commit_args("msg", false).unwrap_or_default(),
            commit_args("msg", true).unwrap_or_default(),
        ];
        for a in all {
            assert!(WRITE_COMMANDS.contains(&a[0].as_str()), "{a:?}");
            assert!(!a.iter().any(|x| x == "--force" || x == "-D" || x == "push" || x == "reset" || x == "--no-verify" || x == "clean"));
        }
        assert_eq!(switch_args("feat/x").map(|a| a[0].clone()).as_deref(), Some(SWITCH_COMMAND));
        let p = if cfg!(windows) { "C:/w/a-wt/x" } else { "/w/a-wt/x" };
        assert_eq!(worktree_add_args(p, "x", false).unwrap_or_default(), ["worktree", "add", "-b", "x", p]);
        assert_eq!(worktree_add_args(p, "x", true).unwrap_or_default(), ["worktree", "add", p, "x"]);
        assert!(worktree_add_args("rel/x", "x", false).is_none() && worktree_add_args(p, "-f", false).is_none());
        assert!(switch_args("-f").is_none());
        assert!(commit_args("   ", true).is_none());
    }

    fn commit(git: &ProcessGitSource, repo: &str, message: &str) -> Result<String, GitError> {
        let req = CommitReq { message: message.into(), amend: false, seen: git.stamp(repo)? };
        git.commit(repo, &req, &CancelFlag::default())
    }

    fn sh(dir: &Path, args: &[&str]) -> bool {
        std::process::Command::new("git").arg("-C").arg(dir).args(args).output().is_ok_and(|o| o.status.success())
    }

    #[test]
    fn stage_hunk_commit_and_switch_in_temp_repo() {
        let dir = std::env::temp_dir().join(format!("orrery-win-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        if !sh(&dir, &["init", "-q", "-b", "main"]) {
            return;
        }
        sh(&dir, &["config", "user.email", "t@example.com"]);
        sh(&dir, &["config", "user.name", "t"]);
        sh(&dir, &["config", "commit.gpgsign", "false"]);
        let body: String = (1..=30).map(|i| format!("line {i}\n")).collect();
        std::fs::write(dir.join("a.txt"), &body).expect("write");
        let repo = dir.to_string_lossy().into_owned();
        let git = ProcessGitSource::default();
        git.stage(&repo, &["a.txt".into()]).expect("stage");
        let first = commit(&git, &repo, "init").expect("commit");
        assert!(first.ends_with("init"), "{first}");
        std::fs::write(dir.join("a.txt"), body.replace("line 2\n", "line two\n").replace("line 28\n", "line 28b\n")).expect("edit");
        let change = git.status(&repo).expect("status").remove(0);
        let patch = DiffPatch::parse(&git.diff_side(&repo, &change, GitDiffSide::Unstaged).expect("diff"));
        assert_eq!(patch.hunks.len(), 2);
        git.apply(&repo, &patch.patch(0, GitPatchAction::Stage).expect("hunk"), GitPatchAction::Stage).expect("apply");
        let after = git.status(&repo).expect("status").remove(0);
        assert!(after.staged && after.unstaged);
        let staged = DiffPatch::parse(&git.diff_side(&repo, &after, GitDiffSide::Staged).expect("cached"));
        assert_eq!(staged.hunks.len(), 1);
        git.apply(&repo, &staged.patch(0, GitPatchAction::Unstage).expect("hunk"), GitPatchAction::Unstage).expect("unstage hunk");
        assert!(!git.status(&repo).expect("status")[0].staged);
        let seen = git.file_guard(&repo, &after).expect("guard");
        git.discard(&repo, &after, seen).expect("discard");
        assert!(git.status(&repo).expect("status").is_empty());
        assert!(sh(&dir, &["branch", "side"]));
        git.switch_branch(&repo, "side").expect("switch");
        assert!(git.branches(&repo).expect("branches").iter().any(|b| b.current && b.name == "side"));
        assert_eq!(commit(&git, &repo, "  "), Err(GitError::InvalidName));
        assert_eq!(commit(&git, &repo, "nothing"), Err(GitError::Blocked(NOTHING)));
        let wt = crate::vm::git::worktree_path(&repo, "feat/wt");
        git.add_worktree(&repo, &wt, "feat/wt").expect("worktree add");
        assert!(Path::new(&wt).join("a.txt").exists());
        assert!(matches!(git.add_worktree(&repo, &wt, "feat/wt"), Err(GitError::Rejected(_))));
        assert!(git.worktrees(&repo).expect("list").iter().any(|w| w.branch.as_deref() == Some("feat/wt")));
        let _ = std::fs::remove_dir_all(Path::new(&wt).parent().unwrap_or(Path::new(&wt)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
