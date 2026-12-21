use super::git::{GitBranch, GitChangeKind, GitDiffSide, GitError, GitFileChange, GitNumstat, GitPatchAction, GitSource, GitWorktree, is_valid_ref_name};
use super::git_flow::{CancelFlag, CommitReq, HeadInfo, IndexStamp, MOVED, TreeGuard};
use parking_lot::Mutex;
use std::hash::{DefaultHasher, Hash, Hasher};

const SAMPLE_HEAD: &str = "1a2b3c4";

const SAMPLE_COUNTS: [(&str, usize, usize); 3] = [("apps/win/src/features/rail/rows.rs", 5, 2), ("apps/win/src/vm/worktrees.rs", 40, 0), ("apps/win/src/features/changes/very/long/nested/directory/structure/render_diff_comments.rs", 12, 4)];

pub const SAMPLE_DIFF: &str = "diff --git a/apps/win/src/features/rail/rows.rs b/apps/win/src/features/rail/rows.rs\n--- a/apps/win/src/features/rail/rows.rs\n+++ b/apps/win/src/features/rail/rows.rs\n@@ -40,7 +40,9 @@ pub fn flatten(tree: &RailTree, folded: &HashSet<String>) -> Vec<RailRow> {\n     let mut out = Vec::new();\n-    for m in &tree.machines {\n-        push_machine(m, folded, &mut out);\n+    for m in tree.machines.iter() {\n+        if m.session_count > 0 || !m.info.is_local() {\n+            push_machine(m, folded, &mut out);\n+        }\n     }\n     out\n }\n@@ -88,4 +90,5 @@ fn push_machine(m: &MachineNode, folded: &HashSet<String>, out: &mut Vec<RailRow>) {\n     let key = m.info.id.clone();\n+    let name = m.info.name.trim();\n     out.push(RailRow::machine(m, folded.contains(&key)));\n }\n";

struct SampleState {
    files: Vec<GitFileChange>,
    branches: Vec<GitBranch>,
}

pub struct SampleGitSource {
    state: Mutex<SampleState>,
    log: Mutex<Vec<String>>,
}

impl Default for SampleGitSource {
    fn default() -> Self {
        let c = |path: &str, kind| GitFileChange::new(path, kind, false);
        let mut staged = c("apps/win/src/vm/worktrees.rs", GitChangeKind::Added);
        (staged.staged, staged.unstaged) = (true, false);
        let files = vec![
            c("apps/win/src/features/rail/rows.rs", GitChangeKind::Modified),
            c("apps/win/src/features/rail/view.rs", GitChangeKind::Modified),
            staged,
            c("apps/win/src/features/changes/very/long/nested/directory/structure/render_diff_comments.rs", GitChangeKind::Modified),
            c("docs/notes.md", GitChangeKind::Untracked),
        ];
        let b = |name: &str, current| GitBranch { name: name.into(), current };
        SampleGitSource {
            state: Mutex::new(SampleState { files, branches: vec![b("master", true), b("feat/native-ui", false), b("fix/crop-oom", false)] }),
            log: Mutex::new(Vec::new()),
        }
    }
}

impl SampleGitSource {
    pub fn log(&self) -> Vec<String> {
        self.log.lock().clone()
    }

    fn record(&self, line: String) {
        self.log.lock().push(line);
    }

    fn mark(&self, paths: &[String], staged: bool) {
        for f in self.state.lock().files.iter_mut().filter(|f| paths.contains(&f.path)) {
            (f.staged, f.unstaged) = (staged, !staged);
        }
    }
}

fn files_hash(files: &[GitFileChange]) -> u64 {
    let mut h = DefaultHasher::new();
    for f in files {
        (&f.path, f.staged, f.unstaged).hash(&mut h);
    }
    h.finish()
}

impl GitSource for SampleGitSource {
    fn status(&self, _: &str) -> Result<Vec<GitFileChange>, GitError> {
        Ok(self.state.lock().files.clone())
    }

    fn diff(&self, _: &str, _: &GitFileChange) -> Result<String, GitError> {
        Ok(SAMPLE_DIFF.to_owned())
    }

    fn numstat(&self, _: &str) -> Result<GitNumstat, GitError> {
        let mut out = GitNumstat::default();
        for f in &self.state.lock().files {
            let Some((_, a, r)) = SAMPLE_COUNTS.iter().find(|(p, _, _)| *p == f.path) else { continue };
            for (on, side) in [(f.unstaged, GitDiffSide::Unstaged), (f.staged, GitDiffSide::Staged)] {
                if on {
                    out = out.with(side, &f.path, *a, *r);
                }
            }
        }
        Ok(out)
    }

    fn diff_side(&self, _: &str, change: &GitFileChange, side: GitDiffSide) -> Result<String, GitError> {
        let has = match side {
            GitDiffSide::Unstaged => change.unstaged,
            GitDiffSide::Staged => change.staged,
        };
        Ok(if has { SAMPLE_DIFF.to_owned() } else { String::new() })
    }

    fn worktrees(&self, repo: &str) -> Result<Vec<GitWorktree>, GitError> {
        let main = repo.trim_end_matches('/').to_owned();
        let wt = |path: String, branch: &str| GitWorktree { path, branch: Some(branch.into()), ..Default::default() };
        Ok(vec![wt(main.clone(), "master"), wt(format!("{main}-wt/feat-native-ui"), "feat/native-ui"), wt(format!("{main}-wt/fix-crop"), "fix/crop-oom")])
    }

    fn branches(&self, _: &str) -> Result<Vec<GitBranch>, GitError> {
        Ok(self.state.lock().branches.clone())
    }

