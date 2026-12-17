use super::git::{GitDiffSide, GitError, GitFileChange, GitSource};
use super::git_exec::MAX_OUTPUT;
use super::git_flow::{CANCELLED, CancelFlag};
use super::secret_diff::scan_diff;
use super::secret_guard::SecretHit;
use std::sync::atomic::Ordering;

pub const SCAN_FAILED: &str = "changes.err.scan";

pub fn scan_files<G: GitSource + ?Sized>(git: &G, repo: &str, files: &[GitFileChange], cancel: &CancelFlag) -> Result<Vec<SecretHit>, GitError> {
    let mut parts = Vec::with_capacity(files.len());
    for f in files {
        if cancel.load(Ordering::SeqCst) {
            return Err(GitError::Blocked(CANCELLED));
        }
        let diff = git.diff_side(repo, f, GitDiffSide::Staged)?;
        if diff.len() >= MAX_OUTPUT {
            return Err(GitError::Blocked(SCAN_FAILED));
        }
        parts.push((f.path.clone(), diff));
    }
    Ok(scan_diff(&staged_patch(&parts)))
}

pub fn staged_patch(parts: &[(String, String)]) -> String {
    let mut out = String::new();
    for (path, diff) in parts {
        if !diff.starts_with("diff --git ") {
            out.push_str(&format!("diff --git a/{path} b/{path}\n"));
        }
        out.push_str(diff);
        if !diff.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Broken(Result<String, GitError>);

    impl GitSource for Broken {
        fn status(&self, _: &str) -> Result<Vec<GitFileChange>, GitError> {
            Ok(Vec::new())
        }

        fn diff(&self, _: &str, _: &GitFileChange) -> Result<String, GitError> {
            self.0.clone()
        }

        fn worktrees(&self, _: &str) -> Result<Vec<crate::vm::git::GitWorktree>, GitError> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn a_failed_or_cut_diff_is_an_error_not_a_clean_scan() {
        let files = [GitFileChange::new("a", crate::vm::git::GitChangeKind::Modified, true)];
        assert_eq!(scan_files(&Broken(Err(GitError::TimedOut)), "/r", &files, &CancelFlag::default()), Err(GitError::TimedOut));
        assert!(scan_files(&Broken(Ok("x".repeat(MAX_OUTPUT))), "/r", &files, &CancelFlag::default()).is_err());
        assert_eq!(scan_files(&Broken(Ok("@@ -0,0 +1 @@\n+let x = 1;\n".into())), "/r", &files, &CancelFlag::default()), Ok(Vec::new()));
    }

    #[test]
    fn staged_patch_adds_headers_so_hits_carry_the_path() {
        let parts = vec![
            ("a/.env".to_owned(), "@@ -0,0 +1 @@\n+TOKEN=ghp_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6".to_owned()),
            ("b.rs".to_owned(), "diff --git a/b.rs b/b.rs\n@@ -1 +1 @@\n+let x = 1;\n".to_owned()),
        ];
        let p = staged_patch(&parts);
        assert!(p.starts_with("diff --git a/a/.env b/a/.env\n"));
        assert_eq!(p.matches("diff --git").count(), 2);
        let hits = scan_diff(&p);
        assert!(hits.iter().all(|h| h.path == "a/.env"));
        assert!(!hits.is_empty());
    }
}
