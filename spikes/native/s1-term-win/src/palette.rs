use alacritty_terminal::vte::ansi::{Color, NamedColor};
use gpui::{Hsla, Rgba};
use term_core::palette::{Rgba8, TermColor, TermPalette};

pub fn dark() -> TermPalette {
    let c = |r, g, b| Rgba8::rgb(r, g, b);
    TermPalette {
        ansi: [
            c(0x1e, 0x1e, 0x1e), c(0xcd, 0x31, 0x31), c(0x0d, 0xbc, 0x79), c(0xe5, 0xe5, 0x10),
            c(0x24, 0x72, 0xc8), c(0xbc, 0x3f, 0xbc), c(0x11, 0xa8, 0xcd), c(0xe5, 0xe5, 0xe5),
            c(0x66, 0x66, 0x66), c(0xf1, 0x4c, 0x4c), c(0x23, 0xd1, 0x8b), c(0xf5, 0xf5, 0x43),
            c(0x3b, 0x8e, 0xea), c(0xd6, 0x70, 0xd6), c(0x29, 0xb8, 0xdb), c(0xff, 0xff, 0xff),
        ],
        bg: c(0x14, 0x16, 0x1a),
        fg: c(0xd4, 0xd4, 0xd4),
        cursor: c(0x4d, 0xa3, 0xff),
        cursor_text: c(0x14, 0x16, 0x1a),
        selection: c(0x26, 0x4f, 0x78),
        selection_inactive: c(0x3a, 0x3d, 0x41),
        find_match: c(0x51, 0x5c, 0x6a),
        find_active: c(0xea, 0x5c, 0x00),
        mark_ok: c(0x23, 0xd1, 0x8b),
        mark_fail: c(0xf1, 0x4c, 0x4c),
    }
}

pub fn term_color(c: Color, fg: bool) -> TermColor {
    match c {
        Color::Spec(rgb) => TermColor::Rgb(rgb.r, rgb.g, rgb.b),
        Color::Indexed(i) => TermColor::Indexed(i),
        Color::Named(n) => {
            let v = n as usize;
            match v {
                0..=15 => TermColor::Indexed(v as u8),
                259..=266 => TermColor::Indexed((v - 259) as u8),
                _ => {
                    let _ = (fg, NamedColor::Foreground);
                    TermColor::Default
                }
            }
        }
    }
}

pub fn hsla(c: Rgba8) -> Hsla {
    Rgba { r: f32::from(c.r) / 255.0, g: f32::from(c.g) / 255.0, b: f32::from(c.b) / 255.0, a: f32::from(c.a) / 255.0 }.into()
}
