use super::blame::BlameColumn;
use super::history::{HistoryEvent, HistoryView};
use super::history_model::Slot;
use crate::features::files::{FilesView, ViewMode, Viewer};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::watch::RepoWatcher;
use gpui::{AnyElement, App, AppContext, Context, Entity, IntoElement, Pixels, SharedString, Subscription, div, prelude::*};
use std::rc::Rc;
use std::sync::Arc;

pub type OpenCommitFn = Rc<dyn Fn(&str, &str, &mut App)>;
pub type NoticeFn = Rc<dyn Fn(String, &mut App)>;

const COLUMN: Pixels = Size::SHOT_H;

#[derive(Default)]
pub struct Hooks {
    history: Option<(Entity<HistoryView>, [Subscription; 2])>,
    blame_on: bool,
    blame: Option<(Entity<BlameColumn>, Subscription)>,
    open_commit: Option<OpenCommitFn>,
    notice: Option<NoticeFn>,
    watcher: Option<Arc<dyn RepoWatcher>>,
    offset: std::cell::Cell<Pixels>,
}

impl Hooks {
    pub(crate) fn blame_offset(&self) -> Pixels {
        self.offset.get()
    }
}

fn column_width() -> Pixels {
    COLUMN / 2.0
}

impl FilesView {
    pub fn set_open_commit(&mut self, open: OpenCommitFn) {
        self.hist.open_commit = Some(open);
    }

    pub fn set_notice(&mut self, notice: NoticeFn) {
        self.hist.notice = Some(notice);
    }

    pub fn set_repo_watcher(&mut self, watcher: Arc<dyn RepoWatcher>) {
        self.hist.watcher = Some(watcher);
    }

    pub fn history_view(&self) -> Option<&Entity<HistoryView>> {
        self.hist.history.as_ref().map(|h| &h.0)
    }

    pub fn blame_column(&self) -> Option<&Entity<BlameColumn>> {
        self.hist.blame.as_ref().map(|b| &b.0)
    }

    pub fn blame_on(&self) -> bool {
        self.hist.blame_on
    }

    pub(crate) fn can_look_back(&self) -> Option<String> {
        self.open_path().filter(|_| *self.viewer() == Viewer::Text && !self.is_editing()).map(str::to_owned)
    }

    pub fn toggle_history(&mut self, cx: &mut Context<Self>) {
        if self.hist.history.take().is_none()
            && let Some(path) = self.can_look_back()
        {
            let notice = self.hist.notice.clone();
            let view = cx.new(|cx| HistoryView::new(path, notice, cx));
            let watch = cx.observe(&view, |_, _, cx| cx.notify());
            let events = cx.subscribe(&view, |v: &mut FilesView, _, ev: &HistoryEvent, cx| match ev {
                HistoryEvent::Restored => v.refresh(cx),
                HistoryEvent::Closed => {
                    v.hist.history = None;
                    cx.notify();
                }
            });
            self.hist.history = Some((view, [watch, events]));
        }
        cx.notify();
    }

    pub fn toggle_blame(&mut self, cx: &mut Context<Self>) {
        self.hist.blame_on = !self.hist.blame_on;
        self.hist.blame = None;
        if self.hist.blame_on {
            if self.md_on() || self.tree_on() {
                self.set_doc_mode(ViewMode::Source, cx);
            }
            self.start_blame(cx);
        }
        cx.notify();
    }

    fn start_blame(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.open_path().map(str::to_owned).filter(|_| self.hist.blame_on && *self.viewer() == Viewer::Text) else { return };
        let (root, watcher) = (self.root().to_owned(), self.hist.watcher.clone());
        let column = cx.new(|cx| BlameColumn::new(path, &root, watcher, cx));
        let watch = cx.observe(&column, |_, _, cx| cx.notify());
        self.hist.blame = Some((column, watch));
    }

    pub(crate) fn hist_file_changed(&mut self) {
        self.hist.history = None;
        self.hist.blame = None;
    }

    pub(crate) fn hist_landed(&mut self, cx: &mut Context<Self>) {
        if self.hist.blame.is_none() {
            self.start_blame(cx);
        }
    }

    pub(crate) fn hist_disk_changed(&mut self, cx: &mut Context<Self>) {
        if let Some((view, _)) = &self.hist.history {
            view.update(cx, HistoryView::disk_changed);
        }
    }

