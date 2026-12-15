use super::git::{GitChangeKind, GitError, GitFileChange, GitPatchAction, commit_summary, is_valid_ref_name};
use super::git_process::{COMMIT_TIMEOUT, ProcessGitSource};

pub const WRITE_COMMANDS: [&str; 6] = ["add", "restore", "rm", "apply", "clean", "commit"];
pub const SWITCH_COMMAND: &str = "switch";
pub const COMMIT_MAX: usize = 20_000;

pub fn stage_args(paths: &[String]) -> Vec<String> {
    ["add", "--"].iter().map(|s| (*s).to_owned()).chain(paths.iter().cloned()).collect()
}

pub fn unstage_args(paths: &[String]) -> Vec<String> {
    ["restore", "--staged", "--"].iter().map(|s| (*s).to_owned()).chain(paths.iter().cloned()).collect()
}

pub fn unstage_fallback_args(paths: &[String]) -> Vec<String> {
    ["rm", "--cached", "-q", "--"].iter().map(|s| (*s).to_owned()).chain(paths.iter().cloned()).collect()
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
    let a: &[&str] = if change.kind == GitChangeKind::Untracked { &["clean", "-f", "-q", "--"] } else { &["restore", "--worktree", "--"] };
    a.iter().map(|s| (*s).to_owned()).chain(std::iter::once(change.path.clone())).collect()
}

pub fn commit_args(message: &str) -> Option<Vec<String>> {
    let m = message.trim();
    (!m.is_empty() && m.len() <= COMMIT_MAX).then(|| vec!["commit".to_owned(), "-m".to_owned(), m.to_owned()])
}

pub fn switch_args(name: &str) -> Option<Vec<String>> {
    is_valid_ref_name(name).then(|| vec![SWITCH_COMMAND.to_owned(), name.to_owned()])
}

fn first_lines(s: &str) -> String {
    s.lines().filter(|l| !l.trim().is_empty()).take(3).collect::<Vec<_>>().join("\n")
}

impl ProcessGitSource {
    pub(super) fn write(&self, repo: &str, args: &[String], input: Option<&str>, long: bool) -> Result<String, GitError> {
        let top = self.top_level(repo)?;
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let o = self.exec(&top, &refs, input, if long { COMMIT_TIMEOUT } else { self.timeout })?;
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
        self.write(repo, &stage_args(paths), None, false).map(drop)
    }

    pub(super) fn unstage_paths(&self, repo: &str, paths: &[String]) -> Result<(), GitError> {
        if paths.is_empty() {
            return Ok(());
        }
        match self.write(repo, &unstage_args(paths), None, false) {
            Err(GitError::Rejected(_)) => self.write(repo, &unstage_fallback_args(paths), None, false).map(drop),
            other => other.map(drop),
        }
    }

    pub(super) fn apply_patch(&self, repo: &str, patch: &str, action: GitPatchAction) -> Result<(), GitError> {
        self.write(repo, &apply_args(action), Some(patch), false).map(drop)
    }

    pub(super) fn discard_change(&self, repo: &str, change: &GitFileChange) -> Result<(), GitError> {
        self.write(repo, &discard_args(change), None, false).map(drop)
    }

    pub(super) fn commit_message(&self, repo: &str, message: &str) -> Result<String, GitError> {
        let args = commit_args(message).ok_or(GitError::InvalidName)?;
        self.write(repo, &args, None, true).map(|out| commit_summary(&out))
    }

    pub(super) fn switch_to(&self, repo: &str, name: &str) -> Result<(), GitError> {
        let args = switch_args(name).ok_or(GitError::InvalidName)?;
        self.write(repo, &args, None, false).map(drop)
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
        let c = GitFileChange::new("a", GitChangeKind::Untracked, false);
        let all = [
            stage_args(&["a".into()]),
            unstage_args(&["a".into()]),
            unstage_fallback_args(&["a".into()]),
            apply_args(GitPatchAction::Stage),
            apply_args(GitPatchAction::Unstage),
            apply_args(GitPatchAction::Discard),
            discard_args(&c),
            discard_args(&GitFileChange::new("a", GitChangeKind::Modified, false)),
            commit_args("msg").unwrap_or_default(),
        ];
        for a in all {
            assert!(WRITE_COMMANDS.contains(&a[0].as_str()), "{a:?}");
            assert!(!a.iter().any(|x| x == "--force" || x == "-D" || x == "push" || x == "reset"));
        }
        assert_eq!(switch_args("feat/x").map(|a| a[0].clone()).as_deref(), Some(SWITCH_COMMAND));
        assert!(switch_args("-f").is_none());
        assert!(commit_args("   ").is_none());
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
        let first = git.commit(&repo, "init").expect("commit");
        assert!(first.ends_with("init"), "{first}");
        std::fs::write(dir.join("a.txt"), body.replace("line 2\n", "line two\n").replace("line 28\n", "line 28b\n")).expect("edit");
        let change = git.status(&repo).expect("status").remove(0);
        let patch = DiffPatch::parse(&git.diff_side(&repo, &change, GitDiffSide::Unstaged).expect("diff"));
        assert_eq!(patch.hunks.len(), 2);
        git.apply(&repo, &patch.patch(0).expect("hunk"), GitPatchAction::Stage).expect("apply");
        let after = git.status(&repo).expect("status").remove(0);
        assert!(after.staged && after.unstaged);
        let staged = DiffPatch::parse(&git.diff_side(&repo, &after, GitDiffSide::Staged).expect("cached"));
        assert_eq!(staged.hunks.len(), 1);
        git.apply(&repo, &staged.patch(0).expect("hunk"), GitPatchAction::Unstage).expect("unstage hunk");
        assert!(!git.status(&repo).expect("status")[0].staged);
        git.discard(&repo, &after).expect("discard");
        assert!(git.status(&repo).expect("status").is_empty());
        assert!(sh(&dir, &["branch", "side"]));
        git.switch_branch(&repo, "side").expect("switch");
        assert!(git.branches(&repo).expect("branches").iter().any(|b| b.current && b.name == "side"));
        assert_eq!(git.commit(&repo, "  "), Err(GitError::InvalidName));
        assert!(matches!(git.commit(&repo, "nothing"), Err(GitError::Rejected(_))));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
