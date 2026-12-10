use std::ops::Range;

pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn byte_of(s: &str, utf16: usize) -> usize {
    let mut acc = 0;
    for (i, c) in s.char_indices() {
        if acc >= utf16 {
            return i;
        }
        acc += c.len_utf16();
    }
    s.len()
}

pub fn cell_width(c: char) -> u16 {
    let u = c as u32;
    let wide = matches!(u, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F | 0x20000..=0x3FFFD);
    if wide {
        2
    } else if matches!(u, 0x0300..=0x036F | 0x200B..=0x200F) {
        0
    } else {
        1
    }
}

pub fn cells(s: &str) -> u16 {
    s.chars().map(cell_width).sum()
}

#[derive(Default, Clone, Debug)]
pub struct ImeState {
    marked: String,
    caret: usize,
}

impl ImeState {
    pub fn marked(&self) -> &str {
        &self.marked
    }

    pub fn is_composing(&self) -> bool {
        !self.marked.is_empty()
    }

    pub fn caret(&self) -> usize {
        self.caret
    }

    pub fn marked_range(&self) -> Option<Range<usize>> {
        self.is_composing().then(|| 0..utf16_len(&self.marked))
    }

    pub fn set_marked(&mut self, text: &str, sel: Option<Range<usize>>) {
        let len = utf16_len(text);
        self.marked = text.to_owned();
        self.caret = sel.map_or(len, |r| r.end.min(len));
    }

    pub fn insert(&mut self, text: &str) -> Vec<u8> {
        self.marked.clear();
        self.caret = 0;
        text.as_bytes().to_vec()
    }

    pub fn unmark(&mut self) -> Vec<u8> {
        let out = std::mem::take(&mut self.marked).into_bytes();
        self.caret = 0;
        out
    }

    pub fn text_for_range(&self, range: Range<usize>) -> Option<(String, Range<usize>)> {
        let len = utf16_len(&self.marked);
        let (a, b) = (range.start.min(len), range.end.min(len));
        if a > b {
            return None;
        }
        let text = self.marked[byte_of(&self.marked, a)..byte_of(&self.marked, b)].to_owned();
        Some((text, a..b))
    }

    pub fn cells_before(&self, utf16: usize) -> u16 {
        cells(&self.marked[..byte_of(&self.marked, utf16)])
    }
}

pub fn line_edit(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out: Vec<char> = Vec::new();
    for c in text.chars() {
        match c {
            '\u{7f}' | '\u{8}' => {
                out.pop();
            }
            '\r' => out.push('\n'),
            c => out.push(c),
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marked_then_insert_sends_only_result() {
        let mut s = ImeState::default();
        s.set_marked("viê", Some(3..3));
        assert_eq!(s.marked_range(), Some(0..3));
        assert_eq!(s.caret(), 3);
        assert_eq!(s.insert("việt"), "việt".as_bytes());
        assert!(!s.is_composing());
    }

    #[test]
    fn unmark_commits_marked_text() {
        let mut s = ImeState::default();
        s.set_marked("việt", None);
        assert_eq!(s.unmark(), "việt".as_bytes());
        assert!(s.unmark().is_empty());
    }

    #[test]
    fn empty_mark_clears() {
        let mut s = ImeState::default();
        s.set_marked("a", None);
        s.set_marked("", None);
        assert_eq!(s.marked_range(), None);
    }

    #[test]
    fn utf16_ranges_and_cells() {
        let mut s = ImeState::default();
        s.set_marked("日本語", Some(1..1));
        assert_eq!(s.text_for_range(1..3), Some(("本語".to_owned(), 1..3)));
        assert_eq!(s.cells_before(2), 4);
        assert_eq!(cells("tiếng"), 5);
    }

    #[test]
    fn line_edit_applies_backspace() {
        assert_eq!(line_edit(b"vie\x7f\x7f\xc3\xaa"), "vê");
        assert_eq!(line_edit(b"a\rb"), "a\nb");
    }
}
