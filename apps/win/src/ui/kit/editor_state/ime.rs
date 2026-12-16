use super::{Change, EditorState, Kind, Marked, Sel};
use crate::ui::kit::editor_buf::Pos;
use std::ops::Range;

impl EditorState {
    pub fn selected_utf16(&self) -> (Range<usize>, bool) {
        let (a, b) = self.sel.range();
        (self.buf.utf16_of(a)..self.buf.utf16_of(b), self.sel.head < self.sel.anchor)
    }

    pub fn marked_pos(&self) -> Option<(Pos, Pos)> {
        self.marked.as_ref().map(|m| (m.start, m.end))
    }

    pub fn marked_utf16(&self) -> Option<Range<usize>> {
        self.marked.as_ref().map(|m| self.buf.utf16_of(m.start)..self.buf.utf16_of(m.end))
    }

    pub fn text_utf16(&self, r: Range<usize>) -> (String, Range<usize>) {
        let len = self.buf.utf16_len();
        let (s, e) = (r.start.min(len), r.end.min(len).max(r.start.min(len)));
        (self.buf.slice(self.buf.pos_of_utf16(s), self.buf.pos_of_utf16(e)), s..e)
    }

    fn range_of(&self, r: Option<Range<usize>>) -> (Pos, Pos) {
        r.map_or_else(|| self.sel.range(), |r| (self.buf.pos_of_utf16(r.start), self.buf.pos_of_utf16(r.end)))
    }

    fn finish(&mut self, m: Marked) {
        let new = self.buf.slice(m.start, m.end);
        if new == m.base_old {
            return;
        }
        let ch = Change { start: self.buf.byte_of(m.start), old: m.base_old, new };
        self.record(ch, m.before, Kind::Other);
    }

    pub fn mark(&mut self, range: Option<Range<usize>>, text: &str) {
        let text = text.replace(['\r', '\n'], "");
        let m = match self.marked.take() {
            Some(m) => Marked { end: self.raw(m.start, m.end, &text), ..m },
            None => {
                let (a, b) = self.range_of(range);
                let (before, base_old) = (self.sel, self.buf.slice(a, b));
                Marked { start: a, end: self.raw(a, b, &text), base_old, before }
            }
        };
        self.sel = Sel::caret(m.end);
        self.goal = None;
        if text.is_empty() {
            self.finish(m);
        } else {
            self.marked = Some(m);
        }
    }

    pub fn commit(&mut self, range: Option<Range<usize>>, text: &str) {
        let text = text.replace('\r', "");
        if let Some(m) = self.marked.take() {
            let end = self.raw(m.start, m.end, &text);
            self.sel = Sel::caret(end);
            self.goal = None;
            self.finish(Marked { end, ..m });
            return;
        }
        let (a, b) = self.range_of(range);
        if text.is_empty() && a == b {
            return;
        }
        let kind = if text.chars().count() == 1 && text != "\n" { Kind::Type } else { Kind::Other };
        self.edit(a, b, &text, kind);
    }

    pub fn unmark(&mut self) {
        if let Some(m) = self.marked.take() {
            self.finish(m);
        }
    }
}
