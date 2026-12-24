use super::keys::encode;
use super::select::{self, Cell, abs_of_row, cell_at};
use super::view::{HoverLink, LinkKind, TermEvent, TerminalView};
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::TermMode;
use gpui::{
    Bounds, ClipboardItem, Context, EntityInputHandler, KeyDownEvent, Modifiers, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, UTF16Selection, Window, point, size,
};
use std::ops::Range;
use term_core::links::{LinkTarget, link_at};

fn secondary(m: &Modifiers) -> bool {
    if cfg!(target_os = "macos") { m.platform } else { m.control }
}

pub fn paste_bytes(text: &str, bracketed: bool) -> Vec<u8> {
    let body = text.replace("\r\n", "\r").replace('\n', "\r").replace('\x1b', "");
    if bracketed { format!("\x1b[200~{body}\x1b[201~").into_bytes() } else { body.into_bytes() }
}

impl TerminalView {
    pub(super) fn commit_preedit(&mut self, cx: &mut Context<Self>) {
        let bytes = self.ime.unmark();
        self.send(&bytes, cx);
    }

    pub(super) fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.focus.is_focused(window) {
            return;
        }
        let ks = &ev.keystroke;
        if ev.prefer_character_input && ks.key_char.is_some() && !ks.modifiers.control {
            return;
        }
        let Some(s) = self.session.clone() else { return };
        let mode = *s.model().term().mode();
        if !mode.contains(TermMode::ALT_SCREEN) && (ks.key == "pageup" || ks.key == "pagedown") && ks.modifiers.shift {
            s.model().term_mut().scroll_display(if ks.key == "pageup" { Scroll::PageUp } else { Scroll::PageDown });
            cx.notify();
            return;
        }
        if self.on_clip_key(ks, cx) {
            cx.stop_propagation();
            return;
        }
        if let Some(bytes) = encode(ks, mode.contains(TermMode::APP_CURSOR)) {
            self.commit_preedit(cx);
            self.send(&bytes, cx);
            cx.stop_propagation();
        }
    }

    pub(super) fn cell_of(&self, pos: Point<Pixels>) -> Option<Cell> {
        let s = self.session.as_ref()?;
        let b = *self.bounds.borrow();
        let st = self.paint.borrow();
        let m = s.model();
        Some(cell_at(f32::from(pos.x - b.origin.x), f32::from(pos.y - b.origin.y), f32::from(st.cell_w), f32::from(st.cell_h), m.cols(), m.rows()))
    }

    pub(super) fn link_under(&self, pos: Point<Pixels>) -> Option<HoverLink> {
        let c = self.cell_of(pos)?;
        let m = self.session.as_ref()?.model();
        let abs = abs_of_row(&m, c.row);
        let link = link_at(&m, abs, c.col)?;
        let kind = match link.target {
            LinkTarget::Url { url } => LinkKind::Url(url),
            LinkTarget::File { path, line, .. } => LinkKind::File { path, line: line.and_then(|l| u32::try_from(l).ok()) },
        };
        Some(HoverLink { start: link.start, end: link.end, kind })
    }

    pub(super) fn mouse_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        if secondary(&ev.modifiers)
            && let Some(link) = self.link_under(ev.position)
        {
            match link.kind {
                LinkKind::Url(url) => cx.open_url(&url),
                LinkKind::File { path, line } => cx.emit(TermEvent::OpenFile { path, line }),
            }
            return;
        }
        if self.report_down(ev, cx) {
            return;
        }
        let (Some(s), Some(c)) = (self.session.clone(), self.cell_of(ev.position)) else { return };
        select::start(&mut s.model(), c, ev.click_count);
        self.selecting = true;
        cx.notify();
    }

    pub(super) fn mouse_move(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.selecting && ev.dragging() {
            if let (Some(s), Some(c)) = (self.session.clone(), self.cell_of(ev.position)) {
                select::extend(&mut s.model(), c);
                cx.notify();
            }
            return;
        }
        if self.selecting && !ev.dragging() {
            self.selecting = false;
        }
        if self.report_move(ev) {
            return;
        }
        let hover = if secondary(&ev.modifiers) { self.link_under(ev.position) } else { None };
        if hover != self.hover {
            self.hover = hover;
            cx.notify();
        }
    }

    pub(super) fn mouse_up(&mut self, ev: &MouseUpEvent, cx: &mut Context<Self>) {
        if !self.selecting && !self.reporting {
            return;
        }
        self.report_up(ev);
        self.selecting = false;
        cx.notify();
    }

    pub fn copy(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let text = select::text(&self.session.as_ref()?.model())?;
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        Some(text)
    }

    pub fn bracketed_paste(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.model().term().mode().contains(TermMode::BRACKETED_PASTE))
    }

    pub fn paste_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(s) = &self.session else { return };
        let bracketed = s.model().term().mode().contains(TermMode::BRACKETED_PASTE);
        self.send(&paste_bytes(text, bracketed), cx);
    }
}

impl EntityInputHandler for TerminalView {
    fn text_for_range(&mut self, range: Range<usize>, adjusted: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let (text, got) = self.ime.text_for_range(range)?;
        *adjusted = Some(got);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let c = self.ime.caret();
        Some(UTF16Selection { range: c..c, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.ime.marked_range()
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.commit_preedit(cx);
    }

    fn replace_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        let bytes = self.ime.insert(text);
        self.send(&bytes, cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, sel: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        if !text.is_empty()
            && let Some(s) = &self.session
        {
            s.model().term_mut().scroll_display(Scroll::Bottom);
        }
        self.ime.set_marked(text, sel);
        cx.notify();
    }

    fn bounds_for_range(&mut self, range: Range<usize>, _: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let (row, col) = self.cursor_cell();
        let st = self.paint.borrow();
        let (from, to) = (self.ime.cells_before(range.start), self.ime.cells_before(range.end));
        let origin = self.bounds.borrow().origin + point(st.cell_w * f32::from(col + from), st.cell_h * f32::from(row));
        Some(Bounds::new(origin, size(st.cell_w * f32::from(to.saturating_sub(from).max(1)), st.cell_h)))
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paste_normalises_newlines_and_brackets() {
        assert_eq!(paste_bytes("a\nb\r\nc", false), b"a\rb\rc");
        assert_eq!(paste_bytes("x\x1b[31m", true), b"\x1b[200~x[31m\x1b[201~");
    }
}
