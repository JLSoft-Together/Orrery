use super::diff_model::{DiffItem, DiffKind};
use std::ops::Range;

pub const AUTO_STEP_MAX: i32 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct TextPos {
    pub item: usize,
    pub col: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiffSel {
    pub anchor: TextPos,
    pub head: TextPos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Word,
    Space,
    Other,
}

fn is_extend(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F
            | 0x0483..=0x0489
            | 0x0591..=0x05BD
            | 0x0610..=0x061A
            | 0x064B..=0x065F
            | 0x0E31
            | 0x0E34..=0x0E3A
            | 0x0E47..=0x0E4E
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x200C
            | 0x200D
            | 0x20D0..=0x20FF
            | 0x3099..=0x309A
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
            | 0x1F3FB..=0x1F3FF
            | 0xE0020..=0xE007F
            | 0xE0100..=0xE01EF
    )
}

fn is_regional(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

pub fn starts_cluster(prev: Option<char>, c: char) -> bool {
    !is_extend(c) && !is_regional(c) && prev != Some('\u{200D}') && prev != Some('\r')
}

fn class_of(c: char) -> Class {
    if c.is_alphanumeric() || c == '_' {
        Class::Word
    } else if c.is_whitespace() {
        Class::Space
    } else {
        Class::Other
    }
}

pub fn boundaries(text: &str) -> Vec<usize> {
    let mut out = vec![0];
    let mut prev: Option<char> = None;
    let mut run = 0usize;
    let mut join = false;
    for (i, c) in text.char_indices() {
        if let Some(p) = prev {
            let pair = is_regional(c) && is_regional(p) && run % 2 == 1;
            let glue = (p == '\r' && c == '\n') || is_extend(c) || (join && c as u32 >= 0x2190) || pair;
            if !glue {
                out.push(i);
            }
        }
        run = if is_regional(c) {
            if prev.is_some_and(is_regional) { run + 1 } else { 1 }
        } else {
            0
        };
        join = c == '\u{200D}';
        prev = Some(c);
    }
    if !text.is_empty() {
        out.push(text.len());
    }
    out
}

pub fn snap_nearest(text: &str, col: usize) -> usize {
    let b = boundaries(text);
    let i = b.partition_point(|&x| x <= col);
    let lo = b[i.saturating_sub(1)];
    match b.get(i) {
        Some(&hi) if hi - col < col - lo => hi,
        _ => lo,
    }
}

pub fn word_range(text: &str, col: usize) -> Range<usize> {
    let b = boundaries(text);
    if b.len() < 2 {
        return 0..0;
    }
    let last = b.len() - 1;
    let k = b.partition_point(|&x| x <= col).saturating_sub(1).min(last - 1);
    let class = |ix: usize| text[b[ix]..].chars().next().map_or(Class::Space, class_of);
    let want = class(k);
    let mut s = k;
    while s > 0 && class(s - 1) == want {
        s -= 1;
    }
    let mut e = k + 1;
    while e < last && class(e) == want {
        e += 1;
    }
    b[s]..b[e]
}

pub fn row_text(items: &[DiffItem], ix: usize) -> Option<&str> {
    match items.get(ix)? {
        DiffItem::Row(r) => Some(r.text.as_str()),
        _ => None,
    }
}

impl DiffSel {
    pub fn caret(at: TextPos) -> DiffSel {
        DiffSel { anchor: at, head: at }
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    pub fn bounds(&self) -> (TextPos, TextPos) {
        if self.anchor <= self.head { (self.anchor, self.head) } else { (self.head, self.anchor) }
    }

    pub fn span(&self, item: usize, len: usize) -> Option<Range<usize>> {
        let (a, b) = self.bounds();
        if item < a.item || item > b.item {
            return None;
        }
        let start = if item == a.item { a.col.min(len) } else { 0 };
        let end = if item == b.item { b.col.min(len) } else { len };
        Some(start..end.max(start))
    }
}

pub fn select_word(items: &[DiffItem], at: TextPos) -> DiffSel {
    let r = row_text(items, at.item).map_or(0..0, |t| word_range(t, at.col));
    DiffSel { anchor: TextPos { item: at.item, col: r.start }, head: TextPos { item: at.item, col: r.end } }
}

pub fn select_line(items: &[DiffItem], item: usize) -> DiffSel {
    let len = row_text(items, item).map_or(0, str::len);
    DiffSel { anchor: TextPos { item, col: 0 }, head: TextPos { item, col: len } }
}

pub fn rows_sel(items: &[DiffItem], anchor: usize, head: usize) -> DiffSel {
    let len = |i: usize| row_text(items, i).map_or(0, str::len);
    if head == anchor {
        DiffSel::caret(TextPos { item: anchor, col: 0 })
    } else if head > anchor {
        DiffSel { anchor: TextPos { item: anchor, col: 0 }, head: TextPos { item: head, col: len(head) } }
    } else {
        DiffSel { anchor: TextPos { item: anchor, col: len(anchor) }, head: TextPos { item: head, col: 0 } }
    }
}

pub fn select_all(items: &[DiffItem]) -> Option<DiffSel> {
    let first = items.iter().position(|i| matches!(i, DiffItem::Row(_)))?;
    let last = items.iter().rposition(|i| matches!(i, DiffItem::Row(_)))?;
    let len = row_text(items, last).map_or(0, str::len);
    Some(DiffSel { anchor: TextPos { item: first, col: 0 }, head: TextPos { item: last, col: len } })
}

pub fn selection_valid(items: &[DiffItem], sel: &DiffSel) -> bool {
    let ok = |p: TextPos| row_text(items, p.item).is_some_and(|t| p.col <= t.len() && t.is_char_boundary(p.col));
    ok(sel.anchor) && ok(sel.head)
}

pub fn selection_text(items: &[DiffItem], sel: &DiffSel) -> String {
    let (a, b) = sel.bounds();
    let end = b.item.min(items.len().saturating_sub(1));
    let mut out = String::new();
    let mut first = true;
    for ix in a.item..=end {
        let Some(DiffItem::Row(r)) = items.get(ix) else { continue };
        if r.kind == DiffKind::Note {
            continue;
        }
        let Some(span) = sel.span(ix, r.text.len()) else { continue };
        if !first {
            out.push('\n');
        }
        first = false;
        out.push_str(r.text.get(span).unwrap_or(""));
    }
    out
}

pub fn step_head(items: &[DiffItem], from: TextPos, rows: i32) -> Option<TextPos> {
    let dir: i64 = i64::from(rows.signum());
    if dir == 0 {
        return None;
    }
    let mut ix = from.item as i64;
    let mut left = rows.unsigned_abs();
    let mut found = None;
    while left > 0 {
        ix += dir;
        if ix < 0 || ix as usize >= items.len() {
            break;
        }
        if let DiffItem::Row(r) = &items[ix as usize] {
            found = Some((ix as usize, r.text.len()));
            left -= 1;
        }
    }
    if let Some((item, len)) = found {
        return Some(TextPos { item, col: if dir > 0 { len } else { 0 } });
    }
    let len = row_text(items, from.item)?.len();
    match dir {
        1 if from.col < len => Some(TextPos { item: from.item, col: len }),
        -1 if from.col > 0 => Some(TextPos { item: from.item, col: 0 }),
        _ => None,
    }
}

pub fn edge_rows(y: f32, top: f32, bottom: f32, row: f32) -> i32 {
    let step = |dist: f32| ((1.0 + dist / (row.max(1.0) * 2.0)) as i32).clamp(1, AUTO_STEP_MAX);
    if y < top {
        -step(top - y)
    } else if y > bottom {
        step(y - bottom)
    } else {
        0
    }
}

#[cfg(test)]
mod tests;
