use super::filter::{match_files, rank};
use super::scope::{Scope, split_prefix};
use crate::ui::icons::Icon;
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::palette_rank::{CapRow, FILES_MIN_QUERY, GROUP_CAP, INDEX_MAX, cap_groups, walk_files};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, ScrollStrategy, SharedString, Subscription, UniformListScrollHandle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Commands,
    Sessions,
    Projects,
}

impl Section {
    pub(super) fn key(self) -> &'static str {
        match self {
            Section::Commands => "palette.commands",
            Section::Sessions => "palette.sessions",
            Section::Projects => "palette.projects",
        }
    }

    pub(super) fn scope(self) -> Scope {
        match self {
            Section::Commands => Scope::Commands,
            Section::Sessions => Scope::Sessions,
            Section::Projects => Scope::Projects,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PaletteItem {
    pub label: SharedString,
    pub icon: Icon,
    pub hint: Option<SharedString>,
    pub section: Section,
    pub rank: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaletteEvent {
    Pick(usize),
    OpenFile(String),
    Prompts,
    Dismiss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Item(usize),
    More(Section, usize),
    File(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Header(Option<Section>),
    Row(usize),
}

#[derive(Default)]
pub(super) struct FileIndex {
    pub(super) root: Option<String>,
    pub(super) files: Vec<String>,
    pub(super) cut: bool,
    pub(super) loading: bool,
    pub(super) loaded: bool,
}

pub struct PaletteView {
    pub(super) items: Vec<PaletteItem>,
    pub(super) query: String,
    pub(super) visible: Vec<usize>,
    pub(super) rows: Vec<Row>,
    pub(super) lines: Vec<Line>,
    pub(super) file_hits: (Vec<usize>, bool),
    pub(super) selected: usize,
    pub(super) scope: Scope,
    pub(super) tab: Scope,
    pub(super) index: FileIndex,
    pub(super) scroll: UniformListScrollHandle,
    pub(super) wide: bool,
    pub(super) input: Entity<TextInput>,
    _sub: Subscription,
}

impl EventEmitter<PaletteEvent> for PaletteView {}

impl Focusable for PaletteView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl PaletteView {
    pub fn new(items: Vec<PaletteItem>, placeholder: SharedString, cx: &mut Context<Self>) -> PaletteView {
        let input = cx.new(|cx| TextInput::new(placeholder, Some(Icon::Search), cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.filter(q, cx),
        });
        let mut v = PaletteView {
            items,
            query: String::new(),
            visible: Vec::new(),
            rows: Vec::new(),
            lines: Vec::new(),
            file_hits: (Vec::new(), false),
            selected: 0,
            scope: Scope::All,
            tab: Scope::All,
            index: FileIndex::default(),
            scroll: UniformListScrollHandle::new(),
            wide: false,
            input,
            _sub: sub,
        };
        v.refilter(cx);
        v
    }

    pub fn with_wide(mut self, wide: bool) -> PaletteView {
        self.wide = wide;
        self
    }

    pub fn with_root(mut self, root: Option<String>) -> PaletteView {
        self.index.root = root;
        self
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn visible(&self) -> &[usize] {
        &self.visible
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn files(&self) -> &[String] {
        &self.index.files
    }

    pub fn set_files(&mut self, files: Vec<String>, cut: bool, cx: &mut Context<Self>) {
        self.index = FileIndex { root: self.index.root.take(), files, cut, loading: false, loaded: true };
        self.refilter(cx);
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        self.input.update(cx, |i, cx| i.set_text(q, cx));
        self.filter(q, cx);
    }

    pub fn scope(&self) -> Scope {
        self.scope
    }

    pub fn set_tab(&mut self, tab: Scope, cx: &mut Context<Self>) {
        self.tab = tab;
        self.refilter(cx);
    }

    pub fn count(&self, s: Scope) -> usize {
        let (_, rest) = split_prefix(&self.query);
        if s == Scope::Files {
            return match_files(&self.index.files, &rest, true).0.len();
        }
        rank(&rest, &self.items, |i| i.label.as_ref()).into_iter().filter(|ix| s.admits(self.items[*ix].section)).count()
    }

    fn filter(&mut self, q: &str, cx: &mut Context<Self>) {
        if self.query == q && !self.rows.is_empty() {
            return;
        }
        self.query = q.to_owned();
        self.refilter(cx);
    }

    fn ensure_index(&mut self, cx: &mut Context<Self>) {
        if self.index.loaded || self.index.loading {
            return;
        }
        let Some(root) = self.index.root.clone() else { return };
        self.index.loading = true;
        let task = cx.background_spawn(async move { walk_files(std::path::Path::new(&root), INDEX_MAX) });
        cx.spawn(async move |this, cx| {
            let (files, cut) = task.await;
            let _ = this.update(cx, |v, cx| v.set_files(files, cut, cx));
        })
        .detach();
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let (prefix, rest) = split_prefix(&self.query);
        self.scope = prefix.unwrap_or(self.tab);
        if self.scope == Scope::Prompts {
            cx.emit(PaletteEvent::Prompts);
            return;
        }
        let scope = self.scope;
        let mut vis: Vec<usize> = rank(&rest, &self.items, |i| i.label.as_ref()).into_iter().filter(|ix| scope.admits(self.items[*ix].section)).collect();
        vis.sort_by_key(|ix| if self.items[*ix].section == Section::Sessions { self.items[*ix].rank } else { 0 });
        self.visible = vis;
        let wants_files = scope == Scope::Files || (scope == Scope::All && rest.chars().count() >= FILES_MIN_QUERY);
        if wants_files {
            self.ensure_index(cx);
        }
        self.file_hits = if wants_files { match_files(&self.index.files, &rest, scope == Scope::Files) } else { (Vec::new(), false) };
        let mut rows: Vec<Row> = if scope == Scope::All {
            cap_groups(&self.visible, |ix| self.items[ix].section, GROUP_CAP)
                .into_iter()
                .map(|r| match r {
                    CapRow::Item(ix) => Row::Item(ix),
                    CapRow::More(s, n) => Row::More(s, n),
                })
                .collect()
        } else {
            self.visible.iter().map(|ix| Row::Item(*ix)).collect()
        };
        let cap = if scope == Scope::All { GROUP_CAP } else { usize::MAX };
        rows.extend(self.file_hits.0.iter().take(cap).map(|i| Row::File(*i)));
        self.rows = rows;
        self.selected = 0;
        self.lines = self.build_lines();
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn section_of(&self, row: Row) -> Option<Section> {
        match row {
            Row::Item(ix) => Some(self.items[ix].section),
            Row::More(s, _) => Some(s),
            Row::File(_) => None,
        }
    }

    fn build_lines(&self) -> Vec<Line> {
        let mut out = Vec::with_capacity(self.rows.len() + 4);
        let mut last: Option<Option<Section>> = None;
        for (pos, row) in self.rows.iter().enumerate() {
            let sec = self.section_of(*row);
            if last != Some(sec) {
                out.push(Line::Header(sec));
                last = Some(sec);
            }
            out.push(Line::Row(pos));
        }
        out
    }

    fn line_of(&self, pos: usize) -> usize {
        self.lines.iter().position(|l| *l == Line::Row(pos)).unwrap_or(0)
    }

    fn file_path(&self, i: usize) -> Option<String> {
        let rel = self.index.files.get(i)?;
        let root = self.index.root.as_deref()?;
        Some(format!("{}/{rel}", root.trim_end_matches(['/', '\\'])))
    }

    pub fn activate(&mut self, row: Row, cx: &mut Context<Self>) {
        match row {
            Row::Item(ix) => cx.emit(PaletteEvent::Pick(ix)),
            Row::More(s, _) => self.set_tab(s.scope(), cx),
            Row::File(i) => {
                if let Some(p) = self.file_path(i) {
                    cx.emit(PaletteEvent::OpenFile(p));
                }
            }
        }
    }

    pub fn select(&mut self, pos: usize, cx: &mut Context<Self>) {
        if pos < self.rows.len() {
            self.selected = pos;
            cx.notify();
        }
    }

    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        match self.rows.get(self.selected).copied() {
            Some(row) => self.activate(row, cx),
            None => cx.emit(PaletteEvent::Dismiss),
        }
    }

    pub fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.rows.len() as isize;
        if n > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(n) as usize;
            let line = self.line_of(self.selected);
            self.scroll.scroll_to_item(line, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    pub(super) fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" => cx.emit(PaletteEvent::Dismiss),
            "enter" => self.confirm(cx),
            "up" => self.step(-1, cx),
            "down" => self.step(1, cx),
            "tab" if ev.keystroke.modifiers.shift => self.set_tab(self.tab.cycle(-1), cx),
            "tab" => self.set_tab(self.tab.cycle(1), cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}
