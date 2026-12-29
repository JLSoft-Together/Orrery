use super::look;
use super::kind;
use super::marks::mark_color;
use super::view::{FilesView, FindInFile, ToggleSidePanel, ToggleWrap, TreePhase};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, CodeLine, DraggedPath, LineExt, LineTone, SplitSpec, Tone};
use crate::ui::syntax::Span;
use crate::ui::theme::theme;
use crate::ui::tokens::shell::Files;
use crate::ui::tokens::parts::{CodeView, Editor};
use crate::ui::tokens::{Size, Space};
use crate::vm::doc_links::below;
use crate::vm::file_view::ReadError;
use crate::vm::files::FileError;
use gpui::{AnyElement, Context, FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Render, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;

pub(super) fn error_key(e: FileError) -> &'static str {
    match e {
        FileError::NotFound => "files.err.notFound",
        FileError::Denied => "files.err.denied",
        FileError::Unavailable => "files.err.unavailable",
    }
}

pub(super) fn size_label(n: u64) -> String {
    if n >= 1 << 20 { format!("{:.1} MB", n as f64 / f64::from(1u32 << 20)) } else { format!("{} KB", n.div_ceil(1024)) }
}

impl FilesView {
    fn tree_rows_el(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|ix| self.rows.get(ix).map(|r| (ix, r.clone())))
            .map(|(ix, r)| {
                let sel = self.open.as_deref() == Some(r.entry.path.as_str());
                let mut fold = div().id(("ft-fold", ix)).debug_selector(move || format!("ft-fold-{ix}")).size(Files::ROW_ICON).flex_none();
                if r.entry.is_dir {
                    fold = fold.child(kit::icon(if r.expanded { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx).size(Files::ROW_ICON));
                }
                let path = r.entry.path.clone();
                let menu_path = r.entry.path.clone();
                let is_dir = r.entry.is_dir;
                let glyph = if is_dir { kind::folder_icon(r.expanded) } else { kind::file_icon(&r.entry.name) };
                let mark = self.explore.marks.of(&r.entry.path, is_dir).map(|k| (k, mark_color(k, theme(cx))));
                let mut name = kit::truncate(SharedString::from(r.entry.name.clone()));
                if let Some((_, color)) = mark {
                    name = name.text_color(color);
                }
                look::tree_row(("ft-row", ix), sel, cx)
                    .debug_selector(move || format!("ft-row-{ix}"))
                    .pl(look::row_pad_left(r.depth))
                    .child(fold)
                    .child(kit::icon(glyph, Tone::Tertiary, cx).size(Files::ROW_ICON))
                    .tooltip(kit::tip(SharedString::from(r.entry.path.clone())))
                    .child(name)
                    .when(r.loading, |d| d.child(kit::icon(Icon::Working, Tone::Tertiary, cx).size(Files::ROW_ICON)))
                    .children(mark.map(|(k, color)| {
                        div()
                            .debug_selector(move || format!("ft-mark-{ix}"))
                            .flex_none()
                            .mr(Space::MD)
                            .text_size(Files::MARK_TEXT)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color)
                            .child(SharedString::from(k.letter()))
                    }))
                    .on_drag(DraggedPath { path: r.entry.path.clone(), is_dir }, kit::drag_ghost_at(SharedString::from(r.entry.name.clone()), glyph))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_entry_menu(ev.position, &menu_path, is_dir, cx)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if is_dir {
                            this.note_dir(&path);
                            this.toggle(&path, cx);
                        } else {
                            this.note_dir(super::entry_model::parent_of(&path));
                            this.open_file(&path, None, cx);
                        }
                    }))
                    .into_any_element()
            })
            .collect()
    }

    pub fn shown_len(&self, ix: usize) -> usize {
        self.lines.get(ix).map_or(0, |l| kit::shown_end(l))
    }

    pub(super) fn code_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(l) = self.lines.get(ix).cloned() else { return div().into_any_element() };
        let end = kit::shown_end(&l);
        let cut = end < l.len();
        let clamp = |r: &Range<usize>| if cut { kit::clamp_range(r, end) } else { Some(r.clone()) };
        let marks: Vec<Range<usize>> = self.find.on_line(ix).iter().filter_map(clamp).collect();
        let cur = self.find.current().filter(|m| m.line == ix).and_then(|m| clamp(&m.range));
        let tone = if self.target == Some(ix) { LineTone::Target } else { LineTone::Plain };
        let gutters = [u32::try_from(ix + 1).ok()];
        let shown = &l[..end];
        let spans: Vec<Span> = self.syntax.line(ix, shown).into_iter().filter_map(|s| clamp(&s.range).map(|range| Span { range, ..s })).collect();
        let wrap = self.wrap(cx);
        let color = kit::diff_select_color(theme(cx));
        let select = self.fsel.sel.and_then(|s| s.span(ix, l.len())).and_then(|r| clamp(&r)).filter(|r| r.start < r.end).map(|r| (r, color));
        let text = if cut { format!("{shown}{}", kit::ELLIPSIS) } else { l.clone() };
        let line = CodeLine { gutters: &gutters, text: &text, tone, marks: &marks, current: cur, spans: &spans, wrap, selected: false };
        let mark = self.problems.lines.get(&ix).map(|m| kit::problem_mark(("fv-mark", ix), ix, m, CodeView::ROW, cx));
        let row = kit::code_line_sized(("fv-line", ix), line, LineExt { select, ..LineExt::default() }, kit::gutter_width(self.lines.len()) + kit::mark_slot(&self.problems.lines), cx)
            .relative()
            .children(mark)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| this.text_press(ix, ev, window, cx)))
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, window, cx| this.text_drag(ix, ev, window, cx)))
            .into_any_element();
        self.with_blame(ix, row, wrap, cx)
    }

    pub(super) fn tree_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let body: AnyElement = match &self.phase {
            TreePhase::Loading => kit::shimmer(6, cx).into_any_element(),
            TreePhase::Empty => kit::caption(t(cx, "files.emptyDir"), cx).p(Space::MD).into_any_element(),
            TreePhase::NotReady => self.tree_state(t(cx, "files.access.notReady"), true, cx),
            TreePhase::Failed(FileError::Denied) => self.tree_denied(cx),
            TreePhase::Failed(e) => self.tree_state(t(cx, error_key(*e)), true, cx),
            TreePhase::Ready => uniform_list("files-tree", self.rows.len(), cx.processor(|this, r: Range<usize>, _, cx| this.tree_rows_el(r, cx)))
                .track_scroll(&self.tree_scroll)
                .size_full()
                .into_any_element(),
        };
        let Some((dir, why)) = self.tree_note.clone() else { return body };
        let text = match why {
            ReadError::NotReady => "files.access.notReady",
            ReadError::File(FileError::Denied) => "files.access.denied",
            ReadError::File(e) => error_key(e),
        };
        let name = below(&self.tree.root, &dir).unwrap_or(&dir).to_owned();
        let note = kit::notice(format!("{name}: {}", t(cx, text)), cx).flex_none();
        let again = kit::button("files-tree-again", Some(Icon::Refresh), t(cx, "files.retry"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.retry_tree(cx)));
        div().size_full().flex().flex_col().child(note).child(div().flex_none().child(again)).child(div().flex_1().min_h_0().child(body)).into_any_element()
    }

    fn find_label(&self, cx: &mut Context<Self>) -> SharedString {
        if let Some(j) = self.doc.json.as_ref().filter(|_| self.doc.tree_on()) {
            return if j.no_match() { t(cx, "find.none") } else { SharedString::default() };
        }
        let n = self.find.matches.len();
        if self.query.is_empty() {
            return SharedString::default();
        }
        if n == 0 {
            return t(cx, "find.none");
        }
        t_args(cx, "find.count", &[("at", (self.find.at + 1).to_string()), ("total", n.to_string())])
    }

    fn on_find_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "enter" => self.step(!ev.keystroke.modifiers.shift, cx),
            "escape" => {
                self.set_query("", cx);
                window.focus(&self.focus, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for FilesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.take_editor_focus(window, cx);
        self.take_entry_focus(window, cx);
        let name = self.open.as_deref().map(|p| below(&self.tree.root, p).unwrap_or(p).to_owned()).unwrap_or_default();
        let label = self.find_label(cx);
        let (side, wrap) = (self.side(cx), self.wrap(cx));
        let head = look::editor_head(cx)
            .child(
                kit::toggle_button("files-side", Icon::Sidebar, !side.collapsed, cx)
                    .debug_selector(|| "files-side".into())
                    .flex_none()
                    .tooltip(kit::tip(t(cx, "files.toggleSide")))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_side(cx))),
            )
            .child(look::head_path(SharedString::from(name), cx))
            .children((self.edit.is_none()).then(|| {
                div()
                    .id("files-find")
                    .debug_selector(|| "files-find".into())
                    .w(Size::FIND_W)
                    .flex_shrink(1.0)
                    .min_w(Editor::FIND_MIN)
                    .h(Editor::FIND_H)
                    .flex()
                    .items_center()
                    .gap(Space::XS)
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_find_key(ev, window, cx)))
                    .child(div().flex_1().min_w_0().child(self.input.clone()))
                    .child(kit::caption(label, cx).flex_none())
                    .child(kit::icon_button("files-prev", Icon::ChevronUp, cx).on_click(cx.listener(|this, _, _, cx| this.step(false, cx))))
                    .child(kit::icon_button("files-next", Icon::ChevronDown, cx).on_click(cx.listener(|this, _, _, cx| this.step(true, cx))))
            }))
            .children(self.can_start_edit().then(|| kit::icon_button("files-edit", Icon::Edit, cx).debug_selector(|| "files-edit".into()).flex_none().tooltip(kit::tip(t(cx, "files.edit.tip"))).on_click(cx.listener(|this, _, _, cx| this.begin_edit(cx)))))
            .children((self.can_start_edit() && self.outline_supported()).then(|| kit::toggle_button("files-outline", Icon::List, self.outline.open, cx).debug_selector(|| "files-outline".into()).flex_none().tooltip(kit::tip(t(cx, "files.outline.tip"))).on_click(cx.listener(|this, _, _, cx| this.toggle_outline(cx)))))
            .children((self.can_start_edit() && self.http_supported()).then(|| kit::toggle_button("files-http", Icon::Globe, self.http.open, cx).debug_selector(|| "files-http".into()).flex_none().tooltip(kit::tip(t(cx, "files.http.tip"))).on_click(cx.listener(|this, _, _, cx| this.toggle_http(cx)))))
            .child(self.check_button(cx))
            .children(self.hist_buttons(cx))
            .child(kit::toggle_button("files-wrap", Icon::Wrap, wrap, cx).debug_selector(|| "files-wrap".into()).flex_none().tooltip(kit::tip(t(cx, "code.wrap"))).on_click(cx.listener(|this, _, _, cx| this.toggle_wrap(cx))));
        let spec = SplitSpec { id: "files-split", width: side.width, collapsed: side.collapsed };
        let (tree, viewer) = (self.side_panel(cx), div().size_full().bg(theme(cx).extra.editor_surface).child(self.viewer_panel(cx)).into_any_element());
        let body = kit::resizable_split(spec, tree, viewer, cx, |this: &mut FilesView, w, cx| this.set_side_width(w, cx));
        div()
            .id("files")
            .key_context("Files")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if this.edit_key(ev, window, cx) || this.entry_key(ev, window, cx) || this.code_key(ev, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.text_track(ev, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.finish_drag(cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.finish_drag(cx)))
            .on_action(cx.listener(|this, _: &FindInFile, window, cx| this.focus_find(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleSidePanel, _, cx| this.toggle_side(cx)))
            .on_action(cx.listener(|this, _: &ToggleWrap, _, cx| this.toggle_wrap(cx)))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .child(head)
            .children(self.check_strip(cx))
            .child(div().flex_1().min_h_0().flex().child(body))
            .children(self.entry_menu_layer(cx))
    }
}
