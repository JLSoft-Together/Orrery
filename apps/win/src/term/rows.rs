use crate::ui::fonts;
use crate::ui::theme::hsla;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::vte::ansi::Color;
use gpui::{Hsla, Pixels, ShapedLine, SharedString, TextRun, UnderlineStyle, Window, px};
use std::collections::HashMap;
use term_core::TermModel;
use term_core::palette::{Rgba8, TermColor, TermPalette};

pub struct Seg {
    col: u16,
    cells: u16,
    text: String,
    fg: Hsla,
    bold: bool,
    italic: bool,
    underline: bool,
}

pub struct RowPlan {
    pub hash: u64,
    bgs: Vec<(u16, u16, Hsla)>,
    segs: Vec<Seg>,
}

pub struct RowCache {
    pub bgs: Vec<(u16, u16, Hsla)>,
    pub lines: Vec<(u16, ShapedLine)>,
    pub used: u64,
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
    }
    h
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
        let wide = cell.flags.contains(Flags::WIDE_CHAR);
        let width = if wide { 2 } else { 1 };
        let (fgc, bgc) = (term_color(cell.fg), term_color(cell.bg));
        let inverse = cell.flags.contains(Flags::INVERSE);
        let (fg, bg) = *colors.entry((ckey(fgc), ckey(bgc), inverse)).or_insert_with(|| palette.cell_colors(fgc, bgc, inverse));
        if bgc != TermColor::Default || inverse {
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
        let same = cur
            .as_ref()
            .is_some_and(|s| s.fg == fg_h && s.bold == bold && s.italic == italic && s.underline == underline && !wide && s.cells > 0 && s.col + s.cells + spaces == c as u16);
        if same && spaces < 3 {
            let s = cur.as_mut().expect("same implies cur");
            (0..spaces).for_each(|_| s.text.push(' '));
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
    RowPlan { hash, bgs, segs }
}

pub fn shape_row(plan: RowPlan, cell_w: Pixels, font_size: f32, window: &Window, used: u64) -> RowCache {
    let lines = plan
        .segs
        .into_iter()
        .map(|s| {
            let mut f = fonts::mono();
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
            let force = cell_w * f32::from(s.cells.max(1)) / f32::from(s.text.chars().count().max(1) as u16).max(1.0);
            (s.col, window.text_system().shape_line(SharedString::from(s.text), px(font_size), &[run], Some(force)))
        })
        .collect();
    RowCache { bgs: plan.bgs, lines, used }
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
