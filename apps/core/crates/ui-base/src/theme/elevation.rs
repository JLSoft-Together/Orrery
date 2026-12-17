use super::generated::{frame, Tokens as Typed};
use super::rgba::Rgba;
use super::{Scheme, Tokens};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Hairline,
    Raised,
    Floating,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Hairline, Level::Raised, Level::Floating];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowSpec {
    pub dy: i16,
    pub blur: u16,
    pub spread: i16,
    pub color: Rgba,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerSpec {
    pub dy: i16,
    pub blur: u16,
    pub spread: i16,
    pub color: Rgba,
    pub inset: bool,
}

impl From<ShadowSpec> for LayerSpec {
    fn from(s: ShadowSpec) -> LayerSpec {
        LayerSpec { dy: s.dy, blur: s.blur, spread: s.spread, color: s.color, inset: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chrome {
    pub hairline: Rgba,
    pub shadow_raised: Rgba,
    pub shadow_floating: Rgba,
    pub tint_hover: Rgba,
    pub tint_selected: Rgba,
    pub tint_accent: Rgba,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ElevationDef {
    pub hairline: String,
    pub raised: String,
    pub floating: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TintDef {
    pub hover: String,
    pub selected: String,
    pub accent: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ChromeDef {
    pub elevation: ElevationDef,
    pub tint: TintDef,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ChromeSchemes {
    pub light: Option<ChromeDef>,
    pub dark: Option<ChromeDef>,
}

impl ChromeSchemes {
    pub fn get(&self, scheme: Scheme) -> Option<&ChromeDef> {
        if scheme.is_light() {
            self.light.as_ref()
        } else {
            self.dark.as_ref()
        }
    }
}

impl ChromeDef {
    pub fn matches(&self, c: &Chrome) -> bool {
        Rgba::parse(&self.elevation.hairline) == Some(c.hairline)
            && Rgba::parse(&self.elevation.raised) == Some(c.shadow_raised)
            && Rgba::parse(&self.elevation.floating) == Some(c.shadow_floating)
            && Rgba::parse(&self.tint.hover) == Some(c.tint_hover)
            && Rgba::parse(&self.tint.selected) == Some(c.tint_selected)
            && Rgba::parse(&self.tint.accent) == Some(c.tint_accent)
    }
}

const BLACK: Rgba = Rgba::rgb8(0, 0, 0);

fn pct(light: u32, dark: u32, scheme: Scheme) -> u32 {
    if scheme.is_light() {
        light
    } else {
        dark
    }
}

fn mix(base: Rgba, percent: u32) -> Rgba {
    let a = (u32::from(base.a()) * percent + 50) / 100;
    Rgba::rgba8(base.r(), base.g(), base.b(), a.min(255) as u8)
}

impl Chrome {
    pub fn derive(ink: Rgba, accent: Rgba, scheme: Scheme) -> Chrome {
        Chrome {
            hairline: mix(ink, pct(12, 12, scheme)),
            shadow_raised: mix(BLACK, pct(8, 36, scheme)),
            shadow_floating: mix(BLACK, pct(18, 60, scheme)),
            tint_hover: mix(ink, pct(6, 6, scheme)),
            tint_selected: mix(accent, pct(14, 14, scheme)),
            tint_accent: mix(accent, pct(22, 22, scheme)),
        }
    }

    pub fn of(t: &Typed, scheme: Scheme) -> Chrome {
        Chrome::derive(t.ink, t.accent, scheme)
    }

    pub fn of_map(m: &Tokens, scheme: Scheme) -> Option<Chrome> {
        let ink = Rgba::parse(m.get("ink")?)?;
        let accent = Rgba::parse(m.get("accent")?)?;
        Some(Chrome::derive(ink, accent, scheme))
    }

    pub fn shadow(&self, level: Level) -> Option<ShadowSpec> {
        match level {
            Level::Hairline => None,
            Level::Raised => Some(ShadowSpec {
                dy: frame::ELEVATION_RAISED_DY as i16,
                blur: frame::ELEVATION_RAISED_BLUR,
                spread: frame::ELEVATION_RAISED_SPREAD as i16,
                color: self.shadow_raised,
            }),
            Level::Floating => Some(ShadowSpec {
                dy: frame::ELEVATION_FLOATING_DY as i16,
                blur: frame::ELEVATION_FLOATING_BLUR,
                spread: frame::ELEVATION_FLOATING_SPREAD,
                color: self.shadow_floating,
            }),
        }
    }

    pub fn ring(&self, level: Level) -> Option<(u16, Rgba)> {
        match level {
            Level::Raised => None,
            Level::Hairline | Level::Floating => Some((frame::ELEVATION_HAIRLINE_W, self.hairline)),
        }
    }
}
