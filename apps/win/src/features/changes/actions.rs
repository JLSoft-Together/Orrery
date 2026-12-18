use super::flow::{DiscardPlan, discard_preview, is_conflict, stage_paths, stage_targets};
use super::model::{Confirm, Note, error_key};
use super::view::ChangesView;
use crate::ui::i18n::t;
use crate::vm::git::{GitDiffSide, GitError, GitPatchAction, GitSource, GitStageState};
use crate::vm::git_flow::{CONFLICTS, HunkSeen};
use gpui::{AppContext, Context};
use std::sync::Arc;

pub enum WriteDone {
    Plain,
    Commit { summary: String, message: String },
    Stash(String),
}

pub(super) fn error_note(e: &GitError, cx: &gpui::App) -> Note {
    match e {
        GitError::Rejected(msg) => Note::Failed(msg.clone()),
        GitError::Stash(code) => Note::Failed(t(cx, &core_vm::git_view::stash_error_key(code)).to_string()),
        other => Note::Key(error_key(other)),
    }
}

impl ChangesView {
    pub(super) fn write(&mut self, cx: &mut Context<Self>, op: impl FnOnce(&dyn GitSource, &str) -> Result<WriteDone, GitError> + Send + 'static) {
        if self.state.busy {
            return;
        }
        self.state.busy = true;
        self.state.note = None;
        let (git, repo): (Arc<dyn GitSource>, String) = (self.deps.git.clone(), self.repo.clone());
        let done_repo = repo.clone();
        let task = cx.background_spawn(async move { op(git.as_ref(), &repo) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            if let Ok(WriteDone::Commit { message, .. }) = &result {
                cx.update(|cx| super::commit::drop_draft(&done_repo, message, cx));
            }
            let _ = this.update(cx, |v, cx| {
                v.state.busy = false;
                v.state.flow.settling = true;
                v.end_commit();
                match result {
                    Ok(WriteDone::Commit { summary, message }) => v.committed(summary, &message, cx),
                    Ok(WriteDone::Stash(name)) => v.state.note = Some(Note::Stashed(name)),
                    Ok(WriteDone::Plain) => {}
                    Err(e) => v.state.note = Some(error_note(&e, cx)),
                }
                v.load(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn toggle_stage(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(f) = self.state.change(path).cloned() else { return };
        if is_conflict(&f) {
            self.state.note = Some(Note::Key(CONFLICTS));
            cx.notify();
            return;
        }
        let undo = f.stage_state() == GitStageState::Staged;
        let paths = stage_paths(&f, !undo);
        if undo {
            self.write(cx, move |g, r| g.unstage(r, &paths).map(|_| WriteDone::Plain));
        } else {
            self.write(cx, move |g, r| g.stage(r, &paths).map(|_| WriteDone::Plain));
        }
    }

    pub fn stage_all(&mut self, stage: bool, cx: &mut Context<Self>) {
        let paths: Vec<String> = stage_targets(&self.state.files, stage);
        if paths.is_empty() {
            return;
        }
        self.write(cx, move |g, r| if stage { g.stage(r, &paths) } else { g.unstage(r, &paths) }.map(|_| WriteDone::Plain));
    }

    pub fn hunk_action(&mut self, hunk: usize, action: GitPatchAction, cx: &mut Context<Self>) {
        if !self.state.can_apply_hunks() {
            return;
        }
        let (Some(text), Some(path)) = (self.state.diff.patch.patch(hunk, action), self.state.selected.clone()) else { return };
        let side = self.state.side;
        if !self.is_shown(&path, side) {
            return;
        }
        if action == GitPatchAction::Discard {
            self.state.confirm = Some(Confirm::DiscardHunk { path, hunk, side, patch: text, preview: self.state.diff.patch.preview(hunk, 12) });
            cx.notify();
            return;
        }
        self.apply_patch(text, action, cx);
    }

    pub(super) fn apply_patch(&mut self, text: String, action: GitPatchAction, cx: &mut Context<Self>) {
        let Some(change) = self.state.current().cloned() else {
            self.state.note = Some(Note::Key("changes.err.moved"));
            cx.notify();
            return;
        };
        let seen = HunkSeen { side: self.state.side, ws: self.state.diff.opts().whitespace, diff: self.state.diff.text.clone() };
        self.write(cx, move |g, r| g.apply_seen(r, &change, &seen, &text, action).map(|_| WriteDone::Plain));
    }

    pub fn request_discard(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(change) = self.state.change(path).filter(|f| f.unstaged && !is_conflict(f)).cloned() else { return };
        self.state.confirm = Some(Confirm::DiscardFile(DiscardPlan { change: change.clone(), guard: None, preview: Vec::new() }));
        self.confirm_seq += 1;
        let mine = self.confirm_seq;
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move {
            let guard = git.file_guard(&repo, &change)?;
            Ok::<_, GitError>((guard, discard_preview(&git.diff_side(&repo, &change, GitDiffSide::Unstaged)?)))
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.confirm_seq != mine {
                    return;
                }
                let Some(Confirm::DiscardFile(plan)) = v.state.confirm.as_mut() else { return };
                match res {
                    Ok((guard, preview)) => {
                        plan.guard = Some(guard);
                        plan.preview = preview;
                    }
                    Err(e) => {
                        v.state.confirm = None;
                        v.state.note = Some(error_note(&e, cx));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn request_switch(&mut self, name: &str, cx: &mut Context<Self>) {
        self.menu = None;
        if self.state.branches.iter().any(|b| b.name == name && b.current) || !self.state.branches.iter().any(|b| b.name == name) {
            cx.notify();
            return;
        }
        if self.state.files.is_empty() {
            let name = name.to_owned();
            self.write(cx, move |g, r| g.switch_branch(r, &name).map(|_| WriteDone::Plain));
        } else {
            self.state.confirm = Some(Confirm::SwitchBranch(name.to_owned()));
            cx.notify();
        }
    }

    pub fn confirm_pending(&mut self, cx: &mut Context<Self>) {
        if self.state.busy || !self.state.confirm.as_ref().is_some_and(Confirm::ready) {
            return;
        }
        let Some(pending) = self.state.confirm.take() else { return };
        match pending {
            Confirm::DiscardFile(DiscardPlan { change, guard: Some(seen), .. }) => self.write(cx, move |g, r| g.discard(r, &change, seen).map(|_| WriteDone::Plain)),
            Confirm::AbortMerge { guard: Some(seen), .. } => self.write(cx, move |g, r| g.abort_merge(r, &seen).map(|_| WriteDone::Plain)),
            Confirm::DiscardAll(plan) => self.run_discard_all(plan, cx),
            Confirm::DiscardFile(_) | Confirm::AbortMerge { .. } => {}
            Confirm::DiscardHunk { path, hunk, side, patch, .. } => {
                let same = self.is_shown(&path, side) && self.state.can_apply_hunks() && self.state.diff.patch.patch(hunk, GitPatchAction::Discard).as_deref() == Some(patch.as_str());
                if same {
                    self.apply_patch(patch, GitPatchAction::Discard, cx);
                } else {
                    self.state.note = Some(Note::Key("changes.err.moved"));
                    cx.notify();
                }
            }
            Confirm::RevertBlock { path, block, side, patch, .. } => self.apply_revert(&path, block, side, patch, cx),
            Confirm::SwitchBranch(name) => self.write(cx, move |g, r| g.switch_branch(r, &name).map(|_| WriteDone::Plain)),
            Confirm::Secrets { req, .. } => {
                self.begin_commit();
                self.commit_now(req, cx);
            }
        }
    }

    pub fn cancel_pending(&mut self, cx: &mut Context<Self>) {
        self.state.confirm = None;
        cx.notify();
    }

    pub fn dismiss_note(&mut self, cx: &mut Context<Self>) {
        self.state.note = None;
        cx.notify();
    }
}
