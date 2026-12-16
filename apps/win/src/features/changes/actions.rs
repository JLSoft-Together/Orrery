use super::model::{Confirm, Note};
use super::view::ChangesView;
use crate::vm::git::{GitError, GitPatchAction, GitSource, GitStageState};
use gpui::{AppContext, Context};
use std::sync::Arc;

pub enum WriteDone {
    Plain,
    Commit(String),
}

impl ChangesView {
    fn write(&mut self, cx: &mut Context<Self>, op: impl FnOnce(&dyn GitSource, &str) -> Result<WriteDone, GitError> + Send + 'static) {
        if self.state.busy {
            return;
        }
        self.state.busy = true;
        self.state.note = None;
        let (git, repo): (Arc<dyn GitSource>, String) = (self.deps.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { op(git.as_ref(), &repo) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.state.busy = false;
                match result {
                    Ok(WriteDone::Commit(summary)) => {
                        v.state.note = Some(Note::Committed(summary));
                        v.commit_input.update(cx, |i, cx| i.set_text("", cx));
                    }
                    Ok(WriteDone::Plain) => {}
                    Err(GitError::Rejected(msg)) => v.state.note = Some(Note::Failed(msg)),
                    Err(e) => v.state.note = Some(Note::Key(super::model::error_key(&e))),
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
        let paths = f.paths();
        if f.stage_state() == GitStageState::Staged {
            self.write(cx, move |g, r| g.unstage(r, &paths).map(|_| WriteDone::Plain));
        } else {
            self.write(cx, move |g, r| g.stage(r, &paths).map(|_| WriteDone::Plain));
        }
    }

    pub fn stage_all(&mut self, stage: bool, cx: &mut Context<Self>) {
        let paths: Vec<String> = self.state.files.iter().filter(|f| if stage { f.unstaged } else { f.staged }).flat_map(|f| f.paths()).collect();
        if paths.is_empty() {
            return;
        }
        self.write(cx, move |g, r| if stage { g.stage(r, &paths) } else { g.unstage(r, &paths) }.map(|_| WriteDone::Plain));
    }

    pub fn hunk_action(&mut self, hunk: usize, action: GitPatchAction, cx: &mut Context<Self>) {
        if !self.state.can_apply_hunks() {
            return;
        }
        let (Some(text), Some(path)) = (self.state.diff.patch.patch(hunk), self.state.selected.clone()) else { return };
        if action == GitPatchAction::Discard {
            self.state.confirm = Some(Confirm::DiscardHunk { path, hunk, preview: self.state.diff.patch.preview(hunk, 12) });
            cx.notify();
            return;
        }
        self.write(cx, move |g, r| g.apply(r, &text, action).map(|_| WriteDone::Plain));
    }

    pub(super) fn apply_patch(&mut self, text: String, action: GitPatchAction, cx: &mut Context<Self>) {
        self.write(cx, move |g, r| g.apply(r, &text, action).map(|_| WriteDone::Plain));
    }

    pub fn request_discard(&mut self, path: &str, cx: &mut Context<Self>) {
        if let Some(f) = self.state.change(path).filter(|f| f.unstaged).cloned() {
            self.state.confirm = Some(Confirm::DiscardFile(f));
            cx.notify();
        }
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
        let Some(pending) = self.state.confirm.take() else { return };
        match pending {
            Confirm::DiscardFile(f) => self.write(cx, move |g, r| g.discard(r, &f).map(|_| WriteDone::Plain)),
            Confirm::DiscardHunk { path, hunk, .. } => {
                if self.state.selected.as_deref() != Some(path.as_str()) {
                    return;
                }
                let Some(text) = self.state.diff.patch.patch(hunk) else { return };
                self.write(cx, move |g, r| g.apply(r, &text, GitPatchAction::Discard).map(|_| WriteDone::Plain));
            }
            Confirm::RevertBlock { path, block, side, patch, .. } => self.apply_revert(&path, block, side, patch, cx),
            Confirm::SwitchBranch(name) => self.write(cx, move |g, r| g.switch_branch(r, &name).map(|_| WriteDone::Plain)),
            Confirm::Secrets { message, .. } => self.commit_now(message, cx),
        }
    }

    pub fn cancel_pending(&mut self, cx: &mut Context<Self>) {
        self.state.confirm = None;
        cx.notify();
    }

    pub fn commit(&mut self, cx: &mut Context<Self>) {
        let message = self.commit_input.read(cx).text().to_owned();
        if !self.state.can_commit(&message) {
            return;
        }
        if crate::vm::prefs_store::try_get(cx).is_none_or(|p| p.secret_guard) {
            self.scan_then_commit(message, cx);
        } else {
            self.commit_now(message, cx);
        }
    }

    pub(super) fn commit_now(&mut self, message: String, cx: &mut Context<Self>) {
        self.write(cx, move |g, r| g.commit(r, &message).map(WriteDone::Commit));
    }

    pub fn dismiss_note(&mut self, cx: &mut Context<Self>) {
        self.state.note = None;
        cx.notify();
    }
}
