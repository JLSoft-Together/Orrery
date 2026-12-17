use super::cache::{Dirty, LineCache, RowHashes};
use super::element::{CursorKind, CursorPaint, cursor_kind, cursor_quads, cursor_visible};
use super::font::{cell_size, line_px, term_font};
use super::ime::{cell_width, cells};
use super::rows::{Colors, RowCache, RowPlan, Seg, collect_row, row_hash, shape_seg};
use super::select::{Span, SpanKind};
use super::session::TermSession;
use crate::ui::fonts;
use crate::ui::theme::hsla;
use crate::ui::theme::theme;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{TermDamage, TermMode};
use gpui::{App, Bounds, Font, Pixels, Point, SharedString, TextAlign, TextRun, UnderlineStyle, Window, fill, point, px, size};
use std::collections::{HashMap, HashSet};
use term_core::palette::{Rgba8, TermPalette};

const MAX_COLORS: usize = 4096;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PaintStats {
    pub frames: u64,
    pub hashed: usize,
    pub shaped: usize,
    pub cached: usize,
}

pub struct PaintState {
    pub cell_w: Pixels,
    pub cell_h: Pixels,
    pub measured: bool,
    pub focused: bool,
    pub blink_on: bool,
    pub font: f32,
    pub stats: PaintStats,
    face: Font,
    scale: f32,
    cache: LineCache<RowCache>,
    rows: RowHashes,
    colors: Colors,
    palette: Option<TermPalette>,
    frame: u64,
}

impl Default for PaintState {
    fn default() -> Self {
        PaintState {
            cell_w: px(7.5),
            cell_h: px(16.0),
            measured: false,
            focused: false,
            blink_on: true,
            font: fonts::TERM_SIZE,
            stats: PaintStats::default(),
            face: term_font(),
            scale: 1.0,
            cache: LineCache::default(),
            rows: RowHashes::default(),
            colors: HashMap::new(),
            palette: None,
            frame: 0,
        }
    }
}

struct CursorCell {
    at: CursorPaint,
    seg: Option<Seg>,
}

struct Snapshot {
    hashes: Vec<u64>,
    plans: Vec<RowPlan>,
    cursor: Option<CursorCell>,
}

pub fn needs_measure(st: &PaintState, font: f32, scale: f32) -> bool {
    !st.measured || st.font != font || st.scale != scale
}

pub fn measure(window: &Window, st: &mut PaintState, font: f32) {
    st.face = term_font();
    let ts = window.text_system();
    let id = ts.resolve_font(&st.face);
    let scale = window.scale_factor();
    let adv = ts.advance(id, px(font), 'M').map_or(font * 0.6, |a| f32::from(a.width));
    let line = line_px(font, f32::from(ts.ascent(id, px(font))), f32::from(ts.descent(id, px(font))));
    let (w, h) = cell_size(adv, line, scale);
    st.cell_w = px(w);
    st.cell_h = px(h);
    st.font = font;
    st.scale = scale;
    st.measured = true;
    st.cache.clear();
    st.rows.invalidate();
}

pub fn grid_size(st: &PaintState, bounds: Bounds<Pixels>) -> (u16, u16) {
    let cols = (f32::from(bounds.size.width) / f32::from(st.cell_w).max(1.0)).floor();
    let rows = (f32::from(bounds.size.height) / f32::from(st.cell_h).max(1.0)).floor();
    let clamp = |v: f32, hi: f32| if v.is_finite() { v.clamp(2.0, hi) as u16 } else { 2 };
    (clamp(cols, 500.0), clamp(rows, 300.0))
}