    fn stage(&self, _: &str, paths: &[String]) -> Result<(), GitError> {
        self.record(format!("stage {}", paths.join(",")));
        self.mark(paths, true);
        Ok(())
    }

    fn unstage(&self, _: &str, paths: &[String]) -> Result<(), GitError> {
        self.record(format!("unstage {}", paths.join(",")));
        self.mark(paths, false);
        Ok(())
    }

    fn apply(&self, _: &str, patch: &str, action: GitPatchAction) -> Result<(), GitError> {
        let path = patch.lines().find_map(|l| l.strip_prefix("+++ b/")).unwrap_or_default().to_owned();
        self.record(format!("apply {action:?} {path}"));
        if let Some(f) = self.state.lock().files.iter_mut().find(|f| f.path == path) {
            match action {
                GitPatchAction::Stage => f.staged = true,
                GitPatchAction::Unstage => f.staged = false,
                GitPatchAction::Discard => {}
            }
        }
        Ok(())
    }

    fn file_guard(&self, _: &str, change: &GitFileChange) -> Result<u64, GitError> {
        Ok(files_hash(std::slice::from_ref(change)))
    }

    fn stamp(&self, _: &str) -> Result<IndexStamp, GitError> {
        let s = self.state.lock();
        let staged: Vec<GitFileChange> = s.files.iter().filter(|f| f.staged).cloned().collect();
        let branch = s.branches.iter().find(|b| b.current).map(|b| b.name.clone()).unwrap_or_default();
        Ok(IndexStamp { head: SAMPLE_HEAD.into(), branch, index: files_hash(&staged), staged: !staged.is_empty() })
    }

    fn amend_target(&self, _: &str) -> Result<Option<HeadInfo>, GitError> {
        Ok(Some(HeadInfo { hash: SAMPLE_HEAD.into(), label: format!("{SAMPLE_HEAD} Flatten rail rows"), message: "Flatten rail rows".into() }))
    }

    fn tree_guard(&self, repo: &str) -> Result<TreeGuard, GitError> {
        let stamp = self.stamp(repo)?;
        let files = self.state.lock().files.clone();
        Ok(TreeGuard { stamp, files: files_hash(&files), count: files.len(), merge: None })
    }

    fn stash(&self, repo: &str, name: &str, untracked: bool, seen: &TreeGuard) -> Result<(), GitError> {
        if self.tree_guard(repo)? != *seen {
            return Err(GitError::Blocked(MOVED));
        }
        self.state.lock().files.retain(|f| f.kind == GitChangeKind::Untracked && !untracked);
        self.record(format!("stash {name} untracked={untracked}"));
        Ok(())
    }

    fn discard(&self, repo: &str, change: &GitFileChange, seen: u64) -> Result<(), GitError> {
        if self.file_guard(repo, change)? != seen {
            return Err(GitError::Blocked(MOVED));
        }
        self.record(format!("discard {}", change.path));
        self.state.lock().files.retain(|f| f.path != change.path);
        Ok(())
    }

    fn discard_staged(&self, repo: &str, change: &GitFileChange, seen: u64) -> Result<(), GitError> {
        if self.file_guard(repo, change)? != seen {
            return Err(GitError::Blocked(MOVED));
        }
        self.record(format!("discard-staged {}", change.path));
        self.state.lock().files.retain(|f| f.path != change.path);
        Ok(())
    }

    fn commit(&self, repo: &str, req: &CommitReq, _: &CancelFlag) -> Result<String, GitError> {
        let m = req.message.trim();
        if m.is_empty() {
            return Err(GitError::InvalidName);
        }
        if self.stamp(repo)? != req.seen {
            return Err(GitError::Blocked(MOVED));
        }
        let mut s = self.state.lock();
        if !req.amend && !s.files.iter().any(|f| f.staged) {
            return Err(GitError::Rejected("nothing to commit".into()));
        }
        s.files.retain(|f| f.unstaged);
        for f in &mut s.files {
            f.staged = false;
        }
        drop(s);
        self.record(format!("{} {m}", if req.amend { "amend" } else { "commit" }));
        Ok(format!("1a2b3c4 {}", m.lines().next().unwrap_or_default()))
    }

    fn switch_branch(&self, _: &str, name: &str) -> Result<(), GitError> {
        if !is_valid_ref_name(name) {
            return Err(GitError::InvalidName);
        }
        let mut s = self.state.lock();
        if !s.branches.iter().any(|b| b.name == name) {
            return Err(GitError::Rejected(format!("unknown branch {name}")));
        }
        for b in &mut s.branches {
            b.current = b.name == name;
        }
        drop(s);
        self.record(format!("switch {name}"));
        Ok(())
    }

    fn add_worktree(&self, _: &str, path: &str, branch: &str) -> Result<(), GitError> {
        if !is_valid_ref_name(branch) {
            return Err(GitError::InvalidName);
        }
        self.record(format!("worktree add {path} {branch}"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_tracks_writes() {
        let g = SampleGitSource::default();
        let p = "apps/win/src/features/rail/rows.rs".to_owned();
        g.stage("/r", std::slice::from_ref(&p)).expect("stage");
        assert!(g.status("/r").expect("s")[0].staged);
        assert_eq!(g.commit("/r", &CommitReq { message: "Fix".into(), amend: false, seen: g.stamp("/r").expect("stamp") }, &CancelFlag::default()).expect("c"), "1a2b3c4 Fix");
        assert!(g.status("/r").expect("s").iter().all(|f| !f.staged));
        assert!(g.switch_branch("/r", "fix/crop-oom").is_ok());
        assert!(g.branches("/r").expect("b").iter().any(|b| b.current && b.name == "fix/crop-oom"));
        assert_eq!(g.log().len(), 3);
    }
}
