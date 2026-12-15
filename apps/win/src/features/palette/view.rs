use super::filter::{rank, score};
use super::scope::{Scope, split_prefix};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, InputEvent, TextInput, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::palette_rank::{CapRow, GROUP_CAP, INDEX_MAX, cap_groups, match_files, walk_files};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Commands,
    Sessions,
    Projects,
}

impl Section {
    fn key(self) -> &'static str {
        match self {
            Section::Commands => "palette.commands",
            Section::Sessions => "palette.sessions",
            Section::Projects => "palette.projects",
        }
    }

    fn scope(self) -> Scope {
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

#[derive(Default)]
struct FileIndex {
    root: Option<String>,
    files: Vec<String>,
    cut: bool,
    loading: bool,
    loaded: bool,
}

pub struct PaletteView {
    items: Vec<PaletteItem>,
    query: String,
    visible: Vec<usize>,
    rows: Vec<Row>,
    file_hits: (Vec<usize>, bool),
    selected: usize,
    scope: Scope,
    tab: Scope,
    index: FileIndex,
    input: Entity<TextInput>,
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
            file_hits: (Vec::new(), false),
            selected: 0,
            scope: Scope::All,
            tab: Scope::All,
            index: FileIndex::default(),
            input,
            _sub: sub,
        };
        v.refilter(cx);
        v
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
            return match_files(&self.index.files, rest, true, score).0.len();
        }
        rank(rest, &self.items, |i| i.label.as_ref()).into_iter().filter(|ix| s.admits(self.items[*ix].section)).count()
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
        let query = self.query.clone();
        let (prefix, rest) = split_prefix(&query);
        self.scope = prefix.unwrap_or(self.tab);
        if self.scope == Scope::Prompts {
            cx.emit(PaletteEvent::Prompts);
            return;
        }
        let scope = self.scope;
        let mut vis: Vec<usize> = rank(rest, &self.items, |i| i.label.as_ref()).into_iter().filter(|ix| scope.admits(self.items[*ix].section)).collect();
        vis.sort_by_key(|ix| if self.items[*ix].section == Section::Sessions { self.items[*ix].rank } else { 0 });
        self.visible = vis;
        let wants_files = scope == Scope::Files || (scope == Scope::All && rest.trim().chars().count() >= crate::vm::palette_rank::FILES_MIN_QUERY);
        if wants_files {
            self.ensure_index(cx);
        }
        self.file_hits = if wants_files { match_files(&self.index.files, rest, scope == Scope::Files, score) } else { (Vec::new(), false) };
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
        cx.notify();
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

    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        match self.rows.get(self.selected).copied() {
            Some(row) => self.activate(row, cx),
            None => cx.emit(PaletteEvent::Dismiss),
        }
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.rows.len() as isize;
        if n > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(n) as usize;
            cx.notify();
        }
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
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

    fn row_el(&self, pos: usize, row: Row, cx: &mut Context<Self>) -> AnyElement {
        let sel = pos == self.selected;
        let base = kit::menu_item(("palette-row", pos), sel, cx).on_click(cx.listener(move |this, _, _, cx| this.activate(row, cx)));
        match row {
            Row::Item(ix) => {
                let item = &self.items[ix];
                base.child(kit::icon(item.icon, Tone::Secondary, cx))
                    .child(kit::truncate(item.label.clone()))
                    .when_some(item.hint.clone(), |r, h| r.child(kit::kbd(h, cx)))
                    .into_any_element()
            }
            Row::More(_, n) => {
                base.child(kit::icon(Icon::More, Tone::Tertiary, cx)).child(kit::caption(t_args(cx, "palette.more", &[("count", n.to_string())]), cx)).into_any_element()
            }
            Row::File(i) => {
                let rel = self.index.files.get(i).cloned().unwrap_or_default();
                base.child(kit::icon(Icon::File, Tone::Secondary, cx))
                    .child(kit::path_label(&rel, crate::ui::kit::path_chars(Size::PALETTE_W, Size::GUTTER), cx))
                    .into_any_element()
            }
        }
    }
}

impl Render for PaletteView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div().id("palette-list").max_h(Size::PALETTE_LIST).overflow_y_scroll().flex().flex_col();
        let mut last: Option<Option<Section>> = None;
        for (pos, row) in self.rows.clone().into_iter().enumerate() {
            let sec = match row {
                Row::Item(ix) => Some(self.items[ix].section),
                Row::More(s, _) => Some(s),
                Row::File(_) => None,
            };
            if last != Some(sec) {
                let label = sec.map_or_else(|| t(cx, "palette.files"), |s| t(cx, s.key()));
                list = list.child(kit::menu_section(label, cx));
                last = Some(sec);
            }
            list = list.child(self.row_el(pos, row, cx));
        }
        if self.file_hits.1 || (self.scope == Scope::Files && self.index.cut) {
            list = list.child(kit::caption(t(cx, "palette.filesCut"), cx).px(Space::MD).py(Space::XS));
        }
        if self.rows.is_empty() {
            let key = match self.scope {
                Scope::Files if self.index.root.is_none() => "palette.noRoot",
                Scope::Files if self.index.loading => "palette.indexing",
                _ => "palette.empty",
            };
            list = list.child(kit::caption(t(cx, key), cx).p(Space::MD));
        }
        let mut tabs = kit::segmented(cx);
        for s in Scope::TABS {
            let label = SharedString::from(format!("{} {}", t(cx, s.key()), self.count(s)));
            tabs = tabs.child(kit::segment(s.id(), label, s == self.scope, cx).on_click(cx.listener(move |this, _, _, cx| this.set_tab(s, cx))));
        }
        kit::popover(cx)
            .id("palette")
            .key_context("Palette")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::PALETTE_W)
            .child(div().px(Space::MD).child(self.input.clone()))
            .child(div().px(Space::MD).pt(Space::XS).child(tabs))
            .child(kit::rule(cx).my(Space::XS))
            .child(list)
            .child(kit::caption(t(cx, "palette.prefixHint"), cx).px(Space::MD).py(Space::XS))
    }
}