fn cursor_cell(st: &PaintState, palette: &TermPalette, model: &term_core::TermModel, rows: u16) -> Option<CursorCell> {
    let term = model.term();
    if term.grid().display_offset() != 0 || !term.mode().contains(TermMode::SHOW_CURSOR) {
        return None;
    }
    let style = term.cursor_style();
    let kind = cursor_kind(style)?;
    let pt = term.grid().cursor.point;
    if pt.line.0 < 0 || pt.line.0 as u16 >= rows || pt.column.0 >= term.columns() {
        return None;
    }
    let mut col = pt.column.0;
    let row = &term.grid()[pt.line];
    if row[pt.column].flags.contains(Flags::WIDE_CHAR_SPACER) && col > 0 {
        col -= 1;
    }
    let cell = &row[alacritty_terminal::index::Column(col)];
    let wide = cell.flags.contains(Flags::WIDE_CHAR);
    let at = CursorPaint { row: pt.line.0 as u16, col: col as u16, wide, kind, blinking: style.blinking };
    let seg = (kind == CursorKind::Block && st.focused && cell.c != ' ' && cell.c != '\0' && !cell.flags.contains(Flags::HIDDEN)).then(|| {
        let mut text = String::new();
        text.push(cell.c);
        if let Some(extra) = cell.zerowidth() {
            text.extend(extra.iter());
        }
        Seg {
            col: col as u16,
            cells: if wide { 2 } else { 1 },
            text,
            fg: hsla(palette.cursor_text.opaque()),
            bold: cell.flags.contains(Flags::BOLD),
            italic: cell.flags.contains(Flags::ITALIC),
            strike: false,
            under: None,
            wide,
        }
    });
    Some(CursorCell { at, seg })
}

pub fn trust_damage(damage: Dirty, display_offset: usize, shared: bool) -> Dirty {
    if display_offset != 0 || shared { Dirty::All } else { damage }
}

fn snapshot(st: &mut PaintState, session: &TermSession, palette: &TermPalette, show_cursor: bool) -> Snapshot {
    let mut model = session.model();
    if st.palette.as_ref() != Some(palette) {
        st.cache.clear();
        st.colors.clear();
        st.palette = Some(palette.clone());
    }
    if st.colors.len() > MAX_COLORS {
        st.colors.clear();
    }
    let (cols, rows) = (model.cols(), model.rows());
    let off = model.term().grid().display_offset();
    let damage = match model.term_mut().damage() {
        TermDamage::Full => Dirty::All,
        TermDamage::Partial(it) => Dirty::Rows(it.map(|d| d.line).collect()),
    };
    model.term_mut().reset_damage();
    let dirty = trust_damage(damage, off, session.shares_model());
    let top = -(off as i32);
    st.stats.hashed = st.rows.refresh((cols, rows, off), dirty, |r| row_hash(&model, Line(top + r as i32)));
    let hashes = st.rows.hashes().to_vec();
    let mut plans: Vec<RowPlan> = Vec::new();
    let mut planned: HashSet<u64> = HashSet::new();
    for (r, hash) in hashes.iter().enumerate() {
        if !st.cache.contains(*hash) && planned.insert(*hash) {
            plans.push(collect_row(palette, &mut st.colors, &model, Line(top + r as i32), *hash));
        }
    }
    let cursor = if show_cursor { cursor_cell(st, palette, &model, rows) } else { None };
    Snapshot { hashes, plans, cursor }
}

pub struct Overlay<'a> {
    pub spans: &'a [Span],
    pub link: &'a [(u16, u16, u16)],
}

