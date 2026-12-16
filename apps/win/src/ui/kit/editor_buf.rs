use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub line: usize,
    pub col: usize,
}

impl Pos {
    pub fn new(line: usize, col: usize) -> Pos {
        Pos { line, col }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buffer {
    lines: Vec<String>,
}

impl Default for Buffer {
    fn default() -> Buffer {
        Buffer { lines: vec![String::new()] }
    }
}

fn utf16_of(s: &str) -> usize {
    if s.is_ascii() { s.len() } else { s.encode_utf16().count() }
}

fn byte_of_utf16(s: &str, n: usize) -> usize {
    if s.is_ascii() {
        return n.min(s.len());
    }
    let mut acc = 0;
    for (i, c) in s.char_indices() {
        if acc >= n {
            return i;
        }
        acc += c.len_utf16();
    }
    s.len()
}

impl Buffer {
    pub fn new(text: &str) -> Buffer {
        let lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned()).collect();
        Buffer { lines }
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn line(&self, ix: usize) -> &str {
        self.lines.get(ix).map_or("", String::as_str)
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn end(&self) -> Pos {
        let line = self.lines.len() - 1;
        Pos { line, col: self.lines[line].len() }
    }

    pub fn clamp(&self, p: Pos) -> Pos {
        let line = p.line.min(self.lines.len() - 1);
        let l = &self.lines[line];
        let mut col = p.col.min(l.len());
        while !l.is_char_boundary(col) {
            col -= 1;
        }
        Pos { line, col }
    }

    pub fn byte_of(&self, p: Pos) -> usize {
        let p = self.clamp(p);
        self.lines[..p.line].iter().map(|l| l.len() + 1).sum::<usize>() + p.col
    }

    pub fn pos_of(&self, byte: usize) -> Pos {
        let mut rest = byte;
        for (i, l) in self.lines.iter().enumerate() {
            if rest <= l.len() {
                return self.clamp(Pos { line: i, col: rest });
            }
            rest -= l.len() + 1;
        }
        self.end()
    }

    pub fn slice(&self, a: Pos, b: Pos) -> String {
        let (a, b) = (self.clamp(a), self.clamp(b));
        if a.line == b.line {
            return self.lines[a.line][a.col.min(b.col)..b.col.max(a.col)].to_owned();
        }
        let mut out = self.lines[a.line][a.col..].to_owned();
        for l in &self.lines[a.line + 1..b.line] {
            out.push('\n');
            out.push_str(l);
        }
        out.push('\n');
        out.push_str(&self.lines[b.line][..b.col]);
        out
    }

    pub fn replace(&mut self, a: Pos, b: Pos, text: &str) -> (String, Pos) {
        let (a, b) = (self.clamp(a), self.clamp(b));
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        let removed = self.slice(a, b);
        let head = &self.lines[a.line][..a.col];
        let tail = &self.lines[b.line][b.col..];
        let joined = format!("{head}{text}{tail}");
        let new_lines: Vec<String> = joined.split('\n').map(str::to_owned).collect();
        let extra = text.matches('\n').count();
        let end_line = a.line + extra;
        let end_col = if extra == 0 { a.col + text.len() } else { text.len() - text.rfind('\n').map_or(0, |i| i + 1) };
        self.lines.splice(a.line..=b.line, new_lines);
        (removed, Pos { line: end_line, col: end_col })
    }

    pub fn utf16_of(&self, p: Pos) -> usize {
        let p = self.clamp(p);
        self.lines[..p.line].iter().map(|l| utf16_of(l) + 1).sum::<usize>() + utf16_of(&self.lines[p.line][..p.col])
    }

    pub fn pos_of_utf16(&self, n: usize) -> Pos {
        let mut rest = n;
        for (i, l) in self.lines.iter().enumerate() {
            let len = utf16_of(l);
            if rest <= len {
                return Pos { line: i, col: byte_of_utf16(l, rest) };
            }
            rest -= len + 1;
        }
        self.end()
    }

    pub fn utf16_len(&self) -> usize {
        self.utf16_of(self.end())
    }

    pub fn prev(&self, p: Pos) -> Pos {
        let p = self.clamp(p);
        match self.lines[p.line][..p.col].char_indices().next_back() {
            Some((i, _)) => Pos { line: p.line, col: i },
            None if p.line > 0 => Pos { line: p.line - 1, col: self.lines[p.line - 1].len() },
            None => p,
        }
    }

    pub fn next(&self, p: Pos) -> Pos {
        let p = self.clamp(p);
        match self.lines[p.line][p.col..].chars().next() {
            Some(c) => Pos { line: p.line, col: p.col + c.len_utf8() },
            None if p.line + 1 < self.lines.len() => Pos { line: p.line + 1, col: 0 },
            None => p,
        }
    }

    pub fn chars_before(&self, p: Pos) -> usize {
        let p = self.clamp(p);
        self.lines[p.line][..p.col].chars().count()
    }

    pub fn at_char_col(&self, line: usize, col: usize) -> Pos {
        let line = line.min(self.lines.len() - 1);
        let l = &self.lines[line];
        Pos { line, col: l.char_indices().nth(col).map_or(l.len(), |(i, _)| i) }
    }

    pub fn indent_of(&self, line: usize) -> &str {
        let l = self.line(line);
        &l[..l.len() - l.trim_start_matches([' ', '\t']).len()]
    }

    pub fn word_at(&self, p: Pos) -> Range<Pos> {
        let p = self.clamp(p);
        let l = &self.lines[p.line];
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let mut a = p.col;
        for (i, c) in l[..p.col].char_indices().rev() {
            if !word(c) {
                break;
            }
            a = i;
        }
        let mut b = p.col;
        for (i, c) in l[p.col..].char_indices() {
            if !word(c) {
                break;
            }
            b = p.col + i + c.len_utf8();
        }
        Pos { line: p.line, col: a }..Pos { line: p.line, col: b }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_normalizes_crlf_and_keeps_one_line_when_empty() {
        assert_eq!(Buffer::new("").line_count(), 1);
        let b = Buffer::new("a\r\nb\n");
        assert_eq!((b.line_count(), b.line(0), b.line(2)), (3, "a", ""));
        assert_eq!(b.text(), "a\nb\n");
    }

    #[test]
    fn replace_within_and_across_lines() {
        let mut b = Buffer::new("hello\nworld\nend");
        let (old, end) = b.replace(Pos::new(0, 2), Pos::new(1, 3), "X\nY\nZ");
        assert_eq!(old, "llo\nwor");
        assert_eq!(b.text(), "heX\nY\nZld\nend");
        assert_eq!(end, Pos::new(2, 1));
        let (old, end) = b.replace(Pos::new(0, 0), Pos::new(0, 0), "ab");
        assert_eq!((old.as_str(), end), ("", Pos::new(0, 2)));
        assert_eq!(b.line(0), "abheX");
    }

    #[test]
    fn byte_and_pos_round_trip() {
        let b = Buffer::new("tiếng\nviệt\n日本");
        for (line, col) in [(0, 0), (0, 7), (1, 6), (2, 3), (2, 6)] {
            let p = Pos::new(line, col);
            assert_eq!(b.pos_of(b.byte_of(p)), p);
        }
        assert_eq!(b.byte_of(b.end()), b.text().len());
    }

    #[test]
    fn utf16_round_trip_with_astral() {
        let b = Buffer::new("a😀b\nê");
        let p = Pos::new(0, 5);
        assert_eq!(b.utf16_of(p), 3);
        assert_eq!(b.pos_of_utf16(3), p);
        assert_eq!(b.utf16_of(Pos::new(1, 0)), 5);
        assert_eq!(b.pos_of_utf16(6), Pos::new(1, 2));
        assert_eq!(b.pos_of_utf16(999), b.end());
    }

    #[test]
    fn prev_next_cross_lines_and_chars() {
        let b = Buffer::new("日\nb");
        assert_eq!(b.next(Pos::new(0, 0)), Pos::new(0, 3));
        assert_eq!(b.next(Pos::new(0, 3)), Pos::new(1, 0));
        assert_eq!(b.prev(Pos::new(1, 0)), Pos::new(0, 3));
        assert_eq!(b.prev(Pos::new(0, 3)), Pos::new(0, 0));
        assert_eq!(b.prev(Pos::new(0, 0)), Pos::new(0, 0));
        assert_eq!(b.next(b.end()), b.end());
    }

    #[test]
    fn indent_and_word() {
        let b = Buffer::new("\t  foo_bar(1)");
        assert_eq!(b.indent_of(0), "\t  ");
        let w = b.word_at(Pos::new(0, 6));
        assert_eq!(b.slice(w.start, w.end), "foo_bar");
    }
}
