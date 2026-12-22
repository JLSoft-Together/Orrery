use super::code::{gutter_width, merge_highlights, syntax_color};
use super::code_view::{visible_rows, widest_line};
use super::editor_buf::Pos;
use super::editor_keys::key_edit;
use super::editor_marks::{LineProblems, mark_slot, problem_mark};
use super::editor_scrollbar::{SbState, ScrollSrc, bars};
use super::editor_state::EditorState;
use super::minimap::{MinimapRow, MinimapTone};
use crate::ui::fonts;
use crate::ui::syntax::CodeSyntax;
use crate::ui::theme::{mix, theme};
use crate::ui::tokens::parts::Editor;
use crate::ui::tokens::{Size, Space};
use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Hsla, IntoElement, KeyDownEvent, ListHorizontalSizingBehavior,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Render, ScrollStrategy, SharedString, StyledText, TextRun, UTF16Selection, UniformListScrollHandle, Window, canvas, div,
    prelude::*, px, uniform_list,
};
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

const SELECT_MIX: f32 = 0.32;
const MARK_MIX: f32 = 0.16;
const NL_MARK: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorEvent {
    Changed,
    Caret,
}

pub struct CodeEditor {
    pub(super) st: EditorState,
    syntax: CodeSyntax,
    path: String,
    focus: FocusHandle,
    pub(super) scroll: UniformListScrollHandle,
    pub(super) area: Rc<Cell<Bounds<Pixels>>>,
    sb: SbState,
    dragging: bool,
    widest: usize,
    pub(super) marks: LineProblems,
}

impl EventEmitter<EditorEvent> for CodeEditor {}

impl Focusable for CodeEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn mono_run(len: usize, color: Hsla) -> TextRun {
    TextRun { len, font: fonts::mono(), color, background_color: None, underline: None, strikethrough: None }
}

impl CodeEditor {
    pub fn new(path: &str, text: &str, cx: &mut Context<Self>) -> CodeEditor {
        let st = EditorState::new(text);
        let normalized = st.buf().text();
        CodeEditor {
            syntax: CodeSyntax::new(path, &normalized),
            widest: widest_line(st.buf().lines()),
            st,
            path: path.to_owned(),
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            area: Rc::new(Cell::new(Bounds::default())),
            dragging: false,
            sb: SbState::default(),
            marks: LineProblems::default(),
        }
    }

    pub fn text(&self) -> String {
        self.st.buf().text()
    }

    pub fn set_text(&mut self, path: &str, text: &str, cx: &mut Context<Self>) {
        self.st.set_text(text);
        path.clone_into(&mut self.path);
        self.rebuild();
        self.widest = widest_line(self.st.buf().lines());
        cx.notify();
    }

    pub fn line_count(&self) -> usize {
        self.st.buf().line_count()
    }

    pub fn minimap_rows(&self) -> Vec<MinimapRow> {
        self.st.buf().lines().iter().map(|l| MinimapRow::of_line(l, MinimapTone::Plain)).collect()
    }

    pub fn caret(&self) -> Pos {
        self.st.sel().head
    }

    pub fn word_at_caret(&self) -> Option<String> {
        self.st.word_at_caret()
    }

    pub fn visible(&self) -> Range<usize> {
        let st = self.scroll.0.borrow();
        let (off, b) = (st.base_handle.offset(), st.base_handle.bounds());
        visible_rows(f32::from(off.y), f32::from(b.size.height), f32::from(Editor::ROW), self.line_count())
    }

    pub fn scroll_offset(&self) -> (f32, f32) {
        let o = self.scroll.0.borrow().base_handle.offset();
        (f32::from(o.x), f32::from(o.y))
    }

    pub fn seek(&mut self, line: usize, cx: &mut Context<Self>) {
        self.scroll.scroll_to_item(line.min(self.line_count() - 1), ScrollStrategy::Center);
        cx.notify();
    }

    pub fn gutter(&self) -> Pixels {
        gutter_width(self.line_count()) + mark_slot(&self.marks)
    }

    fn rebuild(&mut self) {
        self.syntax = CodeSyntax::new(&self.path, &self.st.buf().text());
    }

    fn sync(&mut self) {
        let changes = self.st.take_changes();
        if changes.is_empty() {
            return;
        }
        if self.syntax.is_tree() {
            for c in &changes {
                if !self.syntax.edit(c.start, c.old.len(), &c.new) {
                    self.rebuild();
                    break;
                }
            }
        } else if !self.syntax.is_plain() {
            self.rebuild();
        }
        self.widest = widest_line(self.st.buf().lines());
    }

