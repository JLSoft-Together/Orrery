pub mod minimum;
pub mod rgba;
pub mod xterm;

use crate::theme::extra::native;
use crate::theme::resolve::{db, resolve, ThemeInputs};
use crate::theme::rgba::Rgba;
use crate::theme::{Scheme, Tokens};

pub use minimum::minimum_contrast;
pub use rgba::Rgba8;

pub const MIN_CONTRAST: f64 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermColor {
    Default,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Fg,
    Bg,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TermPalette {
    pub ansi: [Rgba8; 16],
    pub bg: Rgba8,
    pub fg: Rgba8,
    pub cursor: Rgba8,
    pub cursor_text: Rgba8,
    pub selection: Rgba8,
    pub selection_inactive: Rgba8,
    pub find_match: Rgba8,
    pub find_active: Rgba8,
    pub mark_ok: Rgba8,
    pub mark_fail: Rgba8,
}

fn from_token(c: Rgba) -> Rgba8 {
    Rgba8::rgb(c.r(), c.g(), c.b()).with_alpha(c.a())
}

fn pick(t: &Tokens, key: &str) -> Option<Rgba8> {
    Rgba8::parse(t.get(key)?)
}

impl TermPalette {
    pub fn from_tokens(t: &Tokens, sky_well: bool) -> Option<TermPalette> {
        let mut ansi = [Rgba8::rgb(0, 0, 0); 16];
        for (i, slot) in ansi.iter_mut().enumerate() {
            *slot = pick(t, &format!("ansi-{i}"))?.opaque();
        }
        let well = pick(t, "well")?;
        let selection = pick(t, "well-selection")?;
        Some(TermPalette {
            ansi,
            bg: if sky_well { well.with_alpha(0) } else { well },
            fg: pick(t, "well-ink")?,
            cursor: pick(t, "accent")?,
            cursor_text: well,
            selection,
            selection_inactive: selection,
            find_match: selection,
            find_active: ansi[3],
            mark_ok: ansi[10],
            mark_fail: ansi[9],
        })
    }

    pub fn for_theme(id: &str, scheme: Scheme, inputs: &ThemeInputs, sky_well: bool) -> Option<TermPalette> {
        let tokens = resolve(db(), id, scheme, inputs)?;
        let palette = TermPalette::from_tokens(&tokens, sky_well)?;
        Some(match native(id, scheme) {
            Some(n) => TermPalette { cursor: from_token(n.extra.term_cursor), ..palette },
            None => palette,
        })
    }

    pub fn resolve(&self, color: TermColor, role: Role) -> Rgba8 {
        match color {
            TermColor::Default => match role {
                Role::Fg => self.fg,
                Role::Bg => self.bg,
            },
            TermColor::Indexed(i) if i < 16 => self.ansi[i as usize],
            TermColor::Indexed(i) => xterm::indexed_extended(i),
            TermColor::Rgb(r, g, b) => Rgba8::rgb(r, g, b),
        }
    }

    pub fn cell_colors(&self, fg: TermColor, bg: TermColor, inverse: bool) -> (Rgba8, Rgba8) {
        let (f, b) = (self.resolve(fg, Role::Fg), self.resolve(bg, Role::Bg));
        let (f, b) = if inverse { (self.opaque_bg(b), f) } else { (f, b) };
        (minimum_contrast(f, self.opaque_bg(b), MIN_CONTRAST), b)
    }

    fn opaque_bg(&self, c: Rgba8) -> Rgba8 {
        if c.a == 0 {
            c.opaque()
        } else {
            c
        }
    }
}
