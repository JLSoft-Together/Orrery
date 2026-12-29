use super::doc::{Ask, Doc, ViewMode};
use super::edit::EditState;
use super::entry::EntryUi;
use super::explore::ExplorePane;
use super::http::HttpState;
use super::outline::OutlineState;
use super::tree::{FileTree, FindCursor, TreeRow, find};
use super::watch::FolderWatch;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use super::md_inline::Layouts;
use super::select::FileSel;
use crate::ui::kit::{CodeScroll, DiffItem, InputEvent, MinimapRow, MinimapTone, TextInput};
use crate::ui::syntax::CodeSyntax;
use crate::vm::channels::{ChannelEvent, bus};
use crate::vm::file_view::ReadError;
use crate::vm::files::{FileError, FileSource};
use crate::vm::image_load::ImageInfo;
use crate::vm::prefs_store;
use gpui::{App, AppContext, Context, Entity, FocusHandle, Focusable, RenderImage, Subscription, UniformListScrollHandle, Window, actions};
use std::collections::BTreeSet;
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
    Image(ImageInfo),
    ImageLimit { bytes: u64, width: u32, height: u32 },
    ImageUnsupported(u64),
    NotReady,
    Failed(FileError),
}

#[derive(Clone, Debug, PartialEq)]
pub enum TreePhase {
    Loading,
    Ready,
    Empty,
    NotReady,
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
    pub(super) items: Arc<Vec<DiffItem>>,
    pub(super) fsel: FileSel,
    pub(super) md_layouts: Layouts,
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
    pub(super) doc: Doc,
    pub(super) json_scroll: UniformListScrollHandle,
    pub(super) json_focus: FocusHandle,
    pub(super) token: u64,
    pub(super) reveal_token: u64,
    pub(super) tree_token: u64,
    pub(super) tree_note: Option<(String, ReadError)>,
    pub(super) tree_ask: Ask,
    pub(super) watch: Arc<FolderWatch>,
    pub(super) tree_watch: Arc<FolderWatch>,
    pub(super) dirty_dirs: BTreeSet<String>,
    pub(super) tree_syncing: bool,
    pub(super) tree_syncs: usize,
    pub(super) stamp: Option<u64>,
    pub(super) stale: bool,
    pub(super) refreshing: bool,
    pub(super) reloads: usize,
    pub(super) md_drawn: usize,
    pub(super) picture: Option<Arc<RenderImage>>,
    pub(super) edit: Option<EditState>,
    pub(super) edit_gen: u64,
    pub(super) edit_busy: bool,
    pub(super) edit_block: Option<&'static str>,
    pub(super) outline: OutlineState,
    pub(super) http: HttpState,
    pub(super) problems: super::problems::ProblemState,
    pub(super) split: super::split_md::SplitState,
    pub(super) check: super::check::CheckUi,
    pub(super) entry: EntryUi,
    pub(super) drafts: super::drafts::Offers,
    pub(super) browsers: super::browser_bar::BrowserBar,
    pub(crate) hist: crate::features::files::filehist::Hooks,
    search_token: u64,
    _subs: Vec<Subscription>,
}

impl Focusable for FilesView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl FilesView {
    pub fn new(root: String, src: Arc<dyn FileSource>, cx: &mut Context<Self>) -> FilesView {
        let input = cx.new(|cx| TextInput::new(t(cx, "files.find"), Some(Icon::Search), cx));
        let mut subs = vec![cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.search(q, cx),
        }), cx.on_release(|v, cx| v.close(cx))];
        if let Some(bus) = bus(cx) {
            subs.push(cx.subscribe(&bus, |this, _, ev: &ChannelEvent, cx| this.on_event(ev, cx)));
        }
        let mut v = FilesView {
            src,
            tree: FileTree::new(&root),
            rows: Rc::new(Vec::new()),
            phase: TreePhase::Loading,
            open: None,
            viewer: Viewer::None,
            lines: Arc::new(Vec::new()),
            items: Arc::new(Vec::new()),
            fsel: FileSel::default(),
            md_layouts: Layouts::default(),
            syntax: CodeSyntax::new("", ""),
            widest: 0,
            mini_base: Vec::new(),
            mini: Rc::new(Vec::new()),
            find: FindCursor::default(),
            query: String::new(),
            target: None,
            input,
            tree_scroll: UniformListScrollHandle::new(),
            code: CodeScroll::viewer(),
            focus: cx.focus_handle(),
            explore: ExplorePane::new(cx),
            doc: Doc::default(),
            json_scroll: UniformListScrollHandle::new(),
            json_focus: cx.focus_handle(),
            token: 0,
            reveal_token: 0,
            tree_token: 0,
            tree_note: None,
            tree_ask: Ask::Idle,
            watch: Arc::default(),
            tree_watch: Arc::default(),
            dirty_dirs: BTreeSet::new(),
            tree_syncing: false,
            tree_syncs: 0,
            stamp: None,
            stale: false,
            refreshing: false,
            reloads: 0,
            md_drawn: 0,
            picture: None,
            edit: None,
            edit_gen: 0,
            edit_busy: false,
            edit_block: None,
            outline: OutlineState::new(),
            http: HttpState::default(),
            problems: super::problems::ProblemState::default(),
            split: super::split_md::SplitState::default(),
            check: Default::default(),
            entry: EntryUi::new(cx),
            drafts: Default::default(),
            browsers: Default::default(),
            hist: Default::default(),
            search_token: 0,
            _subs: subs,
        };
        if let Some(store) = crate::vm::problem_store::store(cx) {
            v._subs.push(cx.observe(&store, |v: &mut FilesView, store, cx| {
                let runs = store.read(cx).runs(cx);
                v.set_problem_runs(runs, cx);
            }));
            let runs = store.read(cx).runs(cx);
            v.set_problem_runs(runs, cx);
        }
        let owner = cx.entity_id();
        crate::term::problem_scan::root_opened(owner, &v.tree.root, cx);
        v._subs.push(cx.on_release(move |_, cx| crate::term::problem_scan::root_closed(owner, cx)));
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

    pub fn open_file(&mut self, path: &str, line: Option<u32>, cx: &mut Context<Self>) {
        self.target = line.map(|l| l.saturating_sub(1) as usize);
        if self.open.as_deref() == Some(path) && self.viewer == Viewer::Text {
            if line.is_some() {
                self.set_doc_mode(ViewMode::Source, cx);
            }
            self.scroll_to_target();
            cx.notify();
            return;
        }
        self.start_load(path, cx);
    }

    pub(super) fn scroll_to_target(&self) {
        if let Some(l) = self.target.filter(|l| *l < self.lines.len()) {
            self.code.scroll_to(l);
        }
    }

    pub fn search(&mut self, query: &str, cx: &mut Context<Self>) {
        if self.doc.tree_on() {
            query.clone_into(&mut self.query);
            self.filter_tree(query, cx);
            return;
        }
        self.run_find(query, true, cx);
    }

    pub(super) fn run_find(&mut self, query: &str, scroll: bool, cx: &mut Context<Self>) {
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
        if self.doc.md_on() {
            self.set_doc_mode(ViewMode::Source, cx);
        }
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
