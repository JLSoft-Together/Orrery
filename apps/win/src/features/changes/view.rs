use super::model::{ChangesState, build_diff};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{CodeScroll, TextInput};
use crate::vm::comments::CommentTarget;
use crate::vm::git::{GitDiffSide, GitSource};
use crate::vm::notes::NoteStore;
use crate::vm::pane_input::PaneInput;
use crate::vm::prefs::SidePanel;
use crate::vm::prefs_store;
use crate::vm::watch::RepoWatcher;
use gpui::{App, AppContext, Context, Entity, FocusHandle, Focusable, Subscription, Task, actions};
use std::rc::Rc;
use std::sync::Arc;

actions!(changes, [ToggleChangesSide, ToggleChangesWrap, CommitStaged]);

pub type TargetsFn = Rc<dyn Fn(&App) -> Vec<CommentTarget>>;

#[derive(Clone)]
pub struct ChangesDeps {
    pub git: Arc<dyn GitSource>,
    pub watcher: Arc<dyn RepoWatcher>,
    pub input: Arc<dyn PaneInput>,
    pub notes: Arc<dyn NoteStore>,
    pub targets: TargetsFn,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    Branches,
    Targets(Vec<CommentTarget>),
}

pub struct ChangesView {
    pub(super) repo: String,
    pub(super) deps: ChangesDeps,
    pub(super) state: ChangesState,
    pub(super) menu: Option<Menu>,
    pub(super) commit_input: Entity<TextInput>,
    pub(super) comment_input: Entity<TextInput>,
    pub(super) code: CodeScroll,
    pub(super) ctx: Option<(gpui::Point<gpui::Pixels>, usize)>,
    pub(super) refreshes: usize,
    token: u64,
    status_token: u64,
    pub(super) focus: FocusHandle,
    _watch: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl Focusable for ChangesView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl ChangesView {
    pub fn new(repo: String, deps: ChangesDeps, cx: &mut Context<Self>) -> ChangesView {
        let commit_input = cx.new(|cx| TextInput::new(t(cx, "changes.commit.placeholder"), Some(Icon::Commit), cx));
        let comment_input = cx.new(|cx| TextInput::new(t(cx, "changes.comment.placeholder"), Some(Icon::Comment), cx));
        let subs = vec![cx.observe(&commit_input, |_, _, cx| cx.notify()), cx.observe(&comment_input, |_, _, cx| cx.notify())];
        let watch = deps.watcher.watch(&repo).map(|h| {
            cx.spawn(async move |this, cx| {
                while h.ticks.recv().await.is_ok() {
                    if this.update(cx, |v, cx| v.refresh(cx)).is_err() {
                        break;
                    }
                }
            })
        });
        let mut v = ChangesView {
            repo,
            deps,
            state: ChangesState::default(),
            menu: None,
            commit_input,
            comment_input,
            code: CodeScroll::default(),
            ctx: None,
            refreshes: 0,
            token: 0,
            status_token: 0,
            focus: cx.focus_handle(),
            _watch: watch,
            _subs: subs,
        };
        v.load_notes(cx);
        v.load(cx);
        v
    }

    pub fn state(&self) -> &ChangesState {
        &self.state
    }

    pub fn refresh_count(&self) -> usize {
        self.refreshes
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refreshes += 1;
        self.load(cx);
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.status_token += 1;
        let mine = self.status_token;
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { (git.status(&repo), git.branches(&repo).unwrap_or_default()) });
        cx.spawn(async move |this, cx| {
            let (result, branches) = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.status_token != mine {
                    return;
                }
                v.state.branches = branches;
                if let Some(keep) = v.state.set_files(result) {
                    v.select(&keep.path, true, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn select(&mut self, path: &str, force: bool, cx: &mut Context<Self>) {
        if !force && self.state.selected.as_deref() == Some(path) {
            return;
        }
        let Some(change) = self.state.change(path).cloned() else { return };
        if !force {
            self.state.side = super::model::side_for(&change);
        }
        self.state.begin_diff(path);
        self.token += 1;
        let mine = self.token;
        let (git, repo, side) = (self.deps.git.clone(), self.repo.clone(), self.state.side);
        let task = cx.background_spawn(async move { build_diff(&git.diff_side(&repo, &change, side).unwrap_or_default(), &change.path) });
        cx.spawn(async move |this, cx| {
            let build = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.token == mine {
                    v.ctx = None;
                    v.code.sync(build.list_len());
                    v.state.set_diff(build);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub fn set_side(&mut self, side: GitDiffSide, cx: &mut Context<Self>) {
        if self.state.side == side {
            return;
        }
        self.state.side = side;
        self.state.expanded.clear();
        if let Some(p) = self.state.selected.clone() {
            self.select(&p, true, cx);
        }
    }

    pub fn wrap(&self, cx: &App) -> bool {
        prefs_store::try_get(cx).is_some_and(|p| p.code_wrap)
    }

    pub fn toggle_wrap(&mut self, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.code_wrap = !p.code_wrap);
        cx.notify();
    }

    pub fn side_panel(&self, cx: &App) -> SidePanel {
        prefs_store::try_get(cx).map(|p| p.changes_side).unwrap_or_default()
    }

    pub fn toggle_side(&mut self, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.changes_side.collapsed = !p.changes_side.collapsed);
        cx.notify();
    }

    pub fn set_side_width(&mut self, w: Option<f32>, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.changes_side.width = w);
        cx.notify();
    }

    pub fn toggle_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        self.menu = if self.menu.as_ref() == Some(&menu) { None } else { Some(menu) };
        cx.notify();
    }
}
