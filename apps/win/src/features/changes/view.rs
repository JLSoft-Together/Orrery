use super::model::{ChangesState, DiffBuild, build_diff_opts, build_fetched};
use super::sel_state::TextSel;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{CodeScroll, FieldSize, SplitScroll, TextArea, TextAreaEvent, TextInput};
use crate::vm::comments::CommentTarget;
use crate::vm::git::{GitDiffSide, GitNumstat, GitSource};
use crate::vm::git_flow::CancelFlag;
use crate::vm::notes::NoteStore;
use crate::vm::pane_input::PaneInput;
use crate::vm::prefs::SidePanel;
use crate::vm::prefs_store;
use crate::vm::watch::RepoWatcher;
use core_vm::diff::DiffLayout;
use gpui::{AnyView, App, AppContext, Context, Entity, FocusHandle, Focusable, Subscription, Task, actions};
use std::rc::Rc;
use std::sync::Arc;

actions!(changes, [ToggleChangesSide, ToggleChangesWrap, CommitStaged, ToggleDiffOptions]);

pub type OpenSourceFn = Rc<dyn Fn(&str, &str, usize, &mut App)>;

pub type OpenLogFn = Rc<dyn Fn(&str, &mut App)>;

pub type OnBranchFn = Rc<dyn Fn(Option<String>, &mut App)>;

pub struct HeaderParts {
    pub views: Vec<AnyView>,
    pub on_branch: OnBranchFn,
}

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
    Options,
}

