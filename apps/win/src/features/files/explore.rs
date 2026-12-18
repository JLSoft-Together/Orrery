use super::marks::{GitMarks, MarksGate};
use super::view::FilesView;
use crate::ui::i18n::t;
use crate::ui::kit::{InputEvent, TextInput, Timer};
use crate::vm::explorer_find::{Phase, SearchModel, TodoModel, todo_query};
use crate::vm::explorer_tabs::{ExplorerTab, enabled, settle};
use crate::vm::find::{FindSource, UnavailableFindSource, join_rel, line_of};
use crate::vm::prefs_store;
use crate::ui::tokens::Size;
use gpui::{AppContext as _, App, Context, Entity, FocusHandle, Focusable, ListAlignment, ListOffset, ListState, Subscription, Window};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const DEBOUNCE_MS: u64 = 250;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchOpt {
    Case,
    Word,
    Regex,
}

pub(super) struct ExplorePane {
    pub tab: ExplorerTab,
    pub repo: Option<bool>,
    pub src: Arc<dyn FindSource>,
    pub search: SearchModel,
    pub todo: TodoModel,
    pub input: Entity<TextInput>,
    pub search_list: ListState,
    pub todo_list: ListState,
    pub tabs_focus: FocusHandle,
    pub todo_more: bool,
    pub marks: GitMarks,
    marks_gate: MarksGate,
    pub debounce: Timer,
    cancel: Arc<AtomicBool>,
    todo_cancel: Arc<AtomicBool>,
    run: u64,
    scan: u64,
    _sub: Subscription,
}

impl ExplorePane {
    pub fn new(cx: &mut Context<FilesView>) -> ExplorePane {
        let input = cx.new(|cx| TextInput::search(t(cx, "files.search.placeholder"), "files-search", cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.on_search_text(q, cx),
        });
        let tab = prefs_store::try_get(cx).and_then(|p| p.explorer_tab.as_deref().and_then(ExplorerTab::parse)).unwrap_or_default();
        ExplorePane {
            tab,
            repo: None,
            src: Arc::new(UnavailableFindSource),
            search: SearchModel::default(),
            todo: TodoModel::default(),
            input,
            search_list: ListState::new(0, ListAlignment::Top, Size::PALETTE_LIST),
            todo_list: ListState::new(0, ListAlignment::Top, Size::PALETTE_LIST),
            tabs_focus: cx.focus_handle(),
            todo_more: false,
            marks: GitMarks::default(),
            marks_gate: MarksGate::default(),
            debounce: Timer::default(),
            cancel: Arc::new(AtomicBool::new(false)),
            todo_cancel: Arc::new(AtomicBool::new(false)),
            run: 0,
            scan: 0,
            _sub: sub,
        }
    }

    fn restart_search(&mut self) -> (Arc<AtomicBool>, u64) {
        self.cancel.store(true, Ordering::SeqCst);
        self.cancel = Arc::new(AtomicBool::new(false));
        self.run += 1;
        (self.cancel.clone(), self.run)
    }

    fn restart_scan(&mut self) -> (Arc<AtomicBool>, u64) {
        self.todo_cancel.store(true, Ordering::SeqCst);
        self.todo_cancel = Arc::new(AtomicBool::new(false));
        self.scan += 1;
        (self.todo_cancel.clone(), self.scan)
    }
}

impl Drop for ExplorePane {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.todo_cancel.store(true, Ordering::SeqCst);
    }
}

impl FilesView {
    pub fn tab(&self) -> ExplorerTab {
        self.explore.tab
    }

    pub fn repo(&self) -> Option<bool> {
        self.explore.repo
    }

    pub fn search_model(&self) -> &SearchModel {
        &self.explore.search
    }

    pub fn todo_model(&self) -> &TodoModel {
        &self.explore.todo
    }

