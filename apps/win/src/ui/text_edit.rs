use std::ops::Range;

pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

pub fn byte_at_utf16(s: &str, utf16: usize) -> usize {
    let mut acc = 0;
    for (i, c) in s.char_indices() {
        if acc >= utf16 {
            return i;
        }
        acc += c.len_utf16();
    }
    s.len()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextEdit {
    text: String,
    caret: usize,
    marked: String,
}

impl TextEdit {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn marked(&self) -> &str {
        &self.marked
    }

    pub fn is_composing(&self) -> bool {
        !self.marked.is_empty()
    }

    pub fn split(&self) -> (&str, &str) {
        self.text.split_at(self.caret)
    }

    pub fn set(&mut self, text: &str) {
        self.text = text.to_owned();
        self.caret = self.text.len();
        self.marked.clear();
    }

    fn doc(&self) -> String {
        let (a, b) = self.split();
        format!("{a}{}{b}", self.marked)
    }

    pub fn caret_utf16(&self) -> usize {
        utf16_len(&self.text[..self.caret]) + utf16_len(&self.marked)
    }

    pub fn marked_range(&self) -> Option<Range<usize>> {
        let start = utf16_len(&self.text[..self.caret]);
        self.is_composing().then(|| start..start + utf16_len(&self.marked))
    }

    pub fn text_for_range(&self, range: Range<usize>) -> (String, Range<usize>) {
        let doc = self.doc();
        let len = utf16_len(&doc);
        let (a, b) = (range.start.min(len), range.end.min(len).max(range.start.min(len)));
        (doc[byte_at_utf16(&doc, a)..byte_at_utf16(&doc, b)].to_owned(), a..b)
    }

    pub fn commit(&mut self, range: Option<Range<usize>>, text: &str) {
        if self.is_composing() {
            self.marked.clear();
        } else if let Some(r) = range.filter(|r| r.start < r.end) {
            let (a, b) = (byte_at_utf16(&self.text, r.start), byte_at_utf16(&self.text, r.end));
            self.text.replace_range(a..b, "");
            self.caret = a;
        }
        self.text.insert_str(self.caret, text);
        self.caret += text.len();
    }

    pub fn mark(&mut self, text: &str) {
        self.marked = text.to_owned();
    }

    pub fn unmark(&mut self) {
        let m = std::mem::take(&mut self.marked);
        self.text.insert_str(self.caret, &m);
        self.caret += m.len();
    }

    fn prev(&self) -> usize {
        self.text[..self.caret].char_indices().next_back().map_or(0, |(i, _)| i)
    }

    fn next(&self) -> usize {
        self.text[self.caret..].chars().next().map_or(self.caret, |c| self.caret + c.len_utf8())
    }

    pub fn backspace(&mut self) -> bool {
        if self.caret == 0 {
            return false;
        }
        let p = self.prev();
        self.text.replace_range(p..self.caret, "");
        self.caret = p;
        true
    }

    pub fn delete(&mut self) -> bool {
        let n = self.next();
        if n == self.caret {
            return false;
        }
        self.text.replace_range(self.caret..n, "");
        true
    }

    pub fn left(&mut self) {
        self.caret = self.prev();
    }

    pub fn right(&mut self) {
        self.caret = self.next();
    }

    pub fn move_to(&mut self, at: usize) {
        let mut at = at.min(self.text.len());
        while !self.text.is_char_boundary(at) {
            at -= 1;
        }
        self.caret = at;
    }

    pub fn home(&mut self) {
        self.caret = 0;
    }

    pub fn end(&mut self) {
        self.caret = self.text.len();
    }

    fn line_start(&self) -> usize {
        self.text[..self.caret].rfind('\n').map_or(0, |i| i + 1)
    }

    fn at_column(&self, start: usize, end: usize, col: usize) -> usize {
        self.text[start..end].char_indices().nth(col).map_or(end, |(i, _)| start + i)
    }

    pub fn line_col(&self) -> (usize, usize) {
        let start = self.line_start();
        (self.text[..start].matches('\n').count(), self.text[start..self.caret].chars().count())
    }

    pub fn up(&mut self) -> bool {
        let start = self.line_start();
        if start == 0 {
            return false;
        }
        let col = self.text[start..self.caret].chars().count();
        let prev_end = start - 1;
        let prev_start = self.text[..prev_end].rfind('\n').map_or(0, |i| i + 1);
        self.caret = self.at_column(prev_start, prev_end, col);
        true
    }

    pub fn down(&mut self) -> bool {
        let Some(nl) = self.text[self.caret..].find('\n') else { return false };
        let col = self.text[self.line_start()..self.caret].chars().count();
        let next_start = self.caret + nl + 1;
        let next_end = self.text[next_start..].find('\n').map_or(self.text.len(), |i| next_start + i);
        self.caret = self.at_column(next_start, next_end, col);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose_vietnamese_then_commit() {
        let mut e = TextEdit::default();
        e.commit(None, "ti");
        e.mark("ê");
        assert_eq!(e.marked_range(), Some(2..3));
        assert_eq!(e.text_for_range(0..3).0, "tiê");
        e.commit(None, "ế");
        assert_eq!(e.text(), "tiế");
        assert!(!e.is_composing());
        e.commit(None, "ng");
        assert_eq!(e.text(), "tiếng");
        assert_eq!(e.caret_utf16(), 5);
    }

    #[test]
    fn caret_moves_over_wide_chars() {
        let mut e = TextEdit::default();
        e.set("日本");
        e.left();
        assert_eq!(e.split(), ("日", "本"));
        assert!(e.backspace());
        assert_eq!(e.text(), "本");
        e.end();
        assert!(!e.delete());
        e.home();
        assert!(e.delete());
        assert_eq!(e.text(), "");
        assert!(!e.backspace());
    }

    #[test]
    fn replace_range_and_unmark() {
        let mut e = TextEdit::default();
        e.set("abc");
        e.commit(Some(1..2), "X");
        assert_eq!(e.text(), "aXc");
        e.mark("y");
        e.unmark();
        assert_eq!(e.text(), "aXyc");
    }

    #[test]
    fn up_down_keep_column_and_clamp_to_short_lines() {
        let mut e = TextEdit::default();
        e.set("abcd\nx\nefgh");
        assert_eq!(e.line_col(), (2, 4));
        assert!(e.up());
        assert_eq!(e.line_col(), (1, 1));
        assert!(e.up());
        assert_eq!(e.line_col(), (0, 1));
        assert!(!e.up());
        e.end();
        assert!(!e.down());
        e.set("日本\nab");
        assert!(e.up());
        assert!(e.down());
        assert_eq!(e.line_col(), (1, 2));
    }
}
