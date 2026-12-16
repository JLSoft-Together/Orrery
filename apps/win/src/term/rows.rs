use crate::ui::theme::hsla;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::Color;
use gpui::{Font, Hsla, Pixels, ShapedLine, SharedString, StrikethroughStyle, TextRun, UnderlineStyle, Window, px};
use std::collections::HashMap;
use term_core::TermModel;
use term_core::palette::{Rgba8, Role, TermColor, TermPalette};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    Single,
    Double,
    Curl,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seg {
    pub col: u16,
    pub cells: u16,
    pub text: String,
    pub fg: Hsla,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub under: Option<(Under, Hsla)>,
    pub wide: bool,
}

pub struct RowPlan {
    pub hash: u64,
    pub bgs: Vec<(u16, u16, Hsla)>,
    pub segs: Vec<Seg>,
}

pub struct RowCache {
    pub bgs: Vec<(u16, u16, Hsla)>,
    pub lines: Vec<(u16, ShapedLine)>,
}

pub type Colors = HashMap<(u64, u64, bool), (Rgba8, Rgba8)>;

fn mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(0x100000001b3).rotate_left(5)
}

fn color_key(c: Color) -> u64 {
    match c {
        Color::Named(n) => n as u64,
        Color::Indexed(i) => 1000 + u64::from(i),
        Color::Spec(r) => 2000 + (u64::from(r.r) << 16 | u64::from(r.g) << 8 | u64::from(r.b)),
    }
}

fn ckey(c: TermColor) -> u64 {
    match c {
        TermColor::Default => 0,
        TermColor::Indexed(i) => 1 + u64::from(i),
        TermColor::Rgb(r, g, b) => (1u64 << 32) | (u64::from(r) << 16) | (u64::from(g) << 8) | u64::from(b),
    }
}

pub fn row_hash(model: &TermModel, line: Line) -> u64 {
    let grid = model.term().grid();
    let row = &grid[line];
    let mut h = 0xcbf29ce484222325u64;
    for c in 0..grid.columns() {
        let cell = &row[Column(c)];
        h = mix(h, u64::from(cell.c as u32) | u64::from(cell.flags.bits()) << 32);
        h = mix(h, color_key(cell.fg));
        h = mix(h, color_key(cell.bg));
        if let Some(extra) = cell.zerowidth() {
            extra.iter().for_each(|z| h = mix(h, u64::from(*z as u32)));
        }
        if let Some(u) = cell.underline_color() {
            h = mix(h, 0x5eed ^ color_key(u));
        }
    }
    h
}

pub fn bold_bright(fg: TermColor, bold: bool) -> TermColor {
    match fg {
        TermColor::Indexed(i) if bold && i < 8 => TermColor::Indexed(i + 8),
        other => other,
    }
}

fn under_of(flags: Flags) -> Option<Under> {
    if flags.contains(Flags::UNDERCURL) {
        Some(Under::Curl)
    } else if flags.contains(Flags::DOUBLE_UNDERLINE) {
        Some(Under::Double)
    } else if flags.intersects(Flags::ALL_UNDERLINES) {
        Some(Under::Single)
    } else {
        None
    }
}

fn cell_text(cell: &Cell, out: &mut String) {
    out.push(if cell.c == '\0' || cell.c == '\t' || cell.flags.contains(Flags::HIDDEN) { ' ' } else { cell.c });
    if let Some(extra) = cell.zerowidth() {
        out.extend(extra.iter());
    }
}

