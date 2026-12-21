use super::model::{ChangesState, Confirm, Phase};
use crate::vm::git::{GitChangeKind, GitError, GitFileChange};
use crate::vm::git_flow::{CommitReq, ConflictDoc, HeadInfo, IndexStamp, MOVED, TreeGuard};
use crate::vm::git_patch::DiffPatch;
use std::rc::Rc;

pub const PREVIEW_LINES: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct DiscardPlan {
    pub change: GitFileChange,
    pub guard: Option<u64>,
    pub preview: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscardAllPlan {
    pub changes: Vec<GitFileChange>,
    pub guards: Option<Vec<u64>>,
    pub staged: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StashForm {
    pub untracked: bool,
    pub has_untracked: bool,
    pub guard: Option<TreeGuard>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConflictState {
    pub path: String,
    pub doc: Option<Rc<ConflictDoc>>,
    pub failed: Option<&'static str>,
    pub rev: u64,
}

impl ConflictState {
    pub fn loading(path: &str) -> ConflictState {
        ConflictState { path: path.to_owned(), doc: None, failed: None, rev: 0 }
    }

    pub fn apply(&mut self, res: Result<ConflictDoc, GitError>) {
        match res {
            Ok(doc) => {
                self.failed = None;
                if self.doc.as_deref() != Some(&doc) {
                    self.rev += 1;
                    self.doc = Some(Rc::new(doc));
                }
            }
            Err(e) => {
                self.rev += 1;
                self.doc = None;
                self.failed = Some(super::model::error_key(&e));
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlowState {
    pub stamp: Option<IndexStamp>,
    pub head: Option<HeadInfo>,
    pub amend: bool,
    pub merge: Option<String>,
    pub committing: bool,
    pub settling: bool,
    pub stash: Option<StashForm>,
    pub conflict: Option<ConflictState>,
}

impl FlowState {
    pub fn set_stamp(&mut self, stamp: Option<IndexStamp>) {
        if stamp.as_ref().map(|s| &s.head) != self.stamp.as_ref().map(|s| &s.head) {
            self.amend = false;
            self.head = None;
        }
        self.stamp = stamp;
    }

    pub fn set_head(&mut self, head: Option<HeadInfo>) {
        self.head = head.filter(|h| self.stamp.as_ref().is_some_and(|s| s.head == h.hash));
        self.amend &= self.head.is_some();
    }

    pub fn can_amend(&self) -> bool {
        self.head.is_some() && self.merge.is_none()
    }

    pub fn amending(&self) -> bool {
        self.amend && self.can_amend()
    }
}

pub fn is_conflict(f: &GitFileChange) -> bool {
    f.kind == GitChangeKind::Conflicted
}

pub fn stage_paths(f: &GitFileChange, stage: bool) -> Vec<String> {
    if stage && f.staged { vec![f.path.clone()] } else { f.paths() }
}

pub fn stage_targets(files: &[GitFileChange], stage: bool) -> Vec<String> {
    files.iter().filter(|f| !is_conflict(f) && if stage { f.unstaged } else { f.staged }).flat_map(|f| stage_paths(f, stage)).collect()
}

pub fn discard_all_targets(files: &[GitFileChange]) -> Vec<GitFileChange> {
    files.iter().filter(|f| f.unstaged && !is_conflict(f)).cloned().collect()
}

pub fn discard_staged_targets(files: &[GitFileChange]) -> Vec<GitFileChange> {
    files.iter().filter(|f| f.staged && !is_conflict(f)).cloned().collect()
}

pub fn discard_preview(diff: &str) -> Vec<String> {
    DiffPatch::parse(diff).hunks.iter().flat_map(|h| h.iter().skip(1)).take(PREVIEW_LINES).cloned().collect()
}

pub fn discard_reason(kind: GitChangeKind) -> &'static str {
    match kind {
        GitChangeKind::Untracked => "changes.discard.why.untracked",
        GitChangeKind::Deleted => "changes.discard.why.deleted",
        _ => "changes.discard.why.modified",
    }
}

pub fn merge_key(kind: &str) -> &'static str {
    match kind {
        "rebase" => "changes.merge.kind.rebase",
        "cherry-pick" => "changes.merge.kind.cherryPick",
        "revert" => "changes.merge.kind.revert",
        "squash" => "changes.merge.kind.squash",
        _ => "changes.merge.kind.merge",
    }
}

impl Confirm {
    pub fn ready(&self) -> bool {
        match self {
            Confirm::DiscardFile(p) => p.guard.is_some(),
            Confirm::DiscardAll(p) => p.guards.is_some(),
            Confirm::AbortMerge { guard, .. } => guard.is_some(),
            _ => true,
        }
    }
}

impl ChangesState {
    pub fn has_conflicts(&self) -> bool {
        self.files.iter().any(is_conflict)
    }

    pub fn can_commit(&self, message: &str) -> bool {
        let content = self.staged_count() > 0 || self.flow.amending() || self.flow.merge.as_deref() == Some("merge");
        !self.busy && !self.flow.settling && !matches!(self.phase, Phase::Failed(_)) && content && !self.has_conflicts() && !message.trim().is_empty()
    }

    pub fn shows_commit_box(&self) -> bool {
        !self.files.is_empty() || self.flow.committing || self.flow.can_amend() || self.flow.merge.as_deref() == Some("merge")
    }

    pub fn can_stash(&self) -> bool {
        !self.busy && !self.files.is_empty() && !self.has_conflicts() && self.flow.merge.is_none()
    }

    pub fn commit_req(&self, message: String) -> Result<CommitReq, &'static str> {
        let seen = self.flow.stamp.clone().ok_or(MOVED)?;
        let amend = self.flow.amending();
        if amend && self.flow.head.as_ref().is_none_or(|h| h.hash != seen.head) {
            return Err(MOVED);
        }
        Ok(CommitReq { message, amend, seen })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::git_flow::ConflictFile;

    fn file(path: &str, kind: GitChangeKind, staged: bool, unstaged: bool) -> GitFileChange {
        GitFileChange { path: path.into(), old_path: None, kind, staged, unstaged }
    }

    fn stamp(head: &str) -> IndexStamp {
        IndexStamp { head: head.into(), branch: "refs/heads/main".into(), index: 1, staged: true }
    }

    #[test]
    fn stage_all_skips_files_in_conflict() {
        let files = [file("a", GitChangeKind::Modified, false, true), file("c", GitChangeKind::Conflicted, true, true), file("b", GitChangeKind::Added, true, false)];
        assert_eq!(stage_targets(&files, true), ["a"]);
        assert_eq!(stage_targets(&files, false), ["b"]);
    }

    #[test]
    fn discard_all_takes_every_unstaged_file_but_not_conflicts_or_staged_only_files() {
        let files = [file("a", GitChangeKind::Modified, false, true), file("c", GitChangeKind::Conflicted, true, true), file("b", GitChangeKind::Added, true, false), file("p", GitChangeKind::Modified, true, true), file("u", GitChangeKind::Untracked, false, true)];
        let paths: Vec<String> = discard_all_targets(&files).into_iter().map(|f| f.path).collect();
        assert_eq!(paths, ["a", "p", "u"]);
    }

    #[test]
    fn a_conflict_blocks_commit_and_is_not_counted_as_staged() {
        let mut s = ChangesState::default();
        s.set_files(Ok(vec![file("c", GitChangeKind::Conflicted, true, true)]));
        assert_eq!(s.staged_count(), 0);
        s.flow.merge = Some("merge".into());
        assert!(!s.can_commit("msg") && !s.can_stash());
        s.set_files(Ok(vec![]));
        assert!(s.can_commit("msg"));
        s.flow.merge = Some("rebase".into());
        assert!(!s.can_commit("msg"));
    }

    #[test]
    fn amend_is_dropped_when_head_moves() {
        let mut f = FlowState::default();
        f.set_stamp(Some(stamp("aaa")));
        let head = HeadInfo { hash: "aaa".into(), label: "aaa one".into(), message: "one".into() };
        f.set_head(Some(head.clone()));
        f.amend = true;
        f.set_stamp(Some(stamp("aaa")));
        assert!(f.amending());
        f.set_stamp(Some(stamp("bbb")));
        assert!(!f.amending() && !f.amend);
        f.set_head(Some(head));
        assert!(!f.can_amend());
    }

    #[test]
    fn a_clean_tree_keeps_the_commit_box_while_the_last_commit_can_be_amended() {
        let mut s = ChangesState::default();
        s.set_files(Ok(vec![]));
        s.flow.set_stamp(Some(stamp("aaa")));
        assert!(!s.shows_commit_box());
        s.flow.set_head(Some(HeadInfo { hash: "aaa".into(), label: "aaa one".into(), message: "one".into() }));
        assert!(s.shows_commit_box() && !s.can_commit("msg"));
        s.flow.amend = true;
        assert!(s.can_commit("msg"));
    }

    #[test]
    fn a_renamed_file_sends_its_old_path_only_when_git_still_knows_it() {
        let moved = |staged, unstaged| GitFileChange { old_path: Some("old".into()), ..file("new", GitChangeKind::Renamed, staged, unstaged) };
        assert_eq!(stage_paths(&moved(true, true), true), ["new"]);
        assert_eq!(stage_paths(&moved(false, true), true), ["new", "old"]);
        assert_eq!(stage_paths(&moved(true, false), false), ["new", "old"]);
    }

    #[test]
    fn commit_needs_a_stamp() {
        let mut s = ChangesState::default();
        assert_eq!(s.commit_req("m".into()), Err(MOVED));
        s.flow.set_stamp(Some(stamp("aaa")));
        assert!(s.commit_req("m".into()).is_ok_and(|r| !r.amend && r.seen.head == "aaa"));
    }

    #[test]
    fn conflict_revision_moves_only_with_the_text() {
        let doc = |t: &str| ConflictDoc::new(ConflictFile { text: t.into(), bom: false, mtime_ms: 1.0 });
        let mut c = ConflictState::loading("a");
        c.apply(Ok(doc("one\n")));
        c.apply(Ok(doc("one\n")));
        assert_eq!(c.rev, 1);
        c.apply(Ok(doc("two\n")));
        assert_eq!(c.rev, 2);
        c.apply(Err(GitError::Unavailable));
        assert!(c.doc.is_none() && c.failed.is_some());
    }

    #[test]
    fn preview_is_capped() {
        let body: String = (0..30).map(|i| format!("-{i}\n")).collect();
        let d = format!("--- a/x\n+++ b/x\n@@ -1,30 +0,0 @@\n{body}");
        assert_eq!(discard_preview(&d).len(), PREVIEW_LINES);
    }
}
