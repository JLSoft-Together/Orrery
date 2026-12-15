use super::find::FindState;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use term_core::TermModel;
use term_core::copy::{SelRange, selection_text};
use term_core::links::OscLog;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub row: u16,
    pub col: u16,
    pub side: Side,
}

pub fn cell_at(x: f32, y: f32, cell_w: f32, cell_h: f32, cols: u16, rows: u16) -> Cell {
    let fx = (x / cell_w.max(1.0)).max(0.0);
    let col = (fx.floor() as u16).min(cols.saturating_sub(1));
    let row = ((y / cell_h.max(1.0)).max(0.0).floor() as u16).min(rows.saturating_sub(1));
    let side = if fx.fract() < 0.5 { Side::Left } else { Side::Right };
    Cell { row, col, side }
}

fn point(model: &TermModel, c: Cell) -> Point {
    let off = model.term().grid().display_offset() as i32;
    Point::new(Line(i32::from(c.row) - off), Column(usize::from(c.col)))
}

pub fn start(model: &mut TermModel, c: Cell, clicks: usize) {
    let ty = match clicks {
        0 | 1 => SelectionType::Simple,
        2 => SelectionType::Semantic,
        _ => SelectionType::Lines,
    };
    let p = point(model, c);
    model.term_mut().selection = Some(Selection::new(ty, p, c.side));
}

pub fn extend(model: &mut TermModel, c: Cell) {
    let p = point(model, c);
    if let Some(sel) = model.term_mut().selection.as_mut() {
        sel.update(p, c.side);
    }
}

pub fn clear(model: &mut TermModel) -> bool {
    model.term_mut().selection.take().is_some()
}

pub fn text(model: &TermModel) -> Option<String> {
    let range = model.term().selection.as_ref()?.to_range(model.term())?;
    let abs = |p: Point| (model.counted().abs_of(p.line), p.column.0 as u16);
    let s = selection_text(model, SelRange { start: abs(range.start), end: abs(range.end) }, &OscLog::default());
    (!s.is_empty()).then_some(s)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    Selection,
    Match,
    Active,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub row: u16,
    pub c0: u16,
    pub c1: u16,
    pub kind: SpanKind,
}

fn viewport_row(model: &TermModel, abs: i64) -> Option<u16> {
    let line = model.counted().line_of(abs)?;
    let off = model.term().grid().display_offset() as i32;
    let r = line.0 + off;
    (r >= 0 && r < i32::from(model.rows())).then_some(r as u16)
}

pub fn spans(model: &TermModel, find: &FindState) -> Vec<Span> {
    let mut out = Vec::new();
    let cols = model.cols();
    if let Some(range) = model.term().selection.as_ref().and_then(|s| s.to_range(model.term())) {
        let off = model.term().grid().display_offset() as i32;
        for r in 0..model.rows() {
            let line = Line(i32::from(r) - off);
            if line < range.start.line || line > range.end.line {
                continue;
            }
            let c0 = if line == range.start.line || range.is_block { range.start.column.0 as u16 } else { 0 };
            let c1 = if line == range.end.line || range.is_block { range.end.column.0 as u16 + 1 } else { cols };
            out.push(Span { row: r, c0, c1: c1.min(cols), kind: SpanKind::Selection });
        }
    }
    let active = find.current();
    for h in &find.hits {
        if let Some(row) = viewport_row(model, h.abs) {
            let kind = if Some(*h) == active { SpanKind::Active } else { SpanKind::Match };
            out.push(Span { row, c0: h.col, c1: (h.col + h.len).min(cols), kind });
        }
    }
    out
}

pub fn link_span(model: &TermModel, start: (i64, u16), end: (i64, u16)) -> Vec<(u16, u16, u16)> {
    let cols = model.cols();
    (start.0..=end.0)
        .filter_map(|abs| {
            let row = viewport_row(model, abs)?;
            let c0 = if abs == start.0 { start.1 } else { 0 };
            let c1 = if abs == end.0 { end.1 + 1 } else { cols };
            Some((row, c0, c1.min(cols)))
        })
        .collect()
}

pub fn abs_of_row(model: &TermModel, row: u16) -> i64 {
    let off = model.term().grid().display_offset() as i32;
    model.counted().abs_of(Line(i32::from(row) - off))
}

pub fn reveal(model: &mut TermModel, abs: i64) {
    let Some(line) = model.counted().line_of(abs) else { return };
    let off = model.term().grid().display_offset() as i32;
    let rows = model.term().screen_lines() as i32;
    let want = if line.0 + off < 0 {
        -line.0
    } else if line.0 + off >= rows {
        (rows - 1 - line.0).max(0)
    } else {
        return;
    };
    model.term_mut().scroll_display(alacritty_terminal::grid::Scroll::Delta(want - off));
}

#[cfg(test)]
mod tests {
    use super::*;
    use term_core::ModelConfig;

    #[test]
    fn maps_pixels_to_cells() {
        let c = cell_at(23.0, 40.0, 10.0, 18.0, 80, 24);
        assert_eq!((c.row, c.col, c.side), (2, 2, Side::Left));
        assert_eq!(cell_at(27.0, 0.0, 10.0, 18.0, 80, 24).side, Side::Right);
        assert_eq!(cell_at(5000.0, 5000.0, 10.0, 18.0, 80, 24).col, 79);
    }

    #[test]
    fn select_copy_and_clear() {
        let mut m = TermModel::new(ModelConfig::new(20, 4));
        m.feed(b"hello world\r\nsecond");
        start(&mut m, Cell { row: 0, col: 0, side: Side::Left }, 1);
        extend(&mut m, Cell { row: 0, col: 4, side: Side::Right });
        assert_eq!(text(&m).as_deref(), Some("hello"));
        let s = spans(&m, &FindState::default());
        assert_eq!(s, [Span { row: 0, c0: 0, c1: 5, kind: SpanKind::Selection }]);
        start(&mut m, Cell { row: 1, col: 2, side: Side::Left }, 2);
        assert_eq!(text(&m).as_deref(), Some("second"));
        assert!(clear(&mut m));
        assert_eq!(text(&m), None);
    }

    #[test]
    fn find_spans_follow_scroll() {
        let mut m = TermModel::new(ModelConfig::new(20, 3));
        m.feed(b"needle a\r\nb\r\nc\r\nd\r\ne\r\n");
        let mut f = FindState::default();
        f.set_hits(super::super::find::search_model(&m, "needle"));
        assert!(spans(&m, &f).is_empty());
        let hit = f.current().expect("hit");
        reveal(&mut m, hit.abs);
        assert_eq!(spans(&m, &f), [Span { row: 0, c0: 0, c1: 6, kind: SpanKind::Active }]);
        assert_eq!(abs_of_row(&m, 0), hit.abs);
    }
}
