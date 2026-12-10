use crate::ime::{cells, ImeState};
use crate::pane::Pane;
use crate::paint::{PaintState, FONT_FAMILY, FONT_SIZE};
use crate::util::lock;
use crate::view::TermView;
use alacritty_terminal::grid::Scroll;
use gpui::{
    App, Bounds, Context, EntityInputHandler, Pixels, Point, SharedString, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, fill,
    font, hsla, point, px, size,
};
use serde_json::{json, Value};
use std::ops::Range;

pub fn cursor_cell(pane: &Pane) -> (u16, u16) {
    let m = lock(&pane.model);
    let cur = m.term().grid().cursor.point;
    (cur.line.0.max(0) as u16, cur.column.0 as u16)
}

pub fn paint_preedit(window: &mut Window, cx: &mut App, st: &PaintState, ime: &ImeState, cur: (u16, u16)) {
    if !ime.is_composing() {
        return;
    }
    let text = ime.marked().to_owned();
    let (cw, ch) = (st.cell_w, st.cell_h);
    let origin = st.bounds.origin + point(cw * f32::from(cur.1), ch * f32::from(cur.0));
    let n_cells = cells(&text).max(1);
    let color = hsla(0.0, 0.0, 0.96, 1.0);
    window.paint_quad(fill(Bounds::new(origin, size(cw * f32::from(n_cells), ch)), hsla(0.6, 0.35, 0.28, 1.0)));
    let run = TextRun {
        len: text.len(),
        font: font(FONT_FAMILY),
        color,
        background_color: None,
        underline: Some(UnderlineStyle { thickness: px(1.0), color: Some(color), wavy: false }),
        strikethrough: None,
    };
    let force = cw * f32::from(n_cells) / (text.chars().count().max(1) as f32);
    let shaped = window.text_system().shape_line(SharedString::from(text), px(FONT_SIZE), &[run], Some(force));
    let _ = shaped.paint(origin, ch, TextAlign::Left, None, window, cx);
}

impl TermView {
    pub(crate) fn emit_text(&mut self, bytes: Vec<u8>, cx: &mut Context<Self>) {
        if bytes.is_empty() {
            return;
        }
        let ui = &self.panes[self.active];
        ui.paint.borrow_mut().selection = None;
        lock(&ui.pane.model).term_mut().scroll_display(Scroll::Bottom);
        ui.pane.input(&bytes);
        cx.notify();
    }

    fn rec(&self, op: Value) {
        if crate::ime_rec::enabled() {
            crate::ime_rec::push(&self.panes[self.active].pane, op);
        }
    }

    pub(crate) fn commit_preedit(&mut self, cx: &mut Context<Self>) {
        let bytes = self.ime.borrow_mut().unmark();
        let had = !bytes.is_empty();
        self.emit_text(bytes, cx);
        if had {
            self.rec(json!({ "op": "unmark" }));
        }
    }

    pub(crate) fn command(&mut self, selector: &str, cx: &mut Context<Self>) {
        let bytes: &[u8] = match selector {
            "insertNewline:" => b"\r",
            "deleteBackward:" => b"\x7f",
            "insertTab:" => b"\t",
            "cancelOperation:" => b"\x1b",
            _ => return,
        };
        self.commit_preedit(cx);
        self.emit_text(bytes.to_vec(), cx);
    }
}

impl EntityInputHandler for TermView {
    fn text_for_range(&mut self, range: Range<usize>, adjusted: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let (text, got) = self.ime.borrow().text_for_range(range)?;
        *adjusted = Some(got);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let c = self.ime.borrow().caret();
        Some(UTF16Selection { range: c..c, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.ime.borrow().marked_range()
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.commit_preedit(cx);
    }

    fn replace_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        let composing = self.ime.borrow().is_composing();
        let bytes = self.ime.borrow_mut().insert(text);
        self.emit_text(bytes, cx);
        self.rec(json!({ "op": if composing { "insert" } else { "char" }, "text": text }));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(&mut self, _: Option<Range<usize>>, new_text: &str, sel: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        self.ime.borrow_mut().set_marked(new_text, sel);
        let caret = self.ime.borrow().caret();
        self.rec(json!({ "op": "setMarked", "text": new_text, "sel": caret }));
        cx.notify();
    }

    fn bounds_for_range(&mut self, range: Range<usize>, _: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let ui = &self.panes[self.active];
        let (row, col) = cursor_cell(&ui.pane);
        let st = ui.paint.borrow();
        let ime = self.ime.borrow();
        let (from, to) = (ime.cells_before(range.start), ime.cells_before(range.end));
        let origin = st.bounds.origin + point(st.cell_w * f32::from(col + from), st.cell_h * f32::from(row));
        Some(Bounds::new(origin, size(st.cell_w * f32::from(to.saturating_sub(from).max(1)), st.cell_h)))
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(0)
    }
}
