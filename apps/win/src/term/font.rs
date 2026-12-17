use crate::ui::fonts;
use gpui::{Font, FontFallbacks, FontFeatures};
use std::sync::Arc;

pub const LINE_HEIGHT: f32 = 1.0;

pub const NERD: [&str; 7] = ["MesloLGS NF", "MesloLGS Nerd Font", "Symbols Nerd Font Mono", "Symbols Nerd Font", "JetBrainsMono Nerd Font", "Hack Nerd Font", "FiraCode Nerd Font"];

#[cfg(target_os = "windows")]
pub const TAIL: [&str; 9] =
    ["Cascadia Mono", "Consolas", "Noto Sans Symbols", "Noto Sans Symbols 2", "Segoe UI Emoji", "Segoe UI Symbol", "MS Gothic", "Microsoft YaHei UI", "Malgun Gothic"];

#[cfg(not(target_os = "windows"))]
pub const TAIL: [&str; 9] =
    ["SF Mono", "Menlo", "Noto Sans Symbols", "Noto Sans Symbols 2", "Apple Color Emoji", "Apple Symbols", "Hiragino Sans", "PingFang SC", "Apple SD Gothic Neo"];

pub fn chain(user: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(user.len() + NERD.len() + TAIL.len());
    let mut add = |name: &str| {
        if !out.iter().any(|n| n == name) {
            out.push(name.to_owned());
        }
    };
    let os_tail = |n: &str| TAIL.contains(&n);
    user.iter().filter(|n| !os_tail(n)).for_each(|n| add(n));
    NERD.iter().for_each(|n| add(n));
    TAIL.iter().for_each(|n| add(n));
    out
}

pub fn no_ligatures() -> FontFeatures {
    FontFeatures(Arc::new(vec![("calt".into(), 0), ("liga".into(), 0)]))
}

pub fn term_font() -> Font {
    let mut f = fonts::mono();
    let user = f.fallbacks.as_ref().map(|c| c.fallback_list().to_vec()).unwrap_or_default();
    f.fallbacks = Some(FontFallbacks::from_fonts(chain(&user)));
    f.features = no_ligatures();
    f
}

pub fn line_px(font: f32, ascent: f32, descent: f32) -> f32 {
    let natural = ascent.abs() + descent.abs();
    let base = font * LINE_HEIGHT;
    if natural.is_finite() && natural > base { natural } else { base }
}

pub fn cell_size(advance: f32, line: f32, scale: f32) -> (f32, f32) {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let snap = |v: f32| ((v * s).round() / s).max(1.0 / s);
    (snap(advance), snap(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_keeps_user_first_then_nerd_then_os_without_duplicates() {
        let c = chain(&["Fira Code".into(), "Consolas".into(), "Fira Code".into()]);
        assert_eq!(c[0], "Fira Code");
        assert_eq!(c[1], NERD[0]);
        let pos = |n: &str| c.iter().position(|x| x == n).unwrap_or(usize::MAX);
        assert!(pos(NERD[2]) < pos(TAIL[0]));
        assert!(pos(TAIL[2]) < pos(TAIL[4]), "text symbols before color emoji");
        assert!(pos(TAIL[4]) < pos(TAIL[6]), "emoji before CJK");
        assert_eq!(c.iter().filter(|n| *n == "Consolas" || *n == "Menlo").count(), 1);
        assert_eq!(c.len(), 1 + NERD.len() + TAIL.len());
    }

    #[test]
    fn ligatures_are_off() {
        let f = no_ligatures();
        assert_eq!(f.is_calt_enabled(), Some(false));
        assert!(f.0.iter().any(|(k, v)| k == "liga" && *v == 0));
    }

    #[test]
    fn term_font_has_fallbacks_and_no_ligatures() {
        let f = term_font();
        let list = f.fallbacks.as_ref().map(|c| c.fallback_list().to_vec()).unwrap_or_default();
        assert!(list.iter().any(|n| n == NERD[2]));
        assert!(list.iter().any(|n| n == TAIL[4]));
        assert_eq!(f.features.is_calt_enabled(), Some(false));
    }

    #[test]
    fn cell_size_snaps_to_device_pixels() {
        assert_eq!(cell_size(7.53, 15.625, 1.0), (8.0, 16.0));
        assert_eq!(cell_size(7.53, 15.625, 1.5), (11.0 / 1.5, 23.0 / 1.5));
        let (w, h) = cell_size(7.2, 17.5, 2.0);
        assert_eq!((w * 2.0).fract(), 0.0);
        assert_eq!(h, 17.5);
        assert_eq!(cell_size(0.0, 0.0, 0.0), (1.0, 1.0));
        assert_eq!(cell_size(7.0, 12.0, f32::NAN).0, 7.0);
    }

    #[test]
    fn line_is_one_em_unless_the_font_needs_more_room() {
        assert_eq!(LINE_HEIGHT, 1.0);
        assert_eq!(line_px(14.0, 10.0, -2.0), 14.0);
        assert_eq!(line_px(14.0, 13.0, -3.5), 16.5);
        assert_eq!(line_px(14.0, 13.0, 3.5), 16.5);
        assert_eq!(line_px(14.0, f32::NAN, 1.0), 14.0);
    }
}
