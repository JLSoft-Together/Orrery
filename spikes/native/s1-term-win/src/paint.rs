use crate::palette::{dark, hsla, term_color};
use crate::select::Selection;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::TermMode;
use gpui::{
    App, Bounds, Hsla, Pixels, ShapedLine, SharedString, TextAlign, TextRun, UnderlineStyle, Window, fill, font, point, px, size,
};
use std::collections::HashMap;
use term_core::palette::{Rgba8, TermColor, TermPalette};
use term_core::TermModel;

pub const FONT_FAMILY: &str = "Consolas";
pub const FONT_SIZE: f32 = 14.0;

struct Seg {
    col: u16,
    cells: u16,
    text: String,
    fg: Hsla,
    bold: bool,
    italic: bool,
    underline: bool,
}

struct RowCache {
    hash: u64,
    bgs: Vec<(u16, u16, Hsla)>,
    lines: Vec<(u16, ShapedLine)>,
}

pub struct PaintState {
    pub bounds: Bounds<Pixels>,
    pub cell_w: Pixels,
    pub cell_h: Pixels,
    pub selection: Option<Selection>,
    pub active: bool,
    pub shaped_rows: u64,
    pub total_rows: u64,
    rows: Vec<Option<RowCache>>,
    colors: HashMap<(u64, u64, bool), (Rgba8, Rgba8)>,
    palette: TermPalette,
    geometry: (u16, u16, u32),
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
            rows: Vec::new(),
            colors: HashMap::new(),
            palette: dark(),
            geometry: (0, 0, 0),
        }
    }

}

fn mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(0x100000001b3).rotate_left(5)
}

fn color_key(c: alacritty_terminal::vte::ansi::Color) -> u64 {
    match c {
        alacritty_terminal::vte::ansi::Color::Named(n) => n as u64,
        alacritty_terminal::vte::ansi::Color::Indexed(i) => 1000 + u64::from(i),
        alacritty_terminal::vte::ansi::Color::Spec(r) => 2000 + (u64::from(r.r) << 16 | u64::from(r.g) << 8 | u64::from(r.b)),
    }
}

fn row_hash(model: &TermModel, line: Line) -> u64 {
    let grid = model.term().grid();
    let row = &grid[line];
    let mut h = 0xcbf29ce484222325u64;
    for c in 0..grid.columns() {
        let cell = &row[Column(c)];
        h = mix(h, u64::from(cell.c as u32) | u64::from(cell.flags.bits()) << 32);
        h = mix(h, color_key(cell.fg));
        h = mix(h, color_key(cell.bg));
    }
    h
}

