use super::explore::ExplorePane;
use super::tree::{FileTree, FindCursor, TreeRow, find, split_lines};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{CodeScroll, InputEvent, MinimapRow, MinimapTone, TextInput, widest_line};
use crate::ui::syntax::CodeSyntax;
use crate::vm::files::{FileError, FileRead, FileSource, READ_LIMIT};
use crate::vm::prefs_store;
use gpui::{App, AppContext, Context, Entity, FocusHandle, Focusable, ScrollStrategy, Subscription, UniformListScrollHandle, Window, actions};
use std::rc::Rc;
use std::sync::Arc;

actions!(files, [FindInFile, ToggleSidePanel, ToggleWrap]);

#[derive(Clone, Debug, PartialEq)]
pub enum Viewer {
    None,
    Loading,
    Text,
    Binary(u64),
    TooLarge(u64),
    Failed(FileError),
}

#[derive(Clone, Debug, PartialEq)]
pub enum TreePhase {
    Loading,
    Ready,
    Empty,
    Failed(FileError),
}

pub struct FilesView {
    pub(super) src: Arc<dyn FileSource>,
    pub(super) tree: FileTree,
    pub(super) rows: Rc<Vec<TreeRow>>,
    pub(super) phase: TreePhase,
    pub(super) open: Option<String>,
    pub(super) viewer: Viewer,
    pub(super) lines: Arc<Vec<String>>,
    pub(super) syntax: CodeSyntax,
    pub(super) widest: usize,
    pub(super) mini_base: Vec<MinimapRow>,
    pub(super) mini: Rc<Vec<MinimapRow>>,
    pub(super) find: FindCursor,
    pub(super) query: String,
    pub(super) target: Option<usize>,
    pub(super) input: Entity<TextInput>,
    pub(super) tree_scroll: UniformListScrollHandle,
    pub(super) code: CodeScroll,
    pub(super) focus: FocusHandle,
    pub(super) explore: ExplorePane,
    token: u64,
    reveal_token: u64,
    search_token: u64,
    _sub: Subscription,
}

impl Focusable for FilesView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl FilesView {
    pub fn new(root: String, src: Arc<dyn FileSource>, cx: &mut Context<Self>) -> FilesView {
        let input = cx.new(|cx| TextInput::new(t(cx, "files.find"), Some(Icon::Search), cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.search(q, cx),
        });
        let mut v = FilesView {
            src,
            tree: FileTree::new(&root),
            rows: Rc::new(Vec::new()),
            phase: TreePhase::Loading,
            open: None,
            viewer: Viewer::None,
            lines: Arc::new(Vec::new()),
            syntax: CodeSyntax::new("", ""),
            widest: 0,
            mini_base: Vec::new(),
            mini: Rc::new(Vec::new()),
            find: FindCursor::default(),
            query: String::new(),
            target: None,
            input,
            tree_scroll: UniformListScrollHandle::new(),
            code: CodeScroll::default(),
            focus: cx.focus_handle(),
            explore: ExplorePane::new(cx),
            token: 0,
            reveal_token: 0,
            search_token: 0,
            _sub: sub,
        };
        v.load_root(cx);
        v
    }

    pub fn root(&self) -> &str {
        &self.tree.root
    }

    pub fn open_path(&self) -> Option<&str> {
        self.open.as_deref()
    }

