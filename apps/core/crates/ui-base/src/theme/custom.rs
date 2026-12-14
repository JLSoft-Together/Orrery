use super::color::*;
use super::Scheme;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub const CUSTOM_THEME_VERSION: u64 = 1;
pub const CUSTOM_RECENT_MAX: usize = 8;
pub const CUSTOM_CLARITY_DEFAULT: f64 = 50.0;
pub const CUSTOM_MIN_TEXT: f64 = 4.5;
pub const CUSTOM_MIN_GLYPH: f64 = 3.0;
pub const PALETTE_DEFAULT: &str = "mist";
pub const PALETTE_CUSTOM: &str = "custom";

pub const CUSTOM_VAR_KEYS: [&str; 15] = [
    "--ccm-canvas",
    "--ccm-bg-a",
    "--ccm-bg-b",
    "--ccm-bg-c",
    "--ccm-material",
    "--ccm-material-pop",
    "--ccm-ink",
    "--ccm-ink-muted",
    "--ccm-ink-faint",
    "--ccm-accent",
    "--ccm-accent-ink",
    "--ccm-on-accent",
    "--ccm-accent-hi",
    "--ccm-well",
    "--ccm-glass",
];

pub type CustomVars = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq)]
pub struct CustomThemeConfig {
    pub seed: String,
    pub accent: String,
    pub glow_a: Option<String>,
    pub glow_b: Option<String>,
    pub tint: Option<String>,
    pub auto_glow: bool,
    pub clarity: f64,
    pub recent: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomSchemeResult {
    pub vars: CustomVars,
    pub adjusted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomTheme {
    pub light: CustomSchemeResult,
    pub dark: CustomSchemeResult,
}

impl CustomTheme {
    pub fn scheme(&self, scheme: Scheme) -> &CustomSchemeResult {
        if scheme.is_light() {
            &self.light
        } else {
            &self.dark
        }
    }
}

fn rgba_string(rgb: Rgb, alpha: f64) -> String {
    let b = |x: f64| js_round(clamp(x, 0.0, 1.0) * 255.0) as u8;
    format!("rgb({} {} {} / {})", b(rgb[0]), b(rgb[1]), b(rgb[2]), fmt_number(fixed3(alpha)))
}

pub fn glass_alpha(clarity: f64, scheme: Scheme) -> f64 {
    let t = clamp(if clarity.is_finite() { clarity } else { CUSTOM_CLARITY_DEFAULT }, 0.0, 100.0);
    let (opaque, mid, clear) = if scheme.is_light() { (0.85, 0.55, 0.25) } else { (0.14, 0.05, 0.02) };
    let a = if t <= 50.0 { opaque + (mid - opaque) * (t / 50.0) } else { mid + (clear - mid) * ((t - 50.0) / 50.0) };
    fixed3(a)
}

fn mid_hue(a: f64, b: f64) -> f64 {
    let d = ((b - a + 540.0) % 360.0) - 180.0;
    wrap_hue(a + d / 2.0)
}

#[allow(clippy::manual_clamp)]
pub fn auto_glow_colors(accent_hex: &str) -> (String, String) {
    let acc = hex_to_oklch(accent_hex);
    let c = acc.c.max(0.06).min(0.14);
    (oklch_to_hex(Oklch { l: 0.74, c, h: acc.h - 40.0 }), oklch_to_hex(Oklch { l: 0.74, c, h: acc.h + 50.0 }))
}

pub fn effective_tint(cfg: &CustomThemeConfig) -> String {
    if let Some(t) = &cfg.tint {
        return t.clone();
    }
    let acc = hex_to_oklch(&cfg.accent);
    oklch_to_hex(Oklch { l: 0.6, c: (acc.c * 0.3).min(0.04), h: acc.h })
}

fn tint_of(cfg: &CustomThemeConfig) -> (f64, f64) {
    if let Some(t) = &cfg.tint {
        let o = hex_to_oklch(t);
        return (o.h, o.c.min(0.04));
    }
    let acc = hex_to_oklch(&cfg.accent);
    (acc.h, (acc.c * 0.2).min(0.022))
}

fn glows_of(cfg: &CustomThemeConfig) -> (Oklch, Oklch) {
    let (auto_a, auto_b) = auto_glow_colors(&cfg.accent);
    let pick = |manual: &Option<String>, auto: String| match manual {
        Some(m) if !cfg.auto_glow => m.clone(),
        _ => auto,
    };
    (hex_to_oklch(&pick(&cfg.glow_a, auto_a)), hex_to_oklch(&pick(&cfg.glow_b, auto_b)))
}

struct Glow {
    rgb: Rgb,
    alpha: f64,
}

impl Glow {
    fn paint(&self) -> String {
        if self.alpha >= 1.0 {
            rgb_to_hex(self.rgb)
        } else {
            rgba_string(self.rgb, self.alpha)
        }
    }
}

pub fn build_custom_scheme(cfg: &CustomThemeConfig, scheme: Scheme) -> CustomSchemeResult {
    let light = scheme.is_light();
    let (th, tc) = tint_of(cfg);
    let tone = |l: f64, k: f64| Oklch { l, c: tc * k, h: th };
    let canvas_o = if light { tone(0.96, 0.4) } else { tone(0.19, 0.8) };
    let material_o = if light { tone(0.985, 0.2) } else { tone(0.235, 1.0) };
    let pop_o = if light { tone(0.993, 0.12) } else { tone(0.26, 1.0) };
    let well_o = if light { tone(0.2, 0.8) } else { tone(0.14, 0.6) };
    let canvas = oklch_to_rgb(canvas_o);
    let material = oklch_to_rgb(material_o);
    let pop = oklch_to_rgb(pop_o);

    let (ga, gb) = glows_of(cfg);
    let gc_hue = mid_hue(ga.h, gb.h);
    let gc_c = ga.c.min(gb.c) * 0.7;
    let glow = |o: Oklch, alpha: f64| {
        if light {
            Glow { rgb: oklch_to_rgb(Oklch { l: 0.9, c: o.c.min(0.07), h: o.h }), alpha: 1.0 }
        } else {
            Glow { rgb: oklch_to_rgb(Oklch { l: clamp(o.l, 0.45, 0.65), c: o.c.min(0.14), h: o.h }), alpha }
        }
    };
    let bg_a = glow(ga, 0.22);
    let bg_b = glow(gb, 0.2);
    let bg_c = if light {
        Glow { rgb: oklch_to_rgb(Oklch { l: 0.92, c: gc_c.min(0.05), h: gc_hue }), alpha: 1.0 }
    } else {
        glow(Oklch { l: 0.55, c: gc_c, h: gc_hue }, 0.15)
    };

    let glass = glass_alpha(cfg.clarity, scheme);
    let surface = if light { 0.58 } else { 0.06 };
    let lows = [canvas, over(bg_a.rgb, bg_a.alpha, canvas), over(bg_b.rgb, bg_b.alpha, canvas), over(bg_c.rgb, bg_c.alpha, canvas)];
    let mut grounds: Vec<Rgb> = vec![material, pop];
    grounds.extend(lows);
    for g in lows {
        grounds.push(over(WHITE, glass, g));
        grounds.push(over(WHITE, surface, g));
    }
    let darker = light;

    let chosen = hex_to_oklch(&cfg.accent);
    let base = to_gamut(if light { chosen } else { Oklch { l: chosen.l.max(0.72), ..chosen } });
    let accent_o = fit_contrast(base, &grounds, CUSTOM_MIN_GLYPH, darker);
    let adjusted = (accent_o.l - base.l).abs() > 0.005;
    let accent = oklch_to_rgb(accent_o);
    let mut ink_grounds = grounds.clone();
    ink_grounds.extend(grounds.iter().map(|g| over(accent, 0.14, *g)));
    let accent_ink = fit_contrast(Oklch { l: accent_o.l + if light { -0.05 } else { 0.04 }, ..accent_o }, &ink_grounds, CUSTOM_MIN_TEXT, darker);
    let accent_hi = oklch_to_rgb(Oklch { l: accent_o.l + if light { 0.05 } else { 0.04 }, ..accent_o });

    let deep = oklch_to_rgb(Oklch { l: 0.2, c: accent_o.c.min(0.05), h: accent_o.h });
    let on_accent = if contrast(WHITE, accent) >= contrast(BLACK, accent) {
        WHITE
    } else if contrast(deep, accent) >= CUSTOM_MIN_TEXT {
        deep
    } else {
        BLACK
    };

    let ink_o = fit_contrast(if light { tone(0.27, 1.1) } else { tone(0.94, 0.4) }, &grounds, CUSTOM_MIN_TEXT, darker);
    let muted_o = fit_contrast(if light { tone(0.5, 1.1) } else { tone(0.77, 1.0) }, &grounds, CUSTOM_MIN_TEXT, darker);
    let faint_o = fit_contrast(if light { tone(0.52, 1.1) } else { tone(0.75, 1.0) }, &grounds, CUSTOM_MIN_TEXT, darker);

    let values = [
        rgb_to_hex(canvas),
        bg_a.paint(),
        bg_b.paint(),
        bg_c.paint(),
        rgb_to_hex(material),
        rgb_to_hex(pop),
        oklch_to_hex(ink_o),
        oklch_to_hex(muted_o),
        oklch_to_hex(faint_o),
        rgb_to_hex(accent),
        oklch_to_hex(accent_ink),
        rgb_to_hex(on_accent),
        rgb_to_hex(accent_hi),
        oklch_to_hex(well_o),
        rgba_string(WHITE, glass),
    ];
    let vars = CUSTOM_VAR_KEYS.iter().zip(values).map(|(k, v)| (k.to_string(), v)).collect();
    CustomSchemeResult { vars, adjusted }
}

pub fn build_custom_theme(cfg: &CustomThemeConfig) -> CustomTheme {
    CustomTheme { light: build_custom_scheme(cfg, Scheme::Light), dark: build_custom_scheme(cfg, Scheme::Dark) }
}

pub fn seed_custom_theme(palette_id: &str, palette_accent: &str, recent: &[String]) -> CustomThemeConfig {
    let seed = if palette_id.is_empty() || palette_id == PALETTE_CUSTOM { PALETTE_DEFAULT } else { palette_id };
    CustomThemeConfig {
        seed: seed.to_string(),
        accent: parse_hex(palette_accent).unwrap_or_else(|| "#2a7f9e".to_string()),
        glow_a: None,
        glow_b: None,
        tint: None,
        auto_glow: true,
        clarity: CUSTOM_CLARITY_DEFAULT,
        recent: recent.to_vec(),
    }
}

pub fn push_recent(list: &[String], hex: &str) -> Vec<String> {
    let Some(h) = parse_hex(hex) else {
        return list.to_vec();
    };
    let mut out = vec![h.clone()];
    out.extend(list.iter().filter(|x| **x != h).cloned());
    out.truncate(CUSTOM_RECENT_MAX);
    out
}

fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn opt_hex(o: &Map<String, Value>, key: &str) -> Option<String> {
    o.get(key).and_then(Value::as_str).and_then(parse_hex)
}

pub fn parse_custom_theme(raw: Option<&str>, is_palette: &dyn Fn(&str) -> bool) -> Option<CustomThemeConfig> {
    let data: Value = serde_json::from_str(raw?).ok()?;
    let o = data.as_object()?;
    if o.get("v").and_then(Value::as_u64) != Some(CUSTOM_THEME_VERSION) {
        return None;
    }
    let accent = opt_hex(o, "accent")?;
    let mut recent: Vec<String> = Vec::new();
    if let Some(arr) = o.get("recent").and_then(Value::as_array) {
        for x in arr.iter().rev() {
            recent = push_recent(&recent, &js_string(x));
        }
    }
    recent.truncate(CUSTOM_RECENT_MAX);
    let clarity = match o.get("clarity").and_then(Value::as_f64) {
        Some(n) => clamp(js_round(n), 0.0, 100.0),
        None => CUSTOM_CLARITY_DEFAULT,
    };
    let seed = match o.get("seed").and_then(Value::as_str) {
        Some(s) if s != PALETTE_CUSTOM && is_palette(s) => s.to_string(),
        _ => PALETTE_DEFAULT.to_string(),
    };
    Some(CustomThemeConfig {
        seed,
        accent,
        glow_a: opt_hex(o, "glowA"),
        glow_b: opt_hex(o, "glowB"),
        tint: opt_hex(o, "tint"),
        auto_glow: o.get("autoGlow").and_then(Value::as_bool).unwrap_or(true),
        clarity,
        recent,
    })
}

pub fn custom_theme_json(cfg: &CustomThemeConfig, theme: &CustomTheme) -> Value {
    json!({
        "v": CUSTOM_THEME_VERSION,
        "seed": cfg.seed,
        "accent": cfg.accent,
        "glowA": cfg.glow_a,
        "glowB": cfg.glow_b,
        "tint": cfg.tint,
        "autoGlow": cfg.auto_glow,
        "clarity": if cfg.clarity.fract() == 0.0 { json!(cfg.clarity as i64) } else { json!(cfg.clarity) },
        "recent": cfg.recent,
        "css": { "light": theme.light.vars, "dark": theme.dark.vars },
    })
}

pub fn serialize_custom_theme(cfg: &CustomThemeConfig) -> String {
    custom_theme_json(cfg, &build_custom_theme(cfg)).to_string()
}
