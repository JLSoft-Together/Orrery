use super::theme::ThemeId;
use ui_base::term_palette::{Rgba8, TermPalette};
use ui_base::theme::resolve::ThemeInputs;

const fn hex(v: u32) -> Rgba8 {
    Rgba8::rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

const ANSI_DARK: [Rgba8; 16] = [
    hex(0x1c1c1e),
    hex(0xff453a),
    hex(0x30d158),
    hex(0xffd60a),
    hex(0x0a84ff),
    hex(0xbf5af2),
    hex(0x64d2ff),
    hex(0xd1d1d6),
    hex(0x8e8e93),
    hex(0xff6961),
    hex(0x4ae36d),
    hex(0xffe55c),
    hex(0x409cff),
    hex(0xda8fff),
    hex(0x8be3ff),
    hex(0xf5f5f7),
];

const ANSI_LIGHT: [Rgba8; 16] = [
    hex(0x1c1e22),
    hex(0xc4001a),
    hex(0x1b6f30),
    hex(0x7f5500),
    hex(0x1f5fc8),
    hex(0x8a2ca8),
    hex(0x0b6578),
    hex(0x6b6f78),
    hex(0x55595f),
    hex(0xb3261e),
    hex(0x17804f),
    hex(0x855500),
    hex(0x1f6fe0),
    hex(0x7b3fc4),
    hex(0x0d7186),
    hex(0x3a3d44),
];

fn build(ansi: [Rgba8; 16], bg: Rgba8, fg: Rgba8, cursor: Rgba8, selection: Rgba8, find_match: Rgba8, find_active: Rgba8) -> TermPalette {
    TermPalette { ansi, bg, fg, cursor, cursor_text: bg, selection, selection_inactive: selection, find_match, find_active, mark_ok: ansi[10], mark_fail: ansi[9] }
}

pub fn light() -> TermPalette {
    build(ANSI_LIGHT, hex(0xfbfbfc), hex(0x1c1e22), hex(0x55555f), hex(0xcdd9f0), hex(0xf3e3b3), hex(0xf2c14e))
}

pub fn dark(bg: Rgba8) -> TermPalette {
    build(ANSI_DARK, bg, hex(0xe5e5ea), hex(0xe5e5ea), hex(0x36325a), hex(0x4a4330), hex(0x8a6d1e))
}

fn is_dark_bg(c: Rgba8) -> bool {
    let ch = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b) < 0.18
}

pub fn on_canvas(p: TermPalette, canvas: Rgba8, dark: bool) -> TermPalette {
    let base = if is_dark_bg(p.bg) == dark {
        p
    } else if dark {
        self::dark(canvas)
    } else {
        light()
    };
    TermPalette { bg: canvas, cursor_text: canvas, ..base }
}

pub fn for_theme(id: ThemeId) -> TermPalette {
    match id {
        ThemeId::OrreryLight => light(),
        ThemeId::Galaxy => dark(hex(0x000000)),
        _ => {
            let (src, scheme) = id.source();
            let fallback = if id.is_dark() { dark(hex(0x17171a)) } else { light() };
            TermPalette::for_theme(src, scheme, &ThemeInputs::default(), false).unwrap_or(fallback)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: Rgba8) -> f64 {
        let ch = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b)
    }

    fn contrast(a: Rgba8, b: Rgba8) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn light_theme_gets_light_terminal() {
        let p = for_theme(ThemeId::OrreryLight);
        assert!(lum(p.bg) > 0.85);
        assert!(contrast(p.fg, p.bg) >= 7.0);
        for i in [1usize, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14] {
            assert!(contrast(p.ansi[i], p.bg) >= 4.5, "ansi {i}");
        }
    }

    #[test]
    fn dark_themes_stay_dark() {
        for id in [ThemeId::OrreryDark, ThemeId::Galaxy] {
            let p = for_theme(id);
            assert!(lum(p.bg) < 0.05, "{}", id.as_str());
            assert!(contrast(p.fg, p.bg) >= 7.0);
        }
        assert_eq!(for_theme(ThemeId::Galaxy).bg, Rgba8::rgb(0, 0, 0));
    }

    #[test]
    fn selection_differs_from_background() {
        for id in ThemeId::ALL {
            let p = for_theme(id);
            assert_ne!(p.selection, p.bg);
            assert_ne!(p.find_match, p.find_active);
        }
    }
}