pub struct ChangesView {
    pub(super) repo: String,
    pub(super) deps: ChangesDeps,
    pub(super) state: ChangesState,
    pub(super) menu: Option<Menu>,
    pub(super) commit_input: Entity<TextArea>,
    pub(super) cancel: Option<CancelFlag>,
    pub(super) confirm_seq: u64,
    pub(super) conflict_seq: u64,
    pub(super) stash_input: Entity<TextInput>,
    pub(super) open_log: Option<OpenLogFn>,
    pub(super) open_push: Option<OpenLogFn>,
    pub(super) comment_input: Entity<TextInput>,
    pub(super) code: CodeScroll,
    pub(super) ctx: Option<(gpui::Point<gpui::Pixels>, usize)>,
    pub(super) tsel: TextSel,
    pub(super) split: SplitScroll,
    pub(super) wrapped: super::render_split_wrap::SplitWrap,
    pub(super) review: Option<super::review::ReviewHook>,
    pub(super) pics: crate::features::changes::pics::ImageSlot,
    pub(super) shown: Option<(String, GitDiffSide)>,
    pub(super) opt_ix: Option<usize>,
    pub(super) open_source: Option<OpenSourceFn>,
    pub(super) compact: Option<super::compact::OpenDiffFn>,
    pub(super) refreshes: usize,
    pub(super) numstat: GitNumstat,
    pub(super) collapsed: super::sections::Collapsed,
    pub(super) file_list: super::sections::FileList,
    pub(super) header: Vec<AnyView>,
    pub(super) on_branch: Option<OnBranchFn>,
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
        let draft = super::commit::draft(&repo, cx);
        let commit_input = cx.new(|cx| {
            let mut area = TextArea::new("changes-commit", t(cx, "changes.commit.placeholder"), cx).max_lines(6);
            if !draft.is_empty() {
                area.set_text(&draft, cx);
            }
            area
        });
        let comment_input = cx.new(|cx| TextInput::new(t(cx, "changes.comment.placeholder"), Some(Icon::Comment), cx));
        let stash_input = cx.new(|cx| TextInput::new(t(cx, "changes.stash.name"), None, cx).named("changes-stash").framed(FieldSize::Lg));
        let subs = vec![
            cx.subscribe(&commit_input, |v: &mut ChangesView, _, ev: &TextAreaEvent, cx| match ev {
                TextAreaEvent::Changed(text) => {
                    super::commit::keep_draft(&v.repo, text, cx);
                    cx.notify();
                }
                TextAreaEvent::Submit => v.commit(cx),
            }),
            cx.observe(&commit_input, |_, _, cx| cx.notify()),
            cx.observe(&comment_input, |_, _, cx| cx.notify()),
        ];
        let watch = deps.watcher.watch(&repo).map(|h| {
            cx.spawn(async move |this, cx| {
                while h.tick().await {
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
            cancel: None,
            confirm_seq: 0,
            conflict_seq: 0,
            stash_input,
            open_log: None,
            open_push: None,
            comment_input,
            code: CodeScroll::default(),
            ctx: None,
            tsel: TextSel::default(),
            split: SplitScroll::default(),
            wrapped: Default::default(),
            review: None,
            pics: Default::default(),
            shown: None,
            opt_ix: None,
            open_source: None,
            compact: None,
            refreshes: 0,
            numstat: GitNumstat::default(),
            collapsed: Default::default(),
            file_list: Default::default(),
            header: Vec::new(),
            on_branch: None,
            token: 0,
            status_token: 0,
            focus: cx.focus_handle(),
            _watch: watch,
            _subs: subs,
        };
        v.state.opts = super::opts::read_opts(cx);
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
        let task = cx.background_spawn(async move {
            let stamp = git.stamp(&repo).ok();
            (stamp, git.status(&repo), git.branches(&repo).unwrap_or_default())
        });
        cx.spawn(async move |this, cx| {
            let (stamp, result, branches) = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.status_token != mine {
                    return;
                }
                v.state.flow.settling = false;
                let amended = v.amended_text();
                v.state.flow.set_stamp(stamp.filter(|_| result.is_ok()));
                v.drop_amend_text(amended, cx);
                v.state.branches = branches;
                let current = v.state.current_branch().map(str::to_owned);
                if let Some(f) = v.on_branch.clone() {
                    f(current, cx);
                }
                if let Some(keep) = v.state.set_files(result).filter(|_| v.compact.is_none()) {
                    v.select(&keep.path, true, cx);
                }
                v.load_flow(mine, cx);
                v.load_numstat(mine, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn load_numstat(&mut self, mine: u64, cx: &mut Context<Self>) {
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { git.numstat(&repo).unwrap_or_default() });
        cx.spawn(async move |this, cx| {
            let numstat = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.status_token == mine && v.numstat != numstat {
                    v.numstat = numstat;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn load_flow(&mut self, mine: u64, cx: &mut Context<Self>) {
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { (git.merge_state(&repo).ok().flatten(), git.amend_target(&repo).ok().flatten()) });
        cx.spawn(async move |this, cx| {
            let (merge, head) = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.status_token == mine {
                    v.state.flow.merge = merge;
                    let amended = v.amended_text();
                    v.state.flow.set_head(head);
                    v.drop_amend_text(amended, cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn select(&mut self, path: &str, force: bool, cx: &mut Context<Self>) {
        if !force && self.state.selected.as_deref() == Some(path) {
            return;
        }
        let Some(change) = self.state.change(path).cloned() else {
            self.state.jump = None;
            return;
        };
        if !force {
            self.state.side = super::model::side_for(&change);
        }
        self.state.begin_diff(path);
        self.sync_conflict(&change, cx);
        self.token += 1;
        let mine = self.token;
        let (git, repo, side, opts) = (self.deps.git.clone(), self.repo.clone(), self.state.side, self.state.opts);
        let key = (change.path.clone(), side);
        let task = cx.background_spawn(async move { build_fetched(git.diff_side_ws(&repo, &change, side, opts.whitespace), &change.path, &opts) });
        self.await_build(task, mine, key, cx);
        cx.notify();
    }

    pub(super) fn rebuild(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.state.selected.clone() else { return };
        if self.state.diff_loading || self.state.diff.failed.is_some() || super::model_opts::needs_refetch(&self.state.diff.opts(), &self.state.opts) {
            self.select(&path, true, cx);
            return;
        }
        self.token += 1;
        let mine = self.token;
        let (text, opts, key) = (self.state.diff.text.clone(), self.state.opts, (path.clone(), self.state.side));
        let task = cx.background_spawn(async move { build_diff_opts(&text, &path, &opts) });
        self.await_build(task, mine, key, cx);
        cx.notify();
    }

    pub(super) fn is_shown(&self, path: &str, side: GitDiffSide) -> bool {
        self.state.selected.as_deref() == Some(path) && self.state.side == side && self.shown.as_ref().is_some_and(|(p, s)| p == path && *s == side)
    }

    fn await_build(&mut self, task: Task<DiffBuild>, mine: u64, key: (String, GitDiffSide), cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let build = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.token != mine {
                    return;
                }
                let same = v.shown.as_ref() == Some(&key) && v.state.diff.text == build.text && v.state.diff.failed == build.failed && v.state.diff.opts == build.opts;
                let moved = v.shown.as_ref().map(|k| &k.0) != Some(&key.0);
                if !same {
                    v.ctx = None;
                    v.tsel.reset_swallowing();
                }
                v.code.sync(build.list_len());
                v.split.set_counts(build.split.left.len(), build.split.right.len());
                if moved {
                    v.split.reset();
                }
                let jumped = v.state.jump.is_some();
                v.state.set_diff(build);
                v.sync_pairs();
                if moved {
                    v.wrapped.scroll.scroll_to(0);
                }
                v.shown = Some(key);
                if jumped || (!same && !moved && v.state.opts.layout == DiffLayout::Split) {
                    v.reveal_current();
                }
                cx.notify();
            });
        })
        .detach();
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
        self.reveal_current();
        cx.notify();
    }

    pub fn side_panel(&self, cx: &App) -> SidePanel {
        prefs_store::try_get(cx).map(|p| p.changes_side).unwrap_or_default()
    }

    pub fn first_visible_row(&self, cx: &App) -> usize {
        let wrap = self.wrap(cx);
        if wrap && self.split_active() { self.wrapped.scroll.visible(true).start } else { self.code.visible(wrap).start }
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