fn span_color(palette: &TermPalette, kind: SpanKind, focused: bool) -> Rgba8 {
    match kind {
        SpanKind::Selection if focused => palette.selection,
        SpanKind::Selection => palette.selection_inactive,
        SpanKind::Match => palette.find_match,
        SpanKind::Active => palette.find_active,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn paint(st: &mut PaintState, session: &TermSession, palette: &TermPalette, over: Overlay<'_>, show_cursor: bool, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let snap = snapshot(st, session, palette, show_cursor);
    st.frame += 1;
    let frame = st.frame;
    st.stats.frames = frame;
    st.stats.shaped = snap.plans.len();
    let face = st.face.clone();
    for plan in snap.plans {
        let hash = plan.hash;
        let lines = plan.segs.into_iter().map(|s| shape_seg(s, &face, st.cell_w, st.font, window)).collect();
        st.cache.insert(hash, RowCache { bgs: plan.bgs, lines }, frame);
    }
    if palette.bg.a > 0 {
        window.paint_quad(fill(bounds, hsla(palette.bg)));
    }
    let origin = bounds.origin;
    let (cw, ch) = (st.cell_w, st.cell_h);
    let cell = |row: u16, c0: u16, c1: u16| Bounds::new(point(origin.x + cw * f32::from(c0), origin.y + ch * f32::from(row)), size(cw * f32::from(c1.saturating_sub(c0)), ch));
    for (r, hash) in snap.hashes.iter().enumerate() {
        let Some(row) = st.cache.touch(*hash, frame) else { continue };
        for (c0, c1, color) in &row.bgs {
            window.paint_quad(fill(cell(r as u16, *c0, *c1), *color));
        }
    }
    for s in over.spans {
        window.paint_quad(fill(cell(s.row, s.c0, s.c1), hsla(span_color(palette, s.kind, st.focused))));
    }
    let cursor_q = snap.cursor.as_ref().filter(|c| cursor_visible(st.focused, c.at.blinking, st.blink_on)).map(|c| {
        let w = if c.at.wide { 2 } else { 1 };
        cursor_quads(c.at.kind, st.focused, cell(c.at.row, c.at.col, c.at.col + w))
    });
    let cursor_color = hsla(palette.cursor.opaque());
    for (r, hash) in snap.hashes.iter().enumerate() {
        let Some(row) = st.cache.get(*hash) else { continue };
        let y = origin.y + ch * r as f32;
        for (col, shaped) in &row.lines {
            let _ = shaped.paint(point(origin.x + cw * f32::from(*col), y), ch, TextAlign::Left, None, window, cx);
        }
    }
    let link_color = hsla(palette.ansi[12]);
    for (row, c0, c1) in over.link {
        let b = cell(*row, *c0, *c1);
        window.paint_quad(fill(Bounds::new(point(b.origin.x, b.origin.y + ch - px(2.0)), size(b.size.width, px(1.0))), link_color));
    }
    if let (Some(q), Some(c)) = (cursor_q, snap.cursor) {
        q.rects.iter().for_each(|r| window.paint_quad(fill(*r, cursor_color)));
        if let Some(seg) = c.seg.filter(|_| q.inverted_text) {
            let (col, shaped) = shape_seg(seg, &face, cw, st.font, window);
            let _ = shaped.paint(point(origin.x + cw * f32::from(col), origin.y + ch * f32::from(c.at.row)), ch, TextAlign::Left, None, window, cx);
        }
    }
    st.cache.evict(snap.hashes.len() * 2);
    st.stats.cached = st.cache.len();
}

pub fn paint_preedit(window: &mut Window, cx: &mut App, st: &PaintState, origin: Point<Pixels>, text: &str) {
    if text.is_empty() {
        return;
    }
    let t = theme(cx).clone();
    let n = cells(text).max(1);
    window.paint_quad(fill(Bounds::new(origin, size(st.cell_w * f32::from(n), st.cell_h)), hsla(t.term.selection)));
    let color = hsla(t.term.fg);
    let run = TextRun {
        len: text.len(),
        font: st.face.clone(),
        color,
        background_color: None,
        underline: Some(UnderlineStyle { thickness: px(1.0), color: Some(color), wavy: false }),
        strikethrough: None,
    };
    let narrow = text.chars().all(|c| cell_width(c) < 2);
    let shaped = window.text_system().shape_line(SharedString::from(text.to_owned()), px(st.font), &[run], narrow.then_some(st.cell_w));
    let _ = shaped.paint(origin, st.cell_h, TextAlign::Left, None, window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_is_trusted_only_at_bottom_on_unshared_model() {
        let rows = || Dirty::Rows(vec![1]);
        assert_eq!(trust_damage(rows(), 0, false), rows());
        assert_eq!(trust_damage(rows(), 3, false), Dirty::All);
        assert_eq!(trust_damage(rows(), 0, true), Dirty::All);
    }
}