    pub(super) fn after(&mut self, edited: bool, cx: &mut Context<Self>) {
        if edited {
            self.sync();
            cx.emit(EditorEvent::Changed);
        }
        self.scroll.scroll_to_item(self.st.sel().head.line, ScrollStrategy::Nearest);
        cx.emit(EditorEvent::Caret);
        cx.notify();
    }

    fn page_lines(&self) -> isize {
        let h = f32::from(self.scroll.0.borrow().base_handle.bounds().size.height);
        ((h / f32::from(Editor::ROW)) as isize - 1).max(1)
    }

    fn shape(&self, line: &str, window: &Window) -> gpui::ShapedLine {
        let runs = if line.is_empty() { Vec::new() } else { vec![mono_run(line.len(), gpui::black())] };
        window.text_system().shape_line(SharedString::from(line.to_owned()), Editor::TEXT, &runs, None)
    }

    fn pos_at(&self, point: Point<Pixels>, window: &Window) -> Pos {
        let b = self.area.get();
        let off = self.scroll.0.borrow().base_handle.offset();
        let rel = f32::from(point.y - b.origin.y - Editor::PAD_TOP - off.y);
        let line = ((rel / f32::from(Editor::ROW)).floor().max(0.0) as usize).min(self.line_count() - 1);
        let text = self.st.buf().line(line);
        let col = self.shape(text, window).closest_index_for_x(point.x - b.origin.x - off.x - self.gutter());
        self.st.buf().clamp(Pos { line, col })
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.st.is_composing() {
            return;
        }
        let (ks, mac) = (&ev.keystroke, cfg!(target_os = "macos"));
        let m = ks.modifiers;
        let secondary = if mac { m.platform } else { m.control };
        let ext = m.shift;
        let page = self.page_lines();
        let key = ks.key.as_str();
        let edited = match (key, secondary) {
            ("c", true) => {
                if !self.st.sel().is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.st.selected_text()));
                }
                false
            }
            ("x", true) => match self.st.cut() {
                Some(t) => {
                    cx.write_to_clipboard(ClipboardItem::new_string(t));
                    true
                }
                None => false,
            },
            ("v", true) => match cx.read_from_clipboard().and_then(|c| c.text()) {
                Some(t) => {
                    self.st.insert(&t);
                    true
                }
                None => false,
            },
            _ => match key_edit(&mut self.st, key, secondary, ext, page) {
                Some(e) => e,
                None => return,
            },
        };
        cx.stop_propagation();
        self.after(edited, cx);
    }

    fn on_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        let p = self.pos_at(ev.position, window);
        match ev.click_count {
            2 => self.st.select_word(p),
            n if n >= 3 => {
                self.st.move_to(Pos { line: p.line, col: 0 }, false);
                self.st.end(true);
            }
            _ => self.st.move_to(p, ev.modifiers.shift),
        }
        self.dragging = true;
        self.after(false, cx);
    }

    fn end_drag(&mut self) {
        self.dragging = false;
        self.sb.release();
    }

    fn bars(&self, cx: &App) -> Vec<AnyElement> {
        let area = self.area.get();
        let src = ScrollSrc::Uniform { handle: self.scroll.clone(), row: f32::from(Editor::ROW), count: self.line_count() };
        let fallback = ((f32::from(area.size.height) - f32::from(Editor::PAD_TOP)).max(0.0), f32::from(area.size.width));
        bars(&src, &self.sb, Editor::PAD_TOP, fallback, theme(cx).is_dark())
    }

    fn on_move(&mut self, ev: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.sb.dragging() {
            return;
        }
        if !self.dragging || ev.pressed_button != Some(MouseButton::Left) {
            self.dragging = false;
            return;
        }
        let p = self.pos_at(ev.position, window);
        self.st.move_to(p, true);
        self.after(false, cx);
    }

    fn row(&mut self, ix: usize, focused: bool, window: &Window, cx: &App) -> AnyElement {
        let th = theme(cx);
        let line = self.st.buf().line(ix).to_owned();
        let sel = self.st.sel();
        let (a, b) = sel.range();
        let select = mix(th.surface, th.focus, SELECT_MIX);
        let colors: Vec<(Range<usize>, Hsla)> = self.syntax.line(ix, &line).iter().map(|s| (s.range.clone(), syntax_color(s.kind, &th.syntax))).collect();
        let span_on = |from: Pos, to: Pos| (from.line <= ix && ix <= to.line).then_some((if ix == from.line { from.col } else { 0 })..(if ix == to.line { to.col } else { line.len() }));
        let mut backs: Vec<(Range<usize>, Hsla)> = Vec::new();
        if let Some((from, to)) = self.st.marked_pos()
            && let Some(r) = span_on(from, to)
        {
            backs.push((r, mix(th.surface, th.ink, MARK_MIX)));
        }
        if a != b
            && let Some(r) = span_on(a, b)
        {
            backs.push((r, select));
        }
        let hl = merge_highlights(&line, &colors, &backs);
        let current = sel.head.line == ix;
        let mut body = div().relative().flex_none().h_full().flex().text_color(th.ink);
        body = body.child(StyledText::new(SharedString::from(line.clone())).with_highlights(hl));
        if a != b && a.line <= ix && ix < b.line {
            body = body.child(div().w(px(NL_MARK)).h_full().bg(select));
        }
        if focused && current {
            let x = if line.is_empty() { px(0.0) } else { self.shape(&line, window).x_for_index(sel.head.col.min(line.len())) };
            body = body.child(div().absolute().top_0().left(x).w(Size::CARET).h(Editor::ROW).bg(th.ink));
        }
        let gutter_ink = if current { th.ink_muted } else { th.ink_faint };
        let gutter = div().w(self.gutter()).flex_none().h_full().pr(Space::MD).text_right().text_color(gutter_ink).child(SharedString::from((ix + 1).to_string()));
        div()
            .id(("ce-line", ix))
            .w_full()
            .min_w_full()
            .h(Editor::ROW)
            .flex()
            .flex_none()
            .items_center()
            .whitespace_nowrap()
            .font(fonts::mono())
            .text_size(Editor::TEXT)
            .relative()
            .child(gutter)
            .child(body)
            .children(self.marks.get(&ix).map(|m| problem_mark(("ce-mark", ix), ix, m, Editor::ROW, cx)))
            .into_any_element()
    }
}

