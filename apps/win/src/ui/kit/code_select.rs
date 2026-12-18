use super::diff_model::{DiffItem, DiffKind, DiffRowItem};
use super::diff_select::{DiffSel, TextPos, boundaries, starts_cluster};
use crate::ui::tokens::{Size, Space};
use gpui::Pixels;
use std::ops::Range;

pub const LINE_SHOW_MAX: usize = 2000;
pub const ELLIPSIS: &str = "\u{2026}";
const SNAP_WINDOW: usize = 64;
const SAFE_SCAN: usize = 256;

pub fn text_items(lines: &[String]) -> Vec<DiffItem> {
    lines
        .iter()
        .enumerate()
        .map(|(ix, l)| {
            DiffItem::Row(DiffRowItem {
                kind: DiffKind::Ctx,
                hunk: 0,
                line: ix,
                old: None,
                new: None,
                text: l.clone(),
                marks: Vec::new(),
                block: None,
                first_in_block: false,
                src: None,
            })
        })
        .collect()
}

pub fn text_left() -> Pixels {
    Size::GUTTER + Space::LG
}

pub fn text_left_for(total_lines: usize) -> Pixels {
    super::code::gutter_width(total_lines) + Space::LG
}

fn safe_start(text: &str, cut: usize) -> usize {
    let lo = floor_boundary(text, cut.saturating_sub(SAFE_SCAN));
    text[lo..cut]
        .char_indices()
        .rev()
        .map(|(i, c)| (lo + i, c))
        .find(|(at, c)| starts_cluster(text[..*at].chars().next_back(), *c))
        .map_or(lo, |(at, _)| at)
}

fn floor_boundary(text: &str, mut at: usize) -> usize {
    at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

pub fn shown_end(text: &str) -> usize {
    if text.len() <= LINE_SHOW_MAX {
        return text.len();
    }
    let cut = floor_boundary(text, LINE_SHOW_MAX);
    let from = safe_start(text, cut);
    let to = floor_boundary(text, (cut + SNAP_WINDOW).min(text.len()));
    let window = &text[from..to];
    let marks = boundaries(window);
    let at = marks.partition_point(|&x| x <= cut - from);
    from + marks.get(at.saturating_sub(1)).copied().unwrap_or(0)
}

pub fn clamp_range(r: &Range<usize>, end: usize) -> Option<Range<usize>> {
    (r.start < end && r.start < r.end).then(|| r.start..r.end.min(end))
}

pub fn clamp_pos_to_line(col: usize, end: usize, len: usize) -> usize {
    if end < len && col >= end { len } else { col }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Grow,
    Line,
    Word,
    Caret,
}

pub fn plan_press(has_text: bool, shift: bool, clicks: usize, wrap: bool) -> Press {
    if shift && has_text {
        Press::Grow
    } else if clicks >= 3 || (wrap && clicks == 2) {
        Press::Line
    } else if clicks == 2 {
        Press::Word
    } else {
        Press::Caret
    }
}

pub const EDGE_BAND: f32 = 3.0;

pub fn edge_hold(y: f32, top: f32, height: f32, moved: bool) -> i32 {
    if !moved || height <= 0.0 {
        0
    } else if y < top + EDGE_BAND {
        -1
    } else if y > top + height - EDGE_BAND {
        1
    } else {
        0
    }
}

pub fn sel_valid_in(items: &[DiffItem], sel: Option<DiffSel>) -> Option<DiffSel> {
    sel.filter(|s| !s.is_empty() && super::diff_select::selection_valid(items, s))
}

pub fn caret_at(item: usize, col: usize) -> DiffSel {
    DiffSel::caret(TextPos { item, col })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_line_is_shown_whole_and_a_long_one_is_cut_on_a_cluster() {
        assert_eq!(shown_end("abc"), 3);
        let long = "x".repeat(LINE_SHOW_MAX * 3);
        assert_eq!(shown_end(&long), LINE_SHOW_MAX);
        let accents = "e\u{0301}".repeat(LINE_SHOW_MAX);
        let end = shown_end(&accents);
        assert!(accents.is_char_boundary(end) && end <= LINE_SHOW_MAX && end > 0);
        assert!(!accents[end..].starts_with('\u{0301}'));
        let emoji = "\u{1F468}\u{200D}\u{1F469}".repeat(2000);
        let end = shown_end(&emoji);
        assert!(emoji.is_char_boundary(end));
        assert_eq!(end % 11, 0);
    }

    #[test]
    fn ranges_past_the_cut_are_dropped_or_clamped() {
        assert_eq!(clamp_range(&(3..9), 5), Some(3..5));
        assert_eq!(clamp_range(&(5..9), 5), None);
        assert_eq!(clamp_range(&(2..2), 5), None);
        assert_eq!(clamp_pos_to_line(7, 7, 100), 100);
        assert_eq!(clamp_pos_to_line(3, 7, 100), 3);
        assert_eq!(clamp_pos_to_line(7, 7, 7), 7);
    }

    #[test]
    fn items_keep_every_line_in_full() {
        let items = text_items(&["a".to_owned(), String::new(), "tiếng Việt".to_owned()]);
        assert_eq!(items.len(), 3);
        assert!(matches!(&items[2], DiffItem::Row(r) if r.text == "tiếng Việt" && r.line == 2));
    }
}
