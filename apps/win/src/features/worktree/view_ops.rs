use super::ops::{self, Kind};
use super::view::{Busy, Note, WorktreeView};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::fetch::Fetch;
use crate::vm::git::GitSource;
use crate::vm::git_remote::{self, Access, OpError};
use gpui::{AppContext, Context, Entity};
use std::sync::Arc;

impl WorktreeView {
    pub fn set_git(&mut self, git: Arc<dyn GitSource>) {
        self.git = Some(git);
    }

    pub fn expanded(&self) -> Option<&str> {
        self.expanded.as_deref()
    }

    pub fn config(&self) -> Option<&Fetch<ops::Config>> {
        self.config.as_ref()
    }

    pub fn creating_input(&self) -> Option<Entity<TextInput>> {
        self.branch_input.as_ref().map(|(i, _)| i.clone())
    }

    pub fn toggle_files(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.expanded.as_deref() == Some(path) {
            self.expanded = None;
            cx.notify();
            return;
        }
        let Some((root, branch, base)) = self.row(path).and_then(|r| Some((r.root.clone(), r.branch.clone()?, self.compare_of(&r.path).map(|c| c.base.clone()).filter(|b| !b.is_empty()).or(r.base.clone())?))) else { return };
        self.expanded = Some(path.to_owned());
        self.diff = Fetch::Loading;
        let (mine, repo, shown) = (self.seq, self.repo.clone(), path.to_owned());
        git_remote::ask(cx, &repo, ops::DIFF, ops::diff_args(&root, &base, &branch), Access::Ask, move |v: &mut WorktreeView, reply, cx| {
            if v.seq == mine && v.expanded.as_deref() == Some(shown.as_str()) {
                v.diff = Fetch::from_result(ops::parse_diff(reply));
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn toggle_config(&mut self, cx: &mut Context<Self>) {
        if self.config.take().is_some() {
            cx.notify();
            return;
        }
        self.load_config(cx);
    }

    fn load_config(&mut self, cx: &mut Context<Self>) {
        self.config = Some(Fetch::Loading);
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, ops::CONFIG, ops::dir_args(&repo), Access::Ask, move |v: &mut WorktreeView, reply, cx| {
            if v.seq == mine && v.config.is_some() {
                v.config = Some(Fetch::from_result(ops::parse_config(reply)));
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn suggest(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_some() || !matches!(&self.config, Some(Fetch::Ready(c)) if !c.exists) {
            return;
        }
        self.busy = Some(Busy::Config);
        self.note = None;
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, ops::SUGGEST, ops::dir_args(&repo), Access::Ask, move |v: &mut WorktreeView, reply, cx| {
            if v.seq != mine {
                return;
            }
            v.busy = None;
            match ops::parse_suggested(reply) {
                Ok((path, existed)) => {
                    v.note = Some(Note::Suggested { path, existed });
                    v.load_config(cx);
                }
                Err(e) if e.cancelled() => {}
                Err(e) => v.note = Some(Note::Failed(e)),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn approve(&mut self, kind: Kind, cx: &mut Context<Self>) {
        if self.busy.is_some() || !matches!(&self.config, Some(Fetch::Ready(c)) if c.pending(kind)) {
            return;
        }
        self.busy = Some(Busy::Config);
        self.note = None;
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, ops::APPROVE, ops::approve_args(&repo, kind), Access::Ask, move |v: &mut WorktreeView, reply, cx| {
            if v.seq != mine {
                return;
            }
            v.busy = None;
            match ops::parse_approved(reply) {
                Ok(n) => {
                    v.note = Some(Note::Approved(n));
                    v.load_config(cx);
                }
                Err(e) if e.cancelled() => {}
                Err(e) => v.note = Some(Note::Failed(e)),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn open_create(&mut self, cx: &mut Context<Self>) {
        if self.branch_input.is_some() || self.busy.is_some() {
            return;
        }
        let input = cx.new(|cx| TextInput::new(t(cx, "w8.wt.new.hint"), Some(Icon::Branch), cx));
        let sub = cx.subscribe(&input, |_, _, _: &InputEvent, cx| cx.notify());
        self.branch_input = Some((input, sub));
        self.focus_pending = true;
        cx.notify();
    }

    pub fn cancel_create(&mut self, cx: &mut Context<Self>) {
        if self.busy != Some(Busy::Create) {
            self.branch_input = None;
            cx.notify();
        }
    }

    pub fn new_branch(&self, cx: &gpui::App) -> String {
        self.branch_input.as_ref().map(|(i, _)| i.read(cx).text().trim().to_owned()).unwrap_or_default()
    }

    pub fn new_path(&self, cx: &gpui::App) -> Option<String> {
        let main = self.rows().iter().map(|r| r.root.as_str()).find(|r| !r.is_empty()).unwrap_or(&self.repo);
        ops::new_path(main, &self.new_branch(cx))
    }

    pub fn can_create(&self, cx: &gpui::App) -> bool {
        self.busy.is_none() && self.git.is_some() && self.new_path(cx).is_some()
    }

    pub fn create_worktree(&mut self, cx: &mut Context<Self>) {
        if !self.can_create(cx) {
            return;
        }
        let (Some(git), Some(path)) = (self.git.clone(), self.new_path(cx)) else { return };
        let branch = self.new_branch(cx);
        self.busy = Some(Busy::Create);
        self.note = None;
        let (repo, p, b) = (self.repo.clone(), path, branch.clone());
        let task = cx.background_spawn(async move { git.add_worktree(&repo, &p, &b) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| match result {
                Ok(()) => {
                    v.branch_input = None;
                    v.settle(Some(Note::Created { branch }), cx);
                }
                Err(e) => {
                    let err: OpError = ops::git_op_error(&e);
                    v.settle(Some(Note::Failed(err)), cx);
                }
            });
        })
        .detach();
        cx.notify();
    }
}
