use crate::palette::{dark, hsla};
use crate::pane::Pane;
pub use crate::rowbuild::{FONT_FAMILY, FONT_SIZE};
use crate::rowbuild::{collect_row, row_hash, shape_row, Colors, RowCache, RowPlan};
use crate::select::Selection;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::TermMode;
use gpui::{App, Bounds, Pixels, TextAlign, Window, fill, font, point, px, size};
use std::collections::HashMap;
use std::time::Instant;
use term_core::palette::TermPalette;

pub struct PaintState {
    pub bounds: Bounds<Pixels>,
    pub cell_w: Pixels,
    pub cell_h: Pixels,
    pub selection: Option<Selection>,
    pub active: bool,
    pub shaped_rows: u64,
    pub total_rows: u64,
    cache: HashMap<u64, RowCache>,
    colors: Colors,
    palette: TermPalette,
    geometry: (u16, u16, u32),
    frame: u64,
}

struct Snapshot {
    hashes: Vec<u64>,
    plans: Vec<RowPlan>,
    sel: Vec<Option<(u16, u16)>>,
    cursor: Option<(u16, u16)>,
}

impl PaintState {
    pub fn new() -> PaintState {
        PaintState {
            bounds: Bounds::default(),
            cell_w: px(8.0),
            cell_h: px(18.0),
            selection: None,
            active: false,
            shaped_rows: 0,
            total_rows: 0,
            cache: HashMap::new(),
            colors: HashMap::new(),
            palette: dark(),
            geometry: (0, 0, 0),
            frame: 0,
        }
    }
}

pub fn measure(window: &Window, st: &mut PaintState) {
    let ts = window.text_system();
    let id = ts.resolve_font(&font(FONT_FAMILY));
    if let Ok(adv) = ts.advance(id, px(FONT_SIZE), 'm') {
        let scale = window.scale_factor();
        st.cell_w = px((f32::from(adv.width) * scale).round() / scale);
    }
    st.cell_h = px(FONT_SIZE * 1.3);
}

pub fn grid_size(st: &PaintState, bounds: Bounds<Pixels>) -> (u16, u16) {
    let cols = (f32::from(bounds.size.width) / f32::from(st.cell_w)).floor() as i32;
    let rows = (f32::from(bounds.size.height) / f32::from(st.cell_h)).floor() as i32;
    (cols.clamp(2, 500) as u16, rows.clamp(2, 200) as u16)
}

fn snapshot(st: &mut PaintState, pane: &Pane, scale_key: u32) -> (Snapshot, u64) {
    let t = Instant::now();
    let model = pane.ui_model();
    let wait_ns = t.elapsed().as_nanos() as u64;
    let (cols, rows) = (model.cols(), model.rows());
    if st.geometry != (cols, rows, scale_key) {
        st.cache.clear();
        st.geometry = (cols, rows, scale_key);
    }
    let off = model.term().grid().display_offset() as i32;
    let range = st.selection.map(|s| s.range(&model));
    let mut snap = Snapshot { hashes: Vec::with_capacity(usize::from(rows)), plans: Vec::new(), sel: Vec::new(), cursor: None };
    for r in 0..rows {
        let line = Line(i32::from(r) - off);
        let hash = row_hash(&model, line);
        snap.hashes.push(hash);
        if !st.cache.contains_key(&hash) && !snap.plans.iter().any(|p| p.hash == hash) {
            snap.plans.push(collect_row(&st.palette, &mut st.colors, &model, line, hash));
        }
        snap.sel.push(range.and_then(|range| {
            let abs = model.counted().abs_of(line);
            (abs >= range.start.0 && abs <= range.end.0).then(|| {
                let from = if abs == range.start.0 { range.start.1 } else { 0 };
                let to = if abs == range.end.0 { range.end.1 } else { cols.saturating_sub(1) };
                (from, to)
            })
        }));
    }
    if off == 0 && model.term().mode().contains(TermMode::SHOW_CURSOR) {
        let cur = model.term().grid().cursor.point;
        if cur.line.0 >= 0 && (cur.line.0 as u16) < rows {
            snap.cursor = Some((cur.line.0 as u16, cur.column.0 as u16));
        }
    }
    (snap, wait_ns)
}

pub fn paint_pane(st: &mut PaintState, pane: &Pane, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> (u64, u64) {
    let scale_key = (window.scale_factor() * 100.0) as u32;
    let (snap, wait_ns) = snapshot(st, pane, scale_key);
    st.frame += 1;
    let frame = st.frame;
    let shaped = snap.plans.len() as u64;
    for plan in snap.plans {
        let hash = plan.hash;
        let built = shape_row(plan, st.cell_w, window, frame);
        st.cache.insert(hash, built);
    }
    st.shaped_rows += shaped;
    st.bounds = bounds;
    window.paint_quad(fill(bounds, hsla(st.palette.bg)));
    let origin = bounds.origin;
    let (cw, ch) = (st.cell_w, st.cell_h);
    let sel_color = hsla(st.palette.selection);
    for (r, hash) in snap.hashes.iter().enumerate() {
        st.total_rows += 1;
        let y = origin.y + ch * r as f32;
        let Some(cache) = st.cache.get_mut(hash) else { continue };
        cache.used = frame;
        for (c0, c1, color) in &cache.bgs {
            let b = Bounds::new(point(origin.x + cw * f32::from(*c0), y), size(cw * f32::from(c1 - c0), ch));
            window.paint_quad(fill(b, *color));
        }
        if let Some((from, to)) = snap.sel[r] {
            let b = Bounds::new(point(origin.x + cw * f32::from(from), y), size(cw * f32::from(to.saturating_sub(from) + 1), ch));
            window.paint_quad(fill(b, sel_color));
        }
        for (col, shaped) in &cache.lines {
            let _ = shaped.paint(point(origin.x + cw * f32::from(*col), y), ch, TextAlign::Left, None, window, cx);
        }
    }
    if let Some((row, col)) = snap.cursor {
        let mut color = hsla(st.palette.cursor);
        color.a = if st.active { 0.75 } else { 0.35 };
        let b = Bounds::new(point(origin.x + cw * f32::from(col), origin.y + ch * f32::from(row)), size(cw, ch));
        window.paint_quad(fill(b, color));
    }
    if st.cache.len() > snap.hashes.len() * 4 {
        st.cache.retain(|_, c| c.used + 2 >= frame);
    }
    (wait_ns, shaped)
}