pub fn collect_row(palette: &TermPalette, colors: &mut Colors, model: &TermModel, line: Line, hash: u64) -> RowPlan {
    let grid = model.term().grid();
    let row = &grid[line];
    let mut bgs: Vec<(u16, u16, Hsla)> = Vec::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut cur: Option<Seg> = None;
    let mut spaces = 0u16;
    for c in 0..grid.columns() {
        let cell = &row[Column(c)];
        if cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        let col = c as u16;
        let wide = cell.flags.contains(Flags::WIDE_CHAR);
        let width = if wide && c + 1 < grid.columns() { 2 } else { 1 };
        let bold = cell.flags.contains(Flags::BOLD);
        let (fgc, bgc) = (bold_bright(term_color(cell.fg), bold), term_color(cell.bg));
        let inverse = cell.flags.contains(Flags::INVERSE);
        let (fg, bg) = *colors.entry((ckey(fgc), ckey(bgc), inverse)).or_insert_with(|| palette.cell_colors(fgc, bgc, inverse));
        if bgc != TermColor::Default || inverse {
            let color = hsla(bg.opaque());
            match bgs.last_mut() {
                Some(last) if last.1 == col && last.2 == color => last.1 = col + width,
                _ => bgs.push((col, col + width, color)),
            }
        }
        let mut fg_h = hsla(fg);
        if cell.flags.contains(Flags::DIM) {
            fg_h.a *= 0.6;
        }
        let under = under_of(cell.flags).map(|k| (k, cell.underline_color().map_or(fg_h, |u| hsla(palette.resolve(term_color(u), Role::Fg)))));
        let strike = cell.flags.contains(Flags::STRIKEOUT);
        let italic = cell.flags.contains(Flags::ITALIC);
        let blank = (cell.c == ' ' || cell.c == '\0' || cell.c == '\t' || cell.flags.contains(Flags::HIDDEN)) && cell.zerowidth().is_none();
        if blank && under.is_none() && !strike {
            spaces += 1;
            continue;
        }
        let multi = cell.zerowidth().is_some();
        let same = !wide
            && !multi
            && spaces < 3
            && cur.as_ref().is_some_and(|s| s.fg == fg_h && s.bold == bold && s.italic == italic && s.under == under && s.strike == strike && s.col + s.cells + spaces == col);
        if same {
            let s = cur.as_mut().expect("same implies cur");
            (0..spaces).for_each(|_| s.text.push(' '));
            s.cells += spaces + 1;
            cell_text(cell, &mut s.text);
        } else {
            if let Some(s) = cur.take() {
                segs.push(s);
            }
            let mut text = String::new();
            cell_text(cell, &mut text);
            let seg = Seg { col, cells: width, text, fg: fg_h, bold, italic, strike, under, wide };
            if wide || multi {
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
    RowPlan { hash, bgs, segs }
}

pub fn force_width(seg: &Seg, cell_w: Pixels) -> Option<Pixels> {
    (!seg.wide).then_some(cell_w)
}

pub fn shape_seg(s: Seg, base: &Font, cell_w: Pixels, font_size: f32, window: &Window) -> (u16, ShapedLine) {
    let mut f = base.clone();
    if s.bold {
        f = f.bold();
    }
    if s.italic {
        f = f.italic();
    }
    let force = force_width(&s, cell_w);
    let run = TextRun {
        len: s.text.len(),
        font: f,
        color: s.fg,
        background_color: None,
        underline: s.under.map(|(k, color)| UnderlineStyle { thickness: px(if k == Under::Double { 2.0 } else { 1.0 }), color: Some(color), wavy: k == Under::Curl }),
        strikethrough: s.strike.then_some(StrikethroughStyle { thickness: px(1.0), color: Some(s.fg) }),
    };
    (s.col, window.text_system().shape_line(SharedString::from(s.text), px(font_size), &[run], force))
}

pub fn shape_row(plan: RowPlan, base: &Font, cell_w: Pixels, font_size: f32, window: &Window) -> RowCache {
    let lines = plan.segs.into_iter().map(|s| shape_seg(s, base, cell_w, font_size, window)).collect();
    RowCache { bgs: plan.bgs, lines }
}

pub fn term_color(c: Color) -> TermColor {
    match c {
        Color::Spec(rgb) => TermColor::Rgb(rgb.r, rgb.g, rgb.b),
        Color::Indexed(i) => TermColor::Indexed(i),
        Color::Named(n) => match n as usize {
            v @ 0..=15 => TermColor::Indexed(v as u8),
            v @ 259..=266 => TermColor::Indexed((v - 259) as u8),
            _ => TermColor::Default,
        },
    }
}
