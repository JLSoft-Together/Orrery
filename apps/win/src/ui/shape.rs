use super::fonts;
use super::tokens::Radius;
use super::theme::{hsla, theme};
use gpui::{App, BoxShadow, Div, Hsla, Pixels, SharedString, point, prelude::*, px};
use ui_base::term_palette::Rgba8;
use ui_base::theme::extra;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    Tag,
    Control,
    Card,
    Dialog,
    Menu,
    Palette,
    Toast,
}

fn base(c: Corner) -> Corner {
    match c {
        Corner::Menu | Corner::Toast => Corner::Card,
        Corner::Palette => Corner::Dialog,
        other => other,
    }
}

fn own_corner(c: Corner, cx: &App) -> Option<u16> {
    let (src, scheme) = theme(cx).id.source();
    let own = extra::native(src, scheme)?.corners;
    match c {
        Corner::Menu => Some(own.menu),
        Corner::Palette => Some(own.palette),
        Corner::Toast => Some(own.toast),
        _ => None,
    }
}

pub fn radius(c: Corner, cx: &App) -> Pixels {
    if let Some(r) = own_corner(c, cx) {
        return px(f32::from(r));
    }
    let c = base(c);
    let s = &theme(cx).shape;
    if s.is_frame() {
        return match c {
            Corner::Tag => Radius::TAG,
            Corner::Control => Radius::CONTROL,
            Corner::Dialog | Corner::Palette => Radius::DIALOG,
            _ => Radius::CARD,
        };
    }
    px(f32::from(match c {
        Corner::Tag => s.radius_inner,
        Corner::Control => s.radius_control,
        Corner::Dialog | Corner::Palette => s.radius_window,
        _ => s.radius_card,
    }))
}

pub fn row_h(cx: &App) -> Pixels {
    px(f32::from(theme(cx).shape.row))
}

pub fn tab_h(cx: &App) -> Pixels {
    px(f32::from(theme(cx).shape.tab))
}

pub fn pane_head_h(cx: &App) -> Pixels {
    px(f32::from(theme(cx).shape.pane_head))
}

pub fn gap_shell(cx: &App) -> Pixels {
    px(f32::from(theme(cx).shape.gap_shell))
}

pub fn pane_ring_w(cx: &App) -> Pixels {
    px(f32::from(theme(cx).shape.pane_ring_w))
}

pub fn label_text(content: &str, cx: &App) -> SharedString {
    if theme(cx).shape.label_upper { SharedString::from(content.to_uppercase()) } else { SharedString::from(content.to_owned()) }
}

pub fn label(content: &str, cx: &App) -> Div {
    let s = &theme(cx).shape;
    let d = gpui::div().child(label_text(content, cx));
    if s.label_mono { d.font(fonts::mono()) } else { d }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowSpec {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba8,
}

fn split_layers(css: &str) -> Vec<&str> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
    for (i, ch) in css.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(css[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(css[start..].trim());
    out.retain(|s| !s.is_empty());
    out
}

fn length(s: &str) -> Option<f32> {
    s.strip_suffix("px").unwrap_or(s).parse().ok()
}

fn channel(s: &str) -> Option<u8> {
    s.trim().parse::<f32>().ok().map(|v| v.round().clamp(0.0, 255.0) as u8)
}

fn parse_color(s: &str) -> Option<Rgba8> {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let v = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        return Some(Rgba8::rgb(v(0)?, v(2)?, v(4)?));
    }
    let inner = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb("))?.strip_suffix(')')?;
    let norm = inner.replace(['/', ','], " ");
    let parts: Vec<&str> = norm.split_whitespace().collect();
    if parts.len() < 3 {
        return None;
    }
    let alpha = match parts.get(3) {
        Some(a) => (a.parse::<f32>().ok()?.clamp(0.0, 1.0) * 255.0).round() as u8,
        None => 255,
    };
    Some(Rgba8::rgb(channel(parts[0])?, channel(parts[1])?, channel(parts[2])?).with_alpha(alpha))
}

pub fn parse_shadow(css: &str) -> Vec<ShadowSpec> {
    let mut out = Vec::new();
    for layer in split_layers(css) {
        let at = layer.find(['#', 'r']).unwrap_or(layer.len());
        let (lens, color) = layer.split_at(at);
        let nums: Vec<f32> = lens.split_whitespace().filter_map(length).collect();
        let Some(color) = parse_color(color) else { continue };
        if nums.len() < 2 {
            continue;
        }
        out.push(ShadowSpec { x: nums[0], y: nums[1], blur: nums.get(2).copied().unwrap_or(0.0), spread: nums.get(3).copied().unwrap_or(0.0), color });
    }
    out
}

pub fn card_shadow(cx: &App) -> Option<Vec<BoxShadow>> {
    let css = theme(cx).shape.card_shadow?;
    let specs = parse_shadow(css);
    if specs.is_empty() {
        return None;
    }
    Some(
        specs
            .into_iter()
            .map(|s| {
                let color: Hsla = hsla(s.color);
                BoxShadow { color, offset: point(px(s.x), px(s.y)), blur_radius: px(s.blur), spread_radius: px(s.spread), inset: false }
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_light_legacy_shadow() {
        let v = parse_shadow("0 0 0 0.5px rgb(0 0 0 / 0.07), 0 1px 3px rgb(0 0 0 / 0.05)");
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].blur, v[0].spread), (0.0, 0.5));
        assert_eq!((v[1].y, v[1].blur), (1.0, 3.0));
        assert_eq!(v[0].color.a, 18);
    }

    #[test]
    fn parses_hex_shadow() {
        let v = parse_shadow("0 0 0 1px #262a31");
        assert_eq!(v, vec![ShadowSpec { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Rgba8::rgb(0x26, 0x2a, 0x31) }]);
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_shadow("").is_empty());
        assert!(parse_shadow("none").is_empty());
        assert!(parse_shadow("0 0 rgb(1 2)").is_empty());
    }
}
