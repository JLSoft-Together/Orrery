use super::git::{GitChangeKind, GitError, GitFileChange, GitSource, GitWorktree, parse_status, parse_worktrees};
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const GIT_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_OUTPUT: usize = 8 << 20;
const POLL: Duration = Duration::from_millis(15);

pub struct ProcessGitSource {
    timeout: Duration,
}

impl Default for ProcessGitSource {
    fn default() -> Self {
        ProcessGitSource { timeout: GIT_TIMEOUT }
    }
}

fn command(repo: &str, args: &[&str]) -> Command {
    let mut c = Command::new("git");
    c.arg("-C").arg(repo).args(args);
    c.env("GIT_OPTIONAL_LOCKS", "0").env("GIT_TERMINAL_PROMPT", "0").env("LC_ALL", "C");
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

impl ProcessGitSource {
    pub fn run(&self, repo: &str, args: &[&str], ok_codes: &[i32]) -> Result<String, GitError> {
        let mut child = command(repo, args).spawn().map_err(|_| GitError::Unavailable)?;
        let mut out = child.stdout.take().ok_or(GitError::Unavailable)?;
        let reader = std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = out.by_ref().take(MAX_OUTPUT as u64).read_to_end(&mut buf);
            buf
        });
        let deadline = Instant::now() + self.timeout;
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
        let bytes = reader.join().unwrap_or_default();
        let code = status.code().unwrap_or(-1);
        if code == 128 {
            return Err(GitError::NotRepository);
        }
        if !ok_codes.contains(&code) {
            return Err(GitError::Failed(code));
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

impl GitSource for ProcessGitSource {
    fn status(&self, repo: &str) -> Result<Vec<GitFileChange>, GitError> {
        self.run(repo, &["status", "--porcelain=v1", "-z", "--untracked-files=all"], &[0]).map(|s| parse_status(&s))
    }

    fn diff(&self, repo: &str, change: &GitFileChange) -> Result<String, GitError> {
        if change.kind == GitChangeKind::Untracked {
            return self.run(repo, &["diff", "--no-color", "--no-index", "--", "/dev/null", &change.path], &[0, 1]);
        }
        let mut args = vec!["diff", "--no-color", "-M", "HEAD", "--"];
        if let Some(old) = &change.old_path {
            args.push(old);
        }
        args.push(&change.path);
        match self.run(repo, &args, &[0]) {
            Err(GitError::Failed(_)) => self.run(repo, &["diff", "--no-color", "--cached", "--", &change.path], &[0]),
            other => other,
        }
    }

    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError> {
        self.run(repo, &["worktree", "list", "--porcelain"], &[0]).map(|s| parse_worktrees(&s))
    }
}

pub struct SampleGitSource;

pub const SAMPLE_DIFF: &str = "diff --git a/apps/win/src/features/rail/rows.rs b/apps/win/src/features/rail/rows.rs\n--- a/apps/win/src/features/rail/rows.rs\n+++ b/apps/win/src/features/rail/rows.rs\n@@ -40,7 +40,9 @@ pub fn flatten(tree: &RailTree, folded: &HashSet<String>) -> Vec<RailRow> {\n     let mut out = Vec::new();\n-    for m in &tree.machines {\n-        push_machine(m, folded, &mut out);\n+    for m in tree.machines.iter() {\n+        if m.session_count > 0 || !m.info.is_local() {\n+            push_machine(m, folded, &mut out);\n+        }\n     }\n     out\n }\n";

impl GitSource for SampleGitSource {
    fn status(&self, _: &str) -> Result<Vec<GitFileChange>, GitError> {
        let c = |path: &str, kind| GitFileChange { path: path.into(), old_path: None, kind, staged: false };
        Ok(vec![
            c("apps/win/src/features/rail/rows.rs", GitChangeKind::Modified),
            c("apps/win/src/features/rail/view.rs", GitChangeKind::Modified),
            c("apps/win/src/vm/worktrees.rs", GitChangeKind::Added),
            c("docs/notes.md", GitChangeKind::Untracked),
        ])
    }

    fn diff(&self, _: &str, _: &GitFileChange) -> Result<String, GitError> {
        Ok(SAMPLE_DIFF.to_owned())
    }

    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError> {
        let main = repo.trim_end_matches('/').to_owned();
        let wt = |path: String, branch: &str| GitWorktree { path, branch: Some(branch.into()), ..Default::default() };
        Ok(vec![wt(main.clone(), "master"), wt(format!("{main}-wt/feat-native-ui"), "feat/native-ui"), wt(format!("{main}-wt/fix-crop"), "fix/crop-oom")])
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
        let tmp = std::env::temp_dir();
        assert!(matches!(git.status(&tmp.to_string_lossy()), Err(GitError::NotRepository | GitError::Unavailable)));
    }
}