    pub fn viewer(&self) -> &Viewer {
        &self.viewer
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn target_line(&self) -> Option<usize> {
        self.target
    }

    pub fn matches(&self) -> &FindCursor {
        &self.find
    }

    pub fn tree_rows(&self) -> &[TreeRow] {
        &self.rows
    }

    fn load_root(&mut self, cx: &mut Context<Self>) {
        let (src, root) = (self.src.clone(), self.tree.root.clone());
        let task = cx.background_spawn(async move { src.list(&root) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.phase = match result {
                    Ok(list) => {
                        let empty = list.is_empty();
                        v.tree.children.insert(v.tree.root.clone(), list);
                        if empty { TreePhase::Empty } else { TreePhase::Ready }
                    }
                    Err(e) => TreePhase::Failed(e),
                };
                v.rows = Rc::new(v.tree.rows());
                cx.notify();
            });
        })
        .detach();
    }

    pub fn toggle(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.tree.expanded.remove(path) {
            self.rows = Rc::new(self.tree.rows());
            cx.notify();
            return;
        }
        self.expand(vec![path.to_owned()], None, cx);
    }

    fn expand(&mut self, dirs: Vec<String>, then_open: Option<(String, Option<u32>, u64)>, cx: &mut Context<Self>) {
        let missing: Vec<String> = dirs.iter().filter(|d| !self.tree.children.contains_key(*d)).cloned().collect();
        for d in &dirs {
            self.tree.expanded.insert(d.clone());
        }
        self.tree.loading.extend(missing.iter().cloned());
        self.rows = Rc::new(self.tree.rows());
        cx.notify();
        let src = self.src.clone();
        let task = cx.background_spawn(async move { missing.into_iter().map(|d| (d.clone(), src.list(&d).unwrap_or_default())).collect::<Vec<_>>() });
        cx.spawn(async move |this, cx| {
            let lists = task.await;
            let _ = this.update(cx, |v, cx| {
                for (d, list) in lists {
                    v.tree.loading.remove(&d);
                    v.tree.children.insert(d, list);
                }
                v.rows = Rc::new(v.tree.rows());
                if let Some((p, line, asked)) = then_open
                    && asked == v.reveal_token
                {
                    v.open_file(&p, line, cx);
                    if let Some(ix) = v.rows.iter().position(|r| r.entry.path == p) {
                        v.tree_scroll.scroll_to_item(ix, ScrollStrategy::Center);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn reveal(&mut self, path: &str, line: Option<u32>, cx: &mut Context<Self>) {
        let dirs = self.tree.ancestors(path);
        self.reveal_token += 1;
        let asked = self.reveal_token;
        self.expand(dirs, Some((path.to_owned(), line, asked)), cx);
    }

    pub fn open_file(&mut self, path: &str, line: Option<u32>, cx: &mut Context<Self>) {
        self.target = line.map(|l| l.saturating_sub(1) as usize);
        if self.open.as_deref() == Some(path) && self.viewer == Viewer::Text {
            self.scroll_to_target();
            cx.notify();
            return;
        }
        self.open = Some(path.to_owned());
        self.viewer = Viewer::Loading;
        self.lines = Arc::new(Vec::new());
        self.find = FindCursor::default();
        self.token += 1;
        let mine = self.token;
        let (src, p) = (self.src.clone(), path.to_owned());
        self.syntax = CodeSyntax::new("", "");
        self.mini_base.clear();
        self.mini = Rc::new(Vec::new());
        let task = cx.background_spawn(async move {
            let (viewer, lines, syntax) = match src.read(&p, READ_LIMIT) {
                Ok(FileRead::Text(text)) => (Viewer::Text, split_lines(&text), CodeSyntax::new(&p, &text)),
                Ok(FileRead::Binary(n)) => (Viewer::Binary(n), Vec::new(), CodeSyntax::new("", "")),
                Ok(FileRead::TooLarge(n)) => (Viewer::TooLarge(n), Vec::new(), CodeSyntax::new("", "")),
                Err(e) => (Viewer::Failed(e), Vec::new(), CodeSyntax::new("", "")),
            };
            let widest = widest_line(&lines);
            let mini: Vec<MinimapRow> = lines.iter().map(|l| MinimapRow::of_line(l, MinimapTone::Plain)).collect();
            (viewer, lines, syntax, widest, mini)
        });
        cx.spawn(async move |this, cx| {
            let (viewer, lines, syntax, widest, mini) = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.token != mine {
                    return;
                }
                v.viewer = viewer;
                v.code.sync(lines.len());
                v.lines = Arc::new(lines);
                v.syntax = syntax;
                v.widest = widest;
                v.mini_base = mini;
                v.mini = Rc::new(v.mini_base.clone());
                let q = v.query.clone();
                let scroll = v.target.is_none();
                v.run_find(&q, scroll, cx);
                v.scroll_to_target();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn scroll_to_target(&self) {
        if let Some(l) = self.target.filter(|l| *l < self.lines.len()) {
            self.code.scroll_to(l);
        }
    }

    pub fn search(&mut self, query: &str, cx: &mut Context<Self>) {
        self.run_find(query, true, cx);
    }

    fn run_find(&mut self, query: &str, scroll: bool, cx: &mut Context<Self>) {
        query.clone_into(&mut self.query);
        self.search_token += 1;
        let mine = self.search_token;
        let (q, lines, near) = (query.to_owned(), self.lines.clone(), self.target.unwrap_or(0));
        let task = cx.background_spawn(async move { find(&q, &lines) });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.search_token == mine {
                    v.find.set(found, near);
                    v.refresh_minimap();
                    if scroll {
                        v.scroll_to_match();
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn refresh_minimap(&mut self) {
        let mut rows = self.mini_base.clone();
        for m in &self.find.matches {
            if let Some(r) = rows.get_mut(m.line) {
                r.tone = MinimapTone::Match;
            }
        }
        self.mini = Rc::new(rows);
    }

    pub fn seek(&mut self, line: usize, cx: &mut Context<Self>) {
        self.code.scroll_to(line);
        cx.notify();
    }

    pub fn minimap_rows(&self) -> &[MinimapRow] {
        &self.mini
    }

    pub fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.find.step(forward);
        self.scroll_to_match();
        cx.notify();
    }

    fn scroll_to_match(&self) {
        if let Some(m) = self.find.current() {
            self.code.scroll_to(m.line);
        }
    }

    pub fn focus_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let h = self.input.focus_handle(cx);
        window.focus(&h, cx);
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        self.input.update(cx, |i, cx| i.set_text(q, cx));
    }
}

impl FilesView {
    pub fn wrap(&self, cx: &App) -> bool {
        prefs_store::try_get(cx).is_some_and(|p| p.code_wrap)
    }

    pub fn toggle_wrap(&mut self, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.code_wrap = !p.code_wrap);
        cx.notify();
    }

    pub fn side(&self, cx: &App) -> crate::vm::prefs::SidePanel {
        prefs_store::try_get(cx).map(|p| p.files_side).unwrap_or_default()
    }

    pub fn toggle_side(&mut self, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.files_side.collapsed = !p.files_side.collapsed);
        cx.notify();
    }

    pub fn set_side_width(&mut self, w: Option<f32>, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.files_side.width = w);
        cx.notify();
    }
}
