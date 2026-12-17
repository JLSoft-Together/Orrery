use super::actions::{WriteDone, error_note};
use super::flow::{ConflictState, StashForm, is_conflict};
use super::model::{Confirm, Note};
use super::view::ChangesView;
use crate::vm::git::{GitChangeKind, GitError, GitFileChange};
use crate::vm::git_flow::{ConflictDoc, MOVED, pick_block};
use crate::vm::git_log::{local_offset_min, now_ms};
use core_vm::git_view::default_stash_name;
use core_vm::merge::Pick;
use gpui::{AppContext, Context, Focusable, Window};
use std::rc::Rc;

impl ChangesView {
    pub(super) fn sync_conflict(&mut self, change: &GitFileChange, cx: &mut Context<Self>) {
        self.conflict_seq += 1;
        if !is_conflict(change) {
            self.state.flow.conflict = None;
            return;
        }
        if self.state.flow.conflict.as_ref().is_none_or(|c| c.path != change.path) {
            self.state.flow.conflict = Some(ConflictState::loading(&change.path));
        }
        let mine = self.conflict_seq;
        let (git, repo, path) = (self.deps.git.clone(), self.repo.clone(), change.path.clone());
        let task = cx.background_spawn(async move { git.read_conflict(&repo, &path).map(ConflictDoc::new) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.conflict_seq != mine {
                    return;
                }
                if let Some(c) = v.state.flow.conflict.as_mut() {
                    c.apply(res);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn shown_conflict(&self, rev: u64) -> Option<(String, Rc<ConflictDoc>)> {
        let c = self.state.flow.conflict.as_ref().filter(|c| c.rev == rev && self.state.selected.as_deref() == Some(c.path.as_str()))?;
        Some((c.path.clone(), c.doc.clone()?))
    }

    fn conflict_moved(&mut self, cx: &mut Context<Self>) {
        self.state.note = Some(Note::Key(MOVED));
        if let Some(change) = self.state.current().cloned() {
            self.sync_conflict(&change, cx);
        }
        cx.notify();
    }

    pub fn take(&mut self, index: usize, pick: Pick, rev: u64, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        let Some((path, doc)) = self.shown_conflict(rev) else {
            self.conflict_moved(cx);
            return;
        };
        self.state.busy = true;
        self.state.note = None;
        self.conflict_seq += 1;
        let mine = self.conflict_seq;
        let (git, repo, file, target) = (self.deps.git.clone(), self.repo.clone(), doc.file.clone(), path.clone());
        let task = cx.background_spawn(async move {
            let next = pick_block(&file.text, index, pick)?;
            git.write_conflict(&repo, &target, &file, &next).map(ConflictDoc::new)
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                v.state.busy = false;
                let open = v.state.flow.conflict.as_ref().is_some_and(|c| c.path == path);
                match res {
                    Ok(doc) if open && v.conflict_seq == mine => {
                        if let Some(c) = v.state.flow.conflict.as_mut() {
                            c.apply(Ok(doc));
                        }
                    }
                    Ok(_) if open => {
                        if let Some(change) = v.state.current().cloned() {
                            v.sync_conflict(&change, cx);
                        }
                    }
                    Ok(_) => {}
                    Err(GitError::Blocked(MOVED)) if open => v.conflict_moved(cx),
                    Err(e) => v.state.note = Some(error_note(&e, cx)),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn mark_resolved(&mut self, rev: u64, cx: &mut Context<Self>) {
        let Some((path, doc)) = self.shown_conflict(rev) else {
            self.conflict_moved(cx);
            return;
        };
        let file = doc.file.clone();
        self.write(cx, move |g, r| g.mark_resolved(r, &path, &file).map(|_| WriteDone::Plain));
    }

    pub fn edit_conflict(&mut self, line: usize, cx: &mut Context<Self>) {
        let (Some(open), Some(path)) = (self.open_source.clone(), self.state.selected.clone()) else { return };
        open(&self.repo, &path, line, &mut **cx);
    }

    fn fill_guard(&mut self, cx: &mut Context<Self>) {
        self.confirm_seq += 1;
        let mine = self.confirm_seq;
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { git.tree_guard(&repo) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.confirm_seq != mine {
                    return;
                }
                match res {
                    Ok(seen) => {
                        let mut moved = false;
                        if let Some(Confirm::AbortMerge { kind, guard }) = v.state.confirm.as_mut() {
                            moved = seen.merge.as_ref() != Some(&*kind);
                            *guard = Some(seen);
                        } else if let Some(form) = v.state.flow.stash.as_mut() {
                            form.guard = Some(seen);
                        }
                        if moved {
                            v.state.confirm = None;
                            v.state.note = Some(Note::Key(MOVED));
                            v.load(cx);
                        }
                    }
                    Err(e) => {
                        if matches!(v.state.confirm, Some(Confirm::AbortMerge { .. })) {
                            v.state.confirm = None;
                        }
                        v.state.flow.stash = None;
                        v.state.note = Some(error_note(&e, cx));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn request_abort(&mut self, cx: &mut Context<Self>) {
        if self.state.busy || self.state.confirm.is_some() {
            return;
        }
        let Some(kind) = self.state.flow.merge.clone() else { return };
        self.state.confirm = Some(Confirm::AbortMerge { kind, guard: None });
        self.fill_guard(cx);
        cx.notify();
    }

    pub fn open_stash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.can_stash() || self.state.confirm.is_some() {
            return;
        }
        let name = default_stash_name(self.state.current_branch(), now_ms(), &local_offset_min);
        self.stash_input.update(cx, |i, cx| i.set_text(&name, cx));
        let has_untracked = self.state.files.iter().any(|f| f.kind == GitChangeKind::Untracked);
        self.state.flow.stash = Some(StashForm { untracked: false, has_untracked, guard: None });
        let focus = self.stash_input.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.fill_guard(cx);
        cx.notify();
    }

    pub fn close_stash(&mut self, cx: &mut Context<Self>) {
        self.state.flow.stash = None;
        cx.notify();
    }

    pub fn toggle_stash_untracked(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = self.state.flow.stash.as_mut() {
            form.untracked = form.has_untracked && !form.untracked;
        }
        cx.notify();
    }

    pub fn submit_stash(&mut self, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        let Some(StashForm { untracked, guard: Some(seen), .. }) = self.state.flow.stash.clone() else { return };
        let name = self.stash_input.read(cx).text().trim().to_owned();
        self.state.flow.stash = None;
        self.write(cx, move |g, r| g.stash(r, &name, untracked, &seen).map(|_| WriteDone::Stash(name)));
    }
}
