use crate::ui::tokens::shell::Panes;
use gpui::{Hsla, Rgba};

pub const DARK_TERM_MAX: f32 = 0.04;
pub const LIGHT_TERM_MIN: f32 = 0.9;

pub fn luminance(c: Hsla) -> f32 {
    let r = Rgba::from(c);
    let ch = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * ch(r.r) + 0.7152 * ch(r.g) + 0.0722 * ch(r.b)
}

pub fn takes_term_bg(term_bg: Hsla, app_bg: Hsla) -> bool {
    let (t, app_dark) = (luminance(term_bg), luminance(app_bg) < 0.5);
    (t <= DARK_TERM_MAX && app_dark) || (t >= LIGHT_TERM_MIN && !app_dark)
}

pub fn body_opacity(group: usize, focused: usize, groups: usize, terminal: bool) -> f32 {
    if terminal && groups > 1 && group != focused { Panes::UNFOCUSED } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(hex: u32) -> Hsla {
        let ch = |shift: u32| ((hex >> shift) & 0xff) as f32 / 255.0;
        Hsla::from(Rgba { r: ch(16), g: ch(8), b: ch(0), a: 1.0 })
    }

    #[test]
    fn strip_takes_the_terminal_color_only_when_it_is_very_dark_or_very_light_and_matches_the_app() {
        assert!(takes_term_bg(c(0x282c34), c(0x0a0a0a)));
        assert!(!takes_term_bg(c(0x282c34), c(0xffffff)));
        assert!(!takes_term_bg(c(0x3b4252), c(0x0a0a0a)));
        assert!(takes_term_bg(c(0xffffff), c(0xfafafa)));
        assert!(!takes_term_bg(c(0xffffff), c(0x0a0a0a)));
        assert!((luminance(c(0x282c34)) - 0.025).abs() < 0.002);
    }

    #[test]
    fn only_terminals_of_unfocused_groups_dim() {
        assert_eq!(body_opacity(1, 0, 2, true), 0.9);
        assert_eq!(body_opacity(0, 0, 2, true), 1.0);
        assert_eq!(body_opacity(1, 0, 2, false), 1.0);
        assert_eq!(body_opacity(0, 0, 1, true), 1.0);
    }
}