fn build_row(st: &mut PaintState, model: &TermModel, line: Line, window: &Window) -> RowCache {
    let grid = model.term().grid();
    let row = &grid[line];
    let cols = grid.columns();
    let mut bgs: Vec<(u16, u16, Hsla)> = Vec::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut cur: Option<Seg> = None;
    let mut spaces = 0u16;
    let default_bg = TermColor::Default;
    for c in 0..cols {
        let cell = &row[Column(c)];
        if cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        let wide = cell.flags.contains(Flags::WIDE_CHAR);
        let width = if wide { 2 } else { 1 };
        let (fgc, bgc) = (term_color(cell.fg, true), term_color(cell.bg, false));
        let inverse = cell.flags.contains(Flags::INVERSE);
        let palette = &st.palette;
        let (fg, bg) = *st.colors.entry((ckey(fgc), ckey(bgc), inverse)).or_insert_with(|| palette.cell_colors(fgc, bgc, inverse));
        if bgc != default_bg || inverse {
            let color = hsla(bg.opaque());
            match bgs.last_mut() {
                Some(last) if last.1 == c as u16 && last.2 == color => last.1 = c as u16 + width,
                _ => bgs.push((c as u16, c as u16 + width, color)),
            }
        }
        let ch = if cell.c == '\0' || cell.flags.contains(Flags::HIDDEN) { ' ' } else { cell.c };
        let underline = cell.flags.intersects(Flags::UNDERLINE | Flags::DOUBLE_UNDERLINE | Flags::UNDERCURL);
        let mut fg_h = hsla(fg);
        if cell.flags.contains(Flags::DIM) {
            fg_h.a *= 0.6;
        }
        let bold = cell.flags.contains(Flags::BOLD);
        let italic = cell.flags.contains(Flags::ITALIC);
        if ch == ' ' && !underline {
            spaces += 1;
            continue;
        }
        let same = cur.as_ref().is_some_and(|s| s.fg == fg_h && s.bold == bold && s.italic == italic && s.underline == underline && !wide && s.cells > 0 && s.col + s.cells + spaces == c as u16);
        if same && spaces < 3 {
            let s = cur.as_mut().expect("same implies cur");
            for _ in 0..spaces {
                s.text.push(' ');
            }
            s.cells += spaces + 1;
            s.text.push(ch);
            if let Some(extra) = cell.zerowidth() {
                s.text.extend(extra.iter());
            }
        } else {
            if let Some(s) = cur.take() {
                segs.push(s);
            }
            let mut text = String::new();
            text.push(ch);
            if let Some(extra) = cell.zerowidth() {
                text.extend(extra.iter());
            }
            let seg = Seg { col: c as u16, cells: width, text, fg: fg_h, bold, italic, underline };
            if wide {
                segs.push(seg);
            } else {
                cur = Some(seg);
            }
        }
        spaces = 0;
    }
    if let Some(s) = cur.take() {
        segs.push(s);
    }
    let lines = segs
        .into_iter()
        .map(|s| {
            let mut f = font(FONT_FAMILY);
            if s.bold {
                f = f.bold();
            }
            if s.italic {
                f = f.italic();
            }
            let run = TextRun {
                len: s.text.len(),
                font: f,
                color: s.fg,
                background_color: None,
                underline: s.underline.then(|| UnderlineStyle { thickness: px(1.0), color: Some(s.fg), wavy: false }),
                strikethrough: None,
            };
            let force = st.cell_w * f32::from(s.cells.max(1)) / f32::from(s.text.chars().count().max(1) as u16).max(1.0);
            let shaped = window.text_system().shape_line(SharedString::from(s.text), px(FONT_SIZE), &[run], Some(force));
            (s.col, shaped)
        })
        .collect();
    RowCache { hash: 0, bgs, lines }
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

pub fn paint_pane(st: &mut PaintState, model_lock: &std::sync::Mutex<TermModel>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let model = crate::util::lock(model_lock);
    let scale_key = (window.scale_factor() * 100.0) as u32;
    let (cols, rows) = (model.cols(), model.rows());
    if st.geometry != (cols, rows, scale_key) {
        st.rows.clear();
        st.rows.resize_with(usize::from(rows), || None);
        st.geometry = (cols, rows, scale_key);
    }
    st.bounds = bounds;
    window.paint_quad(fill(bounds, hsla(st.palette.bg)));
    let off = model.term().grid().display_offset() as i32;
    let origin = bounds.origin;
    let (cw, ch) = (st.cell_w, st.cell_h);
    let sel = st.selection.map(|s| s.range(&model));
    let sel_color = hsla(st.palette.selection);
    for r in 0..rows {
        let line = Line(i32::from(r) - off);
        let hash = row_hash(&model, line);
        st.total_rows += 1;
        let stale = !matches!(&st.rows[usize::from(r)], Some(c) if c.hash == hash);
        if stale {
            let mut built = build_row(st, &model, line, window);
            built.hash = hash;
            st.rows[usize::from(r)] = Some(built);
            st.shaped_rows += 1;
        }
        let y = origin.y + ch * f32::from(r);
        let Some(cache) = &st.rows[usize::from(r)] else { continue };
        for (c0, c1, color) in &cache.bgs {
            let b = Bounds::new(point(origin.x + cw * f32::from(*c0), y), size(cw * f32::from(c1 - c0), ch));
            window.paint_quad(fill(b, *color));
        }
        if let Some(range) = sel {
            let abs = model.counted().abs_of(line);
            if abs >= range.start.0 && abs <= range.end.0 {
                let from = if abs == range.start.0 { range.start.1 } else { 0 };
                let to = if abs == range.end.0 { range.end.1 } else { cols.saturating_sub(1) };
                let b = Bounds::new(point(origin.x + cw * f32::from(from), y), size(cw * f32::from(to.saturating_sub(from) + 1), ch));
                window.paint_quad(fill(b, sel_color));
            }
        }
        for (col, shaped) in &cache.lines {
            let _ = shaped.paint(point(origin.x + cw * f32::from(*col), y), ch, TextAlign::Left, None, window, cx);
        }
    }
    if off == 0 && model.term().mode().contains(TermMode::SHOW_CURSOR) {
        let cur = model.term().grid().cursor.point;
        if cur.line.0 >= 0 && (cur.line.0 as u16) < rows {
            let mut color = hsla(st.palette.cursor);
            color.a = if st.active { 0.75 } else { 0.35 };
            let b = Bounds::new(point(origin.x + cw * cur.column.0 as f32, origin.y + ch * cur.line.0 as f32), size(cw, ch));
            window.paint_quad(fill(b, color));
        }
    }
}

fn ckey(c: TermColor) -> u64 {
    match c {
        TermColor::Default => 0,
        TermColor::Indexed(i) => 1 + u64::from(i),
        TermColor::Rgb(r, g, b) => (1u64 << 32) | (u64::from(r) << 16) | (u64::from(g) << 8) | u64::from(b),
    }
}