    pub(crate) fn hist_reloaded(&mut self, cx: &mut Context<Self>) {
        match &self.hist.blame {
            _ if *self.viewer() != Viewer::Text => self.hist.blame = None,
            Some((column, _)) => column.update(cx, BlameColumn::load),
            None => self.start_blame(cx),
        }
    }

    pub(crate) fn history_panel(&self) -> Option<AnyElement> {
        self.hist.history.as_ref().filter(|_| !self.is_editing()).map(|h| h.0.clone().into_any_element())
    }

    pub(crate) fn hist_buttons(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.can_look_back().is_none() {
            return Vec::new();
        }
        let history = kit::toggle_button("files-history", Icon::History, self.hist.history.is_some(), cx)
            .debug_selector(|| "files-history".into())
            .flex_none()
            .tooltip(kit::tip(t(cx, "filehist.history.open")))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_history(cx)));
        let blame = kit::toggle_button("files-blame", Icon::Commit, self.hist.blame_on, cx)
            .debug_selector(|| "files-blame".into())
            .flex_none()
            .tooltip(kit::tip(t(cx, "filehist.blame.toggle")))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_blame(cx)));
        vec![history.into_any_element(), blame.into_any_element()]
    }

    pub(crate) fn blame_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let column = self.blame_column()?;
        let Slot::Failed(key) = *column.read(cx).state() else { return None };
        let retry = column.clone();
        Some(
            div()
                .debug_selector(|| "files-blame-error".into())
                .flex_none()
                .flex()
                .items_center()
                .gap(Space::MD)
                .px(Space::LG)
                .py(Space::XS)
                .child(kit::notice(t(cx, key), cx).flex_1().min_w_0())
                .child(kit::button("files-blame-retry", Some(Icon::Refresh), t(cx, "filehist.retry"), ButtonKind::Ghost, true, cx).debug_selector(|| "files-blame-retry".into()).on_click(move |_, _, cx| retry.update(cx, BlameColumn::retry)))
                .into_any_element(),
        )
    }

    pub(crate) fn blame_width(&self, cx: &App) -> Pixels {
        match self.blame_column().map(|c| c.read(cx).state()) {
            Some(Slot::Failed(_)) | None => Pixels::ZERO,
            Some(_) => column_width(),
        }
    }

    pub(crate) fn with_blame(&self, ix: usize, row: AnyElement, wrap: bool, cx: &mut Context<Self>) -> AnyElement {
        self.hist.offset.set(self.blame_width(cx));
        if self.blame_width(cx) == Pixels::ZERO {
            return row;
        }
        let Some(column) = self.blame_column() else { return row };
        let mut cell = div().id(("fv-blame", ix)).debug_selector(move || format!("fv-blame-{ix}")).w(column_width()).flex_none().self_stretch().flex().items_center().gap(Space::XS).px(Space::SM).overflow_hidden().text_color(theme(cx).ink_faint);
        match column.read(cx).state() {
            Slot::Loading => cell = cell.child(div().w_full().h(Space::SM).bg(theme(cx).well)),
            Slot::Failed(_) => {}
            Slot::Ready(b) => {
                if let Some(c) = b.cells.get(ix) {
                    let (root, hash, open) = (b.root.clone(), c.hash.clone(), self.hist.open_commit.clone());
                    let ago = c.ago.map(|(key, n)| t_args(cx, key, &[("n", n.to_string())]));
                    if let Some(author) = c.author.clone() {
                        cell = cell.child(kit::truncate(SharedString::from(author)).flex_1()).children(ago.map(|a| div().flex_none().child(a)));
                    }
                    cell = cell.tooltip(kit::tip(c.title.clone()));
                    if let Some(open) = open.filter(|_| !hash.is_empty()) {
                        cell = cell.cursor_pointer().on_click(move |_, _, cx| open(&root, &hash, cx));
                    }
                }
            }
        }
        let line = if wrap { div().flex_1().min_w_0() } else { div().flex_grow(1.0).flex_shrink_0() };
        let line = line.debug_selector(move || format!("fv-blame-line-{ix}"));
        div().w_full().flex().flex_none().items_stretch().text_size(crate::ui::tokens::parts::CodeView::TEXT).child(cell).child(line.child(row)).into_any_element()
    }
}
