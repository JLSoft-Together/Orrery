use super::model::short_hash;
use super::view::LogView;
use crate::ui::i18n::{I18n, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, CodeLine, LineTone, SplitSpec, Tone};
use crate::ui::syntax::{Lang, START, tokenize};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::diff::DiffRowKind;
use crate::vm::prefs_store;
use crate::vm::status::Status;
use core_vm::git_view::{ChangeKind, ChangesTreeRow, long_date_time};
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*, uniform_list};
use std::ops::Range;

fn line_tone(kind: DiffRowKind) -> LineTone {
    match kind {
        DiffRowKind::Added => LineTone::Added,
        DiffRowKind::Removed => LineTone::Removed,
        DiffRowKind::Hunk => LineTone::Hunk,
        DiffRowKind::Meta | DiffRowKind::Note => LineTone::Meta,
        DiffRowKind::Context => LineTone::Plain,
    }
}

fn kind_tone(kind: ChangeKind) -> Tone {
    match kind {
        ChangeKind::Added | ChangeKind::Untracked => Tone::Status(Status::Done),
        ChangeKind::Deleted | ChangeKind::Conflict => Tone::Status(Status::Error),
        ChangeKind::Renamed => Tone::Accent,
        ChangeKind::Modified => Tone::Status(Status::Waiting),
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

impl LogView {
    fn tree_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|ix| self.tree.get(ix).map(|r| (ix, r.clone())))
            .map(|(ix, row)| match row {
                ChangesTreeRow::Dir { path, name, depth, count, expanded } => {
                    let depth = u8::try_from(depth).unwrap_or(u8::MAX);
                    let fold = kit::fold_slot(("log-fold", ix)).child(kit::icon(if expanded { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx));
                    super::file_row::commit_row(("log-dir", ix), false, depth, cx)
                        .child(fold)
                        .child(kit::icon(Icon::Folder, Tone::Tertiary, cx))
                        .child(kit::truncate(SharedString::from(name)))
                        .child(kit::caption(count.to_string(), cx))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_dir(&path, cx)))
                        .into_any_element()
                }
                ChangesTreeRow::File { entry, depth } => {
                    let sel = self.diff.path.as_deref() == Some(entry.path.as_str());
                    let path = entry.path.clone();
                    let tone = kind_tone(entry.kind);
                    let mut row = super::file_row::commit_row(("log-file", ix), sel, u8::try_from(depth).unwrap_or(u8::MAX), cx)
                        .debug_selector(move || format!("log-file-{ix}"))
                        .tooltip(kit::tip(SharedString::from(entry.path.clone())))
                        .child(div().flex_none().debug_selector(move || format!("log-file-icon-{ix}")).child(kit::icon(Icon::File, tone, cx)))
                        .child(kit::truncate(SharedString::from(file_name(&entry.path).to_owned())).text_color(theme(cx).ink));
                    if let Some(a) = entry.added {
                        row = row.child(kit::mono(format!("+{a}"), Tone::Status(Status::Done), cx).text_size(Type::X2S).flex_none());
                    }
                    if let Some(r) = entry.removed {
                        row = row.child(kit::mono(format!("\u{2212}{r}"), Tone::Status(Status::Error), cx).text_size(Type::X2S).flex_none());
                    }
                    row = row.child(kit::strong(core_vm::git_view::kind_letter(entry.kind), tone, cx).w(Size::TAG).flex_none().text_center().text_size(Type::X3S));
                    row.on_click(cx.listener(move |this, _, _, cx| this.open_file(&path, cx))).into_any_element()
                }
            })
            .collect()
    }

    fn info_block(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let info = self.info.as_ref()?;
        let locale = cx.global::<I18n>().locale().as_str();
        let when = long_date_time(info.author_time * 1000, locale, &super::view::zone());
        let hash = info.hash.clone();
        let mut col = div()
            .id("log-info")
            .flex()
            .flex_col()
            .gap(Space::XS)
            .p(Space::MD)
            .max_h(Size::PALETTE_LIST / 2.0)
            .overflow_y_scroll()
            .child(kit::strong(SharedString::from(info.subject().to_owned()), Tone::Primary, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .child(kit::mono(short_hash(&info.hash), Tone::Secondary, cx))
                    .child(kit::icon_button("log-copy-hash", Icon::Copy, cx).tooltip(kit::tip(t(cx, "log.menu.copyHash"))).on_click(cx.listener(move |this, _, _, cx| {
                        let ix = this.state.commits.iter().position(|c| c.hash == hash);
                        this.copy_hash(ix, cx)
                    }))),
            );
        if self.range.is_none() {
            col = col.child(kit::caption(format!("{} <{}>", info.author, info.email), cx)).child(kit::caption(when, cx));
        }
        if !info.parents.is_empty() {
            let parents = info.parents.iter().map(|p| short_hash(p)).collect::<Vec<_>>().join(" ");
            col = col.child(kit::caption(format!("{}: {parents}", t(cx, "log.detail.parents")), cx));
        }
        let body = info.body();
        if !body.is_empty() {
            col = col.child(kit::body(SharedString::from(body), cx));
        }
        if let Some(list) = self.contains.as_ref().filter(|l| !l.is_empty()) {
            let mut chips = kit::button_row();
            for b in list.iter().take(6) {
                chips = chips.child(kit::tone_chip(Some(Icon::Branch), SharedString::from(b.clone()), Tone::Tertiary, cx).h(Size::KBD));
            }
            if list.len() > 6 {
                chips = chips.child(kit::caption(format!("+{}", list.len() - 6), cx));
            }
            col = col.child(kit::caption(t(cx, "log.detail.contains"), cx)).child(chips);
        }
        Some(col.into_any_element())
    }

    fn side_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.state.detail_loading && self.range.is_none() || self.range.as_ref().is_some_and(|r| r.loading) {
            return kit::shimmer(5, cx).into_any_element();
        }
        if self.range.as_ref().is_some_and(|r| r.failed) {
            return kit::empty_state(Icon::Error, t(cx, "log.range.error"), SharedString::default(), cx).into_any_element();
        }
        let Some(info) = self.info.as_ref() else {
            return kit::empty_state(Icon::Commit, t(cx, "log.detail.none"), SharedString::default(), cx).into_any_element();
        };
        let (n, truncated) = (info.files.len(), info.truncated);
        let head = div()
            .flex()
            .items_center()
            .px(Space::MD)
            .h(Size::GROUP_HEAD)
            .child(kit::caption(t_args(cx, "log.detail.files", &[("count", n.to_string())]), cx).flex_1())
            .children(truncated.then(|| kit::caption(t(cx, "log.detail.truncated"), cx)));
        let files = uniform_list("log-files", self.tree.len(), cx.processor(|this, r: Range<usize>, _, cx| this.tree_rows(r, cx))).flex_1().min_h_0();
        div().size_full().flex().flex_col().children(self.info_block(cx)).child(kit::rule(cx)).child(head).child(files).into_any_element()
    }

    fn diff_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(r) = self.diff.rows.get(ix).cloned() else { return div().into_any_element() };
        let code = matches!(r.kind, DiffRowKind::Context | DiffRowKind::Added | DiffRowKind::Removed);
        let spans = match (code, self.diff.path.as_deref().and_then(Lang::detect)) {
            (true, Some(l)) => tokenize(l, &r.text, self.diff.states.get(ix).copied().unwrap_or(START)).0,
            _ => Vec::new(),
        };
        let wrap = prefs_store::try_get(cx).is_some_and(|p| p.code_wrap);
        let gutters = [r.old_line, r.new_line];
        let line = CodeLine { gutters: &gutters, text: &r.text, tone: line_tone(r.kind), marks: &[], current: None, spans: &spans, wrap, selected: false };
        kit::diff_code_line(("log-dl", ix), line, kit::LineExt::default(), cx).into_any_element()
    }

    fn diff_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let msg = |icon, key: &str, cx: &mut Context<Self>| kit::empty_state(icon, t(cx, key), SharedString::default(), cx).into_any_element();
        let Some(path) = self.diff.path.clone() else { return msg(Icon::Diff, "log.diff.pick", cx) };
        let bar = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .h(Size::GROUP_HEAD)
            .child(kit::icon(Icon::File, Tone::Tertiary, cx))
            .child(kit::truncate(SharedString::from(path)))
            .child(kit::caption(format!("+{} -{}", self.diff.added, self.diff.removed), cx).flex_none())
            .child(kit::icon_button("log-prev-file", Icon::ChevronUp, cx).on_click(cx.listener(|this, _, _, cx| this.step_file(-1, cx))))
            .child(kit::icon_button("log-next-file", Icon::ChevronDown, cx).on_click(cx.listener(|this, _, _, cx| this.step_file(1, cx))));
        let body: AnyElement = if self.diff.loading {
            kit::shimmer(8, cx).p(Space::XL).into_any_element()
        } else if self.diff.error.is_some() {
            msg(Icon::Error, "log.diff.error", cx)
        } else if self.diff.binary {
            msg(Icon::File, "log.diff.binary", cx)
        } else if self.diff.too_large {
            msg(Icon::File, "log.diff.tooLarge", cx)
        } else if self.diff.is_empty() {
            msg(Icon::Diff, "log.diff.none", cx)
        } else {
            let (widest, wrap) = (self.diff.widest, prefs_store::try_get(cx).is_some_and(|p| p.code_wrap));
            let mut scroll = std::mem::take(&mut self.code);
            let view = kit::code_view("log-diff", widest, wrap, &mut scroll, cx, |this, ix, _, cx| this.diff_row(ix, cx));
            self.code = scroll;
            div().size_full().py(Space::SM).child(view).into_any_element()
        };
        div().size_full().flex().flex_col().child(bar).child(div().flex_1().min_h_0().child(body)).into_any_element()
    }

    pub(super) fn detail_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let spec = SplitSpec { id: "log-split", width: prefs_store::try_get(cx).and_then(|p| p.log_side.width), collapsed: false };
        let (side, main) = (self.side_panel(cx), self.diff_panel(cx));
        kit::resizable_split(spec, side, main, cx, |this: &mut LogView, w, cx| this.set_side_width(w, cx)).into_any_element()
    }
}