    pub fn set_find_source(&mut self, src: Arc<dyn FindSource>, cx: &mut Context<Self>) {
        self.explore.src = src.clone();
        let root = self.tree.root.clone();
        let task = cx.background_spawn(async move { src.is_repo(&root) });
        cx.spawn(async move |this, cx| {
            let repo = task.await;
            let _ = this.update(cx, |v, cx| {
                v.explore.repo = Some(repo);
                v.load_marks(cx);
                let tab = settle(v.explore.tab, v.explore.repo);
                if tab == v.explore.tab {
                    v.ensure_todo(cx);
                } else {
                    v.apply_tab(tab, false, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_marks(&mut self, cx: &mut Context<Self>) {
        if self.explore.repo != Some(true) {
            return;
        }
        if self.explore.marks_gate.request() {
            self.spawn_marks(cx);
        }
    }

    pub fn marks_running(&self) -> bool {
        self.explore.marks_gate.running()
    }

    fn spawn_marks(&mut self, cx: &mut Context<Self>) {
        let (src, root) = (self.explore.src.clone(), self.tree.root.clone());
        let task = {
            let root = root.clone();
            cx.background_spawn(async move { src.marks(&root) })
        };
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.tree.root == root {
                    let marks = GitMarks::from_paths(&root, &found);
                    if marks != v.explore.marks {
                        v.explore.marks = marks;
                        cx.notify();
                    }
                }
                if v.explore.marks_gate.finish() {
                    v.spawn_marks(cx);
                }
            });
        })
        .detach();
    }

    pub fn marks(&self) -> &GitMarks {
        &self.explore.marks
    }

    pub fn set_tab(&mut self, tab: ExplorerTab, cx: &mut Context<Self>) {
        self.apply_tab(tab, true, cx);
    }

    fn apply_tab(&mut self, tab: ExplorerTab, persist: bool, cx: &mut Context<Self>) {
        if !enabled(tab, self.explore.repo) {
            return;
        }
        let changed = self.explore.tab != tab;
        self.explore.tab = tab;
        if persist {
            let id = tab.id().to_owned();
            prefs_store::update(cx, |p| p.explorer_tab = Some(id));
        }
        if changed {
            self.ensure_todo(cx);
        }
        cx.notify();
    }

    pub fn show_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(ExplorerTab::Search, cx);
        let h = self.explore.input.focus_handle(cx);
        window.focus(&h, cx);
    }

    pub fn set_search(&mut self, text: &str, cx: &mut Context<Self>) {
        self.explore.input.update(cx, |i, cx| i.set_text(text, cx));
    }

    pub(super) fn on_search_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.explore.search.text = text.to_owned();
        self.explore.restart_search();
        if self.explore.search.query().is_none() {
            self.explore.debounce.cancel();
            self.explore.search.clear();
            self.sync_lists();
        } else {
            self.explore.search.begin();
            self.sync_lists();
            self.explore.debounce.set(cx, Duration::from_millis(DEBOUNCE_MS), |v, cx| v.run_search(cx));
        }
        cx.notify();
    }

    pub fn toggle_opt(&mut self, opt: SearchOpt, cx: &mut Context<Self>) {
        let o = &mut self.explore.search.opts;
        match opt {
            SearchOpt::Case => o.case = !o.case,
            SearchOpt::Word => o.word = !o.word,
            SearchOpt::Regex => o.regex = !o.regex,
        }
        self.explore.debounce.cancel();
        self.run_search(cx);
    }

    pub fn run_search(&mut self, cx: &mut Context<Self>) {
        let Some(q) = self.explore.search.query() else {
            self.explore.search.clear();
            self.sync_lists();
            cx.notify();
            return;
        };
        let (flag, mine) = self.explore.restart_search();
        self.explore.search.begin();
        self.sync_lists();
        let (src, root, sent) = (self.explore.src.clone(), self.tree.root.clone(), q.clone());
        let task = cx.background_spawn(async move { src.search(&root, &sent, flag) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.explore.run != mine {
                    return;
                }
                v.explore.search.finish(res, q);
                v.sync_lists();
                v.explore.search_list.scroll_to(ListOffset { item_ix: 0, offset_in_item: Default::default() });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn ensure_todo(&mut self, cx: &mut Context<Self>) {
        if self.explore.tab == ExplorerTab::Todo && self.explore.repo == Some(true) {
            self.scan_todo(cx);
        }
    }

    pub fn scan_todo(&mut self, cx: &mut Context<Self>) {
        if self.explore.todo.phase == Phase::Busy {
            return;
        }
        let (flag, mine) = self.explore.restart_scan();
        self.explore.todo.begin();
        self.sync_lists();
        let (src, root) = (self.explore.src.clone(), self.tree.root.clone());
        let task = cx.background_spawn(async move { src.search(&root, &todo_query(), flag) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.explore.scan != mine {
                    return;
                }
                v.explore.todo.finish(res);
                v.sync_lists();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn open_hit(&mut self, rel: &str, line: f64, cx: &mut Context<Self>) {
        let abs = join_rel(&self.tree.root, rel);
        self.reveal(&abs, Some(line_of(line)), cx);
    }

    pub fn toggle_hit_file(&mut self, path: &str, cx: &mut Context<Self>) {
        match self.explore.tab {
            ExplorerTab::Todo => self.explore.todo.toggle_file(path),
            _ => self.explore.search.toggle_file(path),
        }
        self.sync_lists();
        cx.notify();
    }

    pub(super) fn sync_lists(&mut self) {
        for (list, n) in [(&self.explore.search_list, self.explore.search.rows.len()), (&self.explore.todo_list, self.explore.todo.rows.len())] {
            let top = list.logical_scroll_top();
            list.reset(n);
            list.scroll_to(ListOffset { item_ix: top.item_ix.min(n.saturating_sub(1)), offset_in_item: Default::default() });
        }
    }

    pub fn pick_todo_tag(&mut self, tag: Option<&str>, cx: &mut Context<Self>) {
        self.explore.todo.pick_tag(tag);
        self.sync_lists();
        cx.notify();
    }
}

impl FilesView {
    pub fn search_focus_handle(&self, cx: &App) -> FocusHandle {
        self.explore.input.focus_handle(cx)
    }
}
