use super::actions::WriteDone;
use super::model::Note;
use super::view::ChangesView;
use crate::vm::git_flow::{CancelFlag, CommitReq};
use gpui::{App, Context, Global};
use std::collections::HashMap;
use std::sync::atomic::Ordering;

#[derive(Default)]
struct Drafts(HashMap<String, String>);

impl Global for Drafts {}

pub fn draft(repo: &str, cx: &App) -> String {
    cx.try_global::<Drafts>().and_then(|d| d.0.get(repo).cloned()).unwrap_or_default()
}

pub fn keep_draft(repo: &str, text: &str, cx: &mut App) {
    let drafts = cx.default_global::<Drafts>();
    if text.is_empty() {
        drafts.0.remove(repo);
    } else {
        drafts.0.insert(repo.to_owned(), text.to_owned());
    }
}

pub(super) fn drop_draft(repo: &str, message: &str, cx: &mut App) {
    if draft(repo, cx) == message {
        keep_draft(repo, "", cx);
    }
}

impl ChangesView {
    pub(super) fn begin_commit(&mut self) -> CancelFlag {
        let flag = CancelFlag::default();
        self.cancel = Some(flag.clone());
        self.state.flow.committing = true;
        flag
    }

    pub(super) fn end_commit(&mut self) {
        self.cancel = None;
        self.state.flow.committing = false;
    }

    pub fn commit(&mut self, cx: &mut Context<Self>) {
        if self.state.confirm.is_some() || self.state.flow.stash.is_some() {
            return;
        }
        let message = self.commit_input.read(cx).text().to_owned();
        if !self.state.can_commit(&message) {
            return;
        }
        let req = match self.state.commit_req(message) {
            Ok(req) => req,
            Err(key) => {
                self.state.note = Some(Note::Key(key));
                self.load(cx);
                cx.notify();
                return;
            }
        };
        if crate::vm::prefs_store::try_get(cx).is_none_or(|p| p.secret_guard) {
            self.scan_then_commit(req, cx);
        } else {
            self.begin_commit();
            self.commit_now(req, cx);
        }
    }

    pub(super) fn commit_now(&mut self, req: CommitReq, cx: &mut Context<Self>) {
        let cancel = self.cancel.clone().unwrap_or_default();
        self.write(cx, move |g, r| g.commit(r, &req, &cancel).map(|summary| WriteDone::Commit { summary, message: req.message }));
    }

    pub fn cancel_commit(&mut self, cx: &mut Context<Self>) {
        if let Some(flag) = &self.cancel {
            flag.store(true, Ordering::SeqCst);
        }
        cx.notify();
    }

    pub(super) fn committed(&mut self, summary: String, message: &str, cx: &mut Context<Self>) {
        self.state.note = Some(Note::Committed(summary));
        self.state.flow.amend = false;
        if self.commit_input.read(cx).text() == message {
            self.commit_input.update(cx, |i, cx| i.set_text("", cx));
        }
    }

    pub(super) fn amended_text(&self) -> Option<String> {
        self.state.flow.head.as_ref().filter(|_| self.state.flow.amend).map(|h| h.message.clone())
    }

    pub(super) fn drop_amend_text(&mut self, amended: Option<String>, cx: &mut Context<Self>) {
        if let Some(old) = amended
            && !self.state.flow.amend
            && self.commit_input.read(cx).text() == old
        {
            self.commit_input.update(cx, |i, cx| i.set_text("", cx));
        }
    }

    pub fn toggle_amend(&mut self, cx: &mut Context<Self>) {
        let Some(old) = self.state.flow.head.as_ref().filter(|_| self.state.flow.can_amend()).map(|h| h.message.clone()) else { return };
        self.state.flow.amend = !self.state.flow.amend;
        let text = self.commit_input.read(cx).text();
        if self.state.flow.amend && text.trim().is_empty() {
            self.commit_input.update(cx, |i, cx| i.set_text(&old, cx));
        } else if !self.state.flow.amend && text == old {
            self.commit_input.update(cx, |i, cx| i.set_text("", cx));
        }
        cx.notify();
    }
}
