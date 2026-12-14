use alacritty_terminal::index::{Column, Line};
use term_core::copy::{selection_text, SelRange};
use term_core::links::{GridView, OscLog};
use term_core::TermModel;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Granularity {
    Cell,
    Word,
    Line,
}

#[derive(Clone, Copy, Debug)]
pub struct Selection {
    pub anchor: (i64, u16),
    pub head: (i64, u16),
    pub granularity: Granularity,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || "_-./:~@%+=?&#".contains(c) || c == '\u{5c}'
}

fn row_chars(model: &TermModel, abs: i64) -> Vec<char> {
    let Some(line) = model.counted().line_of(abs) else { return Vec::new() };
    let grid = model.term().grid();
    let cols = usize::from(model.cols());
    (0..cols).map(|c| grid[line][Column(c)].c).collect()
}

fn word_bounds(model: &TermModel, abs: i64, col: u16) -> (u16, u16) {
    let chars = row_chars(model, abs);
    let i = usize::from(col).min(chars.len().saturating_sub(1));
    if chars.is_empty() {
        return (col, col);
    }
    let class = |c: char| if c == ' ' || c == '\0' { 0 } else if is_word(c) { 1 } else { 2 };
    let k = class(chars[i]);
    let (mut a, mut b) = (i, i);
    while a > 0 && class(chars[a - 1]) == k {
        a -= 1;
    }
    while b + 1 < chars.len() && class(chars[b + 1]) == k {
        b += 1;
    }
    (a as u16, b as u16)
}

impl Selection {
    pub fn start(at: (i64, u16), clicks: usize, model: &TermModel) -> Selection {
        let granularity = match clicks {
            0 | 1 => Granularity::Cell,
            2 => Granularity::Word,
            _ => Granularity::Line,
        };
        let mut s = Selection { anchor: at, head: at, granularity };
        s.head = at;
        let _ = model;
        s
    }

    pub fn range(&self, model: &TermModel) -> SelRange {
        let (a, b) = if self.anchor <= self.head { (self.anchor, self.head) } else { (self.head, self.anchor) };
        let last = model.cols().saturating_sub(1);
        match self.granularity {
            Granularity::Cell => SelRange { start: a, end: b },
            Granularity::Word => SelRange { start: (a.0, word_bounds(model, a.0, a.1).0), end: (b.0, word_bounds(model, b.0, b.1).1) },
            Granularity::Line => {
                let view = GridView::new(model);
                let (mut top, mut bottom) = (a.0, b.0);
                while view.exists(top - 1) && view.wrapped(top) {
                    top -= 1;
                }
                while view.exists(bottom + 1) && view.wrapped(bottom + 1) {
                    bottom += 1;
                }
                SelRange { start: (top, 0), end: (bottom, last) }
            }
        }
    }

    pub fn text(&self, model: &TermModel) -> String {
        selection_text(model, self.range(model), &OscLog::default())
    }

    pub fn is_empty(&self) -> bool {
        self.granularity == Granularity::Cell && self.anchor == self.head
    }
}

pub fn abs_at(model: &TermModel, row: u16) -> i64 {
    let off = model.term().grid().display_offset() as i32;
    model.counted().abs_of(Line(i32::from(row) - off))
}