impl Render for CodeEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.is_focused(window);
        let list = uniform_list(
            "code-editor",
            self.line_count(),
            cx.processor(move |this, range: Range<usize>, window, cx| range.map(|ix| this.row(ix, focused, window, cx)).collect::<Vec<_>>()),
        )
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .with_width_from_item(Some(self.widest))
        .track_scroll(&self.scroll)
        .size_full();
        let bar = self.bars(cx);
        let (focus, slot, entity) = (self.focus.clone(), self.area.clone(), cx.entity());
        let hook = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, cx| {
                slot.set(bounds);
                if focus.is_focused(window) {
                    window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                }
            },
        )
        .absolute()
        .size_full();
        div()
            .id("code-editor")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .pt(Editor::PAD_TOP)
            .bg(th.surface)
            .cursor_text()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, window, cx| this.on_down(ev, window, cx)))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| this.on_move(ev, window, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.end_drag()))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _, _, _| this.end_drag()))
            .child(list)
            .child(hook)
            .children(bar)
    }
}

impl EntityInputHandler for CodeEditor {
    fn text_for_range(&mut self, range: Range<usize>, adjusted: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let (text, got) = self.st.text_utf16(range);
        *adjusted = Some(got);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let (range, reversed) = self.st.selected_utf16();
        Some(UTF16Selection { range, reversed })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.st.marked_utf16()
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.st.unmark();
        self.after(true, cx);
    }

    fn replace_text_in_range(&mut self, range: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        if text == "\n" && range.is_none() && !self.st.is_composing() {
            self.st.newline();
        } else {
            self.st.commit(range, text);
        }
        self.after(true, cx);
    }

    fn replace_and_mark_text_in_range(&mut self, range: Option<Range<usize>>, text: &str, _: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        self.st.mark(range, text);
        self.after(true, cx);
    }

    fn bounds_for_range(&mut self, range: Range<usize>, _: Bounds<Pixels>, window: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let p = self.st.buf().pos_of_utf16(range.start);
        let (b, off) = (self.area.get(), self.scroll.0.borrow().base_handle.offset());
        let x = self.shape(self.st.buf().line(p.line), window).x_for_index(p.col);
        let origin = gpui::point(b.origin.x + off.x + self.gutter() + x, b.origin.y + Editor::PAD_TOP + off.y + Editor::ROW * p.line as f32);
        Some(Bounds::new(origin, gpui::size(Size::CARET, Editor::ROW)))
    }

    fn character_index_for_point(&mut self, point: Point<Pixels>, window: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.st.buf().utf16_of(self.pos_at(point, window)))
    }
}
