use super::git::{GitError, GitFileChange, GitSource};
use super::git_flow::{ConflictFile, HeadInfo, IndexStamp, MARKERS, MERGING, MOVED, NO_ABORT, NO_MERGE, NOT_FILE, TOO_LARGE, TreeGuard, has_markers};
use super::git_host;
use super::git_process::{MAX_OUTPUT, ProcessGitSource};
use std::fs::Metadata;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{ErrorKind, Read};
use std::path::Path;

const HASH_MAX: u64 = 64 << 20;

fn hash_meta(m: &Metadata, h: &mut DefaultHasher) {
    (m.len(), m.is_dir(), m.modified().ok()).hash(h);
}

fn hash_content(path: &Path, h: &mut DefaultHasher) -> std::io::Result<()> {
    let mut f = std::fs::File::open(path)?;
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        h.write(&buf[..n]);
    }
}

impl ProcessGitSource {
    pub(super) fn abs(&self, repo: &str, path: &str) -> Result<String, GitError> {
        let p = format!("{}/{path}", self.top_level(repo)?.trim_end_matches('/'));
        Ok(if cfg!(windows) { p.replace('/', "\\") } else { p })
    }

    pub(super) fn index_stamp(&self, repo: &str) -> Result<IndexStamp, GitError> {
        let top = self.top_level(repo)?;
        let head = self.run(&top, &["rev-parse", "--verify", "-q", "HEAD"], &[0, 1])?.trim().to_owned();
        let branch = self.run(&top, &["symbolic-ref", "-q", "HEAD"], &[0, 1])?.trim().to_owned();
        let raw = self.run(&top, &["diff", "--cached", "--raw", "-z", "--no-renames", "--no-abbrev"], &[0])?;
        if raw.len() >= MAX_OUTPUT {
            return Err(GitError::Blocked(TOO_LARGE));
        }
        let mut h = DefaultHasher::new();
        raw.hash(&mut h);
        Ok(IndexStamp { head, branch, index: h.finish(), staged: !raw.trim().is_empty() })
    }

    pub(super) fn guard_file(&self, repo: &str, change: &GitFileChange) -> Result<u64, GitError> {
        let top = self.top_level(repo)?;
        let mut h = DefaultHasher::new();
        self.run(&top, &["ls-files", "-s", "-z", "--", &change.path], &[0])?.hash(&mut h);
        let full = self.abs(repo, &change.path)?;
        let path = Path::new(&full);
        let refused = |_| GitError::Blocked(NOT_FILE);
        match std::fs::symlink_metadata(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => 0u8.hash(&mut h),
            Err(e) => return Err(refused(e)),
            Ok(m) if m.is_dir() => return Err(GitError::Blocked(NOT_FILE)),
            Ok(m) => {
                hash_meta(&m, &mut h);
                if m.is_symlink() {
                    std::fs::read_link(path).map_err(refused)?.hash(&mut h);
                } else if m.len() <= HASH_MAX {
                    hash_content(path, &mut h).map_err(refused)?;
                }
            }
        }
        Ok(h.finish())
    }

    pub(super) fn merge_kind(&self, repo: &str) -> Result<Option<String>, GitError> {
        git_host::merge_state(&self.top_level(repo)?)
    }

    pub(super) fn guard_tree(&self, repo: &str) -> Result<TreeGuard, GitError> {
        let stamp = self.index_stamp(repo)?;
        let files = self.status(repo)?;
        let mut h = DefaultHasher::new();
        for f in &files {
            (&f.path, &f.old_path, f.kind, f.staged, f.unstaged).hash(&mut h);
            match std::fs::symlink_metadata(self.abs(repo, &f.path)?) {
                Ok(m) => hash_meta(&m, &mut h),
                Err(_) => 0u8.hash(&mut h),
            }
        }
        Ok(TreeGuard { stamp, files: h.finish(), count: files.len(), merge: self.merge_kind(repo)? })
    }

    pub(super) fn head_line(&self, top: &str) -> Result<String, GitError> {
        let out = self.run(top, &["log", "-1", "--format=%H%x00%s"], &[0])?;
        let (hash, subject) = out.trim().split_once('\0').ok_or(GitError::Failed(0))?;
        Ok(format!("{} {subject}", hash.get(..7).unwrap_or(hash)))
    }

    pub(super) fn landed(&self, top: &str, before: &str, message: &str) -> bool {
        let head = self.run(top, &["rev-parse", "--verify", "-q", "HEAD"], &[0, 1]).unwrap_or_default();
        let body = self.run(top, &["log", "-1", "--format=%B"], &[0]).unwrap_or_default();
        !head.trim().is_empty() && head.trim() != before && body.trim() == message.trim()
    }

    pub(super) fn local_head(&self, repo: &str) -> Result<Option<HeadInfo>, GitError> {
        let top = self.top_level(repo)?;
        let hash = self.run(&top, &["rev-parse", "--verify", "-q", "HEAD"], &[0, 1])?.trim().to_owned();
        if hash.is_empty() || !git_host::head_unpushed(&top) {
            return Ok(None);
        }
        let label = self.head_line(&top)?;
        Ok(hash.starts_with(label.split(' ').next().unwrap_or("-")).then_some(HeadInfo { hash, label }))
    }

    pub(super) fn abort_seen(&self, repo: &str, seen: &TreeGuard) -> Result<(), GitError> {
        let kind = seen.merge.as_deref().ok_or(GitError::Blocked(NO_MERGE))?;
        if !git_host::can_abort(kind) {
            return Err(GitError::Blocked(NO_ABORT));
        }
        if self.guard_tree(repo)? != *seen {
            return Err(GitError::Blocked(MOVED));
        }
        git_host::abort(&self.top_level(repo)?, kind)
    }

    pub(super) fn stash_seen(&self, repo: &str, name: &str, untracked: bool, seen: &TreeGuard) -> Result<(), GitError> {
        if seen.merge.is_some() {
            return Err(GitError::Blocked(MERGING));
        }
        if self.guard_tree(repo)? != *seen {
            return Err(GitError::Blocked(MOVED));
        }
        git_host::stash(&self.top_level(repo)?, name, untracked)
    }

    pub(super) fn conflict_read(&self, repo: &str, path: &str) -> Result<ConflictFile, GitError> {
        git_host::read_text(&self.abs(repo, path)?)
    }

    pub(super) fn conflict_write(&self, repo: &str, path: &str, seen: &ConflictFile, next: &str) -> Result<ConflictFile, GitError> {
        git_host::write_text(&self.top_level(repo)?, &self.abs(repo, path)?, seen, next)
    }

    pub(super) fn conflict_done(&self, repo: &str, path: &str, seen: &ConflictFile) -> Result<(), GitError> {
        if has_markers(&seen.text) {
            return Err(GitError::Blocked(MARKERS));
        }
        if self.conflict_read(repo, path)? != *seen {
            return Err(GitError::Blocked(MOVED));
        }
        self.stage_paths(repo, &[path.to_owned()])
    }
}
