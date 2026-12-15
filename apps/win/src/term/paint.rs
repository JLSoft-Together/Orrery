use super::rows::{Colors, RowCache, RowPlan, collect_row, row_hash, shape_row};
use super::session::TermSession;
use crate::ui::fonts;
use crate::ui::theme::hsla;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::TermMode;
use gpui::{App, Bounds, Pixels, TextAlign, Window, fill, point, px, size};
use std::collections::HashMap;
use term_core::palette::TermPalette;

pub struct PaintState {
    pub cell_w: Pixels,
    pub cell_h: Pixels,
    pub measured: bool,
    pub focused: bool,
    cache: HashMap<u64, RowCache>,
    colors: Colors,
    palette: Option<TermPalette>,
    geometry: (u16, u16, u32),
    frame: u64,
}

impl Default for PaintState {
    fn default() -> Self {
        PaintState {
            cell_w: px(7.5),
            cell_h: px(17.0),
            measured: false,
            focused: false,
            cache: HashMap::new(),
            colors: HashMap::new(),
            palette: None,
            geometry: (0, 0, 0),
            frame: 0,
        }
    }
}

struct Snapshot {
    hashes: Vec<u64>,
    plans: Vec<RowPlan>,
    cursor: Option<(u16, u16)>,
}

pub fn measure(window: &Window, st: &mut PaintState) {
    let ts = window.text_system();
    let id = ts.resolve_font(&fonts::mono());
    if let Ok(adv) = ts.advance(id, px(fonts::TERM_SIZE), 'm') {
        let scale = window.scale_factor();
        st.cell_w = px((f32::from(adv.width) * scale).round() / scale);
    }
    st.cell_h = px((fonts::TERM_SIZE * 1.4).round());
    st.measured = true;
}

pub fn grid_size(st: &PaintState, bounds: Bounds<Pixels>) -> (u16, u16) {
    let cols = (f32::from(bounds.size.width) / f32::from(st.cell_w)).floor() as i32;
    let rows = (f32::from(bounds.size.height) / f32::from(st.cell_h)).floor() as i32;
    (cols.clamp(2, 500) as u16, rows.clamp(2, 300) as u16)
}

fn snapshot(st: &mut PaintState, session: &TermSession, palette: &TermPalette, scale_key: u32) -> Snapshot {
    let model = session.model();
    let (cols, rows) = (model.cols(), model.rows());
    if st.geometry != (cols, rows, scale_key) || st.palette.as_ref() != Some(palette) {
        st.cache.clear();
        st.colors.clear();
        st.geometry = (cols, rows, scale_key);
        st.palette = Some(palette.clone());
    }
    let off = model.term().grid().display_offset() as i32;
    let mut snap = Snapshot { hashes: Vec::with_capacity(usize::from(rows)), plans: Vec::new(), cursor: None };
    for r in 0..rows {
        let line = Line(i32::from(r) - off);
        let hash = row_hash(&model, line);
        snap.hashes.push(hash);
        if !st.cache.contains_key(&hash) && !snap.plans.iter().any(|p| p.hash == hash) {
            snap.plans.push(collect_row(palette, &mut st.colors, &model, line, hash));
        }
    }
    if off == 0 && session.has_pty() && model.term().mode().contains(TermMode::SHOW_CURSOR) {
        let cur = model.term().grid().cursor.point;
        if cur.line.0 >= 0 && (cur.line.0 as u16) < rows {
            snap.cursor = Some((cur.line.0 as u16, cur.column.0 as u16));
        }
    }
    snap
}

pub fn paint(st: &mut PaintState, session: &TermSession, palette: &TermPalette, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let scale_key = (window.scale_factor() * 100.0) as u32;
    let snap = snapshot(st, session, palette, scale_key);
    st.frame += 1;
    let frame = st.frame;
    for plan in snap.plans {
        let hash = plan.hash;
        let built = shape_row(plan, st.cell_w, window, frame);
        st.cache.insert(hash, built);
    }
    window.paint_quad(fill(bounds, hsla(palette.bg)));
    let origin = bounds.origin;
    let (cw, ch) = (st.cell_w, st.cell_h);
    for (r, hash) in snap.hashes.iter().enumerate() {
        let y = origin.y + ch * r as f32;
        let Some(cache) = st.cache.get_mut(hash) else { continue };
        cache.used = frame;
        for (c0, c1, color) in &cache.bgs {
            let b = Bounds::new(point(origin.x + cw * f32::from(*c0), y), size(cw * f32::from(c1 - c0), ch));
            window.paint_quad(fill(b, *color));
        }
        for (col, shaped) in &cache.lines {
            let _ = shaped.paint(point(origin.x + cw * f32::from(*col), y), ch, TextAlign::Left, None, window, cx);
        }
    }
    if let Some((row, col)) = snap.cursor {
        let mut color = hsla(palette.cursor);
        color.a = if st.focused { 0.8 } else { 0.35 };
        let b = Bounds::new(point(origin.x + cw * f32::from(col), origin.y + ch * f32::from(row)), size(cw, ch));
        window.paint_quad(fill(b, color));
    }
    if st.cache.len() > snap.hashes.len() * 4 {
        st.cache.retain(|_, c| c.used + 2 >= frame);
    }
}
