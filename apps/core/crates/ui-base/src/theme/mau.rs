use super::color::js_round;
use super::contrast::Check;
use super::{Scheme, Tokens};
use std::collections::BTreeMap;

pub type MauVars = BTreeMap<String, String>;

const BASE_LIGHT: [(&str, &str); 28] = [
    ("canvas", "#f7f7f7"),
    ("side", "#f2f2f2"),
    ("surface", "#ffffff"),
    ("raised", "#fafafa"),
    ("control", "#ffffff"),
    ("line", "#e5e5e5"),
    ("line-strong", "#d4d4d4"),
    ("ink", "#1f1f1f"),
    ("ink-muted", "#525252"),
    ("ink-faint", "#636363"),
    ("working", "#1f5fbf"),
    ("waiting", "#7a5a00"),
    ("idle", "#636363"),
    ("done", "#1b6e37"),
    ("error", "#c02a2a"),
    ("agent-claude", "#b85a35"),
    ("agent-codex", "#6750b8"),
    ("agent-shell", "#17786f"),
    ("diff-add", "#1b6e37"),
    ("diff-del", "#c02a2a"),
    ("well", "#ffffff"),
    ("well-ink", "#1f1f1f"),
    ("well-dim", "#636363"),
    ("well-green", "#1b6e37"),
    ("well-red", "#c02a2a"),
    ("well-blue", "#1f5fbf"),
    ("well-yellow", "#7a5a00"),
    ("accent", "#0a66d6"),
];

const BASE_DARK: [(&str, &str); 28] = [
    ("canvas", "#1e1e1e"),
    ("side", "#181818"),
    ("surface", "#252525"),
    ("raised", "#2b2b2b"),
    ("control", "#333333"),
    ("line", "#333333"),
    ("line-strong", "#444444"),
    ("ink", "#e6e6e6"),
    ("ink-muted", "#b0b0b0"),
    ("ink-faint", "#9a9a9a"),
    ("working", "#7fb0ff"),
    ("waiting", "#e5c07b"),
    ("idle", "#9a9a9a"),
    ("done", "#6fcf8f"),
    ("error", "#f28b82"),
    ("agent-claude", "#d9825f"),
    ("agent-codex", "#a89cf0"),
    ("agent-shell", "#5cc0b4"),
    ("diff-add", "#6fcf8f"),
    ("diff-del", "#f28b82"),
    ("well", "#121212"),
    ("well-ink", "#e6e6e6"),
    ("well-dim", "#8c8c8c"),
    ("well-green", "#6fcf8f"),
    ("well-red", "#f28b82"),
    ("well-blue", "#8ab4f8"),
    ("well-yellow", "#e5c07b"),
    ("accent", "#4c9aff"),
];

const ANSI_LIGHT: [&str; 12] = ["#1f1f1f", "#8a3fa0", "#0f6f76", "#636363", "#525252", "#a32020", "#155c2e", "#6b4e00", "#174c9c", "#73318a", "#0b5d63", "#3a3a3a"];
const ANSI_DARK: [&str; 12] = ["#2e2e2e", "#d7a6f0", "#5cc0b4", "#cccccc", "#8c8c8c", "#f6a59e", "#8fdca8", "#eed39d", "#a8c7fa", "#e2bdf5", "#82d3c9", "#f2f2f2"];

const LADDER_LIGHT: [(&str, f64); 13] = [
    ("canvas", 0.976),
    ("side", 0.962),
    ("surface", 1.0),
    ("raised", 0.986),
    ("control", 1.0),
    ("line", 0.918),
    ("line-strong", 0.86),
    ("ink", 0.235),
    ("ink-muted", 0.44),
    ("ink-faint", 0.5),
    ("well", 0.995),
    ("well-ink", 0.235),
    ("well-dim", 0.5),
];
const LADDER_DARK: [(&str, f64); 13] = [
    ("canvas", 0.235),
    ("side", 0.205),
    ("surface", 0.255),
    ("raised", 0.278),
    ("control", 0.31),
    ("line", 0.31),
    ("line-strong", 0.37),
    ("ink", 0.925),
    ("ink-muted", 0.77),
    ("ink-faint", 0.7),
    ("well", 0.175),
    ("well-ink", 0.925),
    ("well-dim", 0.66),
];

const AVOID: [(&str, f64); 7] = [("error", 25.0), ("agent-claude", 45.0), ("waiting", 85.0), ("done", 145.0), ("agent-shell", 185.0), ("working", 255.0), ("agent-codex", 290.0)];
const HUE_GAP: f64 = 18.0;

pub const MAU_TEXT: [&str; 11] = ["ink", "ink-muted", "ink-faint", "accent-ink", "working", "waiting", "idle", "done", "error", "diff-add", "diff-del"];
pub const MAU_GLYPH: [&str; 4] = ["accent", "agent-claude", "agent-codex", "agent-shell"];
pub const MAU_WELL: [&str; 7] = ["well-ink", "well-dim", "well-accent", "well-green", "well-red", "well-blue", "well-yellow"];
pub const MAU_SOFT: [(&str, f64); 7] = [("working", 0.12), ("waiting", 0.14), ("error", 0.12), ("done", 0.14), ("diff-add", 0.14), ("diff-del", 0.12), ("accent-ink", 0.14)];

fn base(scheme: Scheme) -> Tokens {
    let src = if scheme.is_light() { &BASE_LIGHT } else { &BASE_DARK };
    src.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn preset(scheme: Scheme, accent: &str, accent_ink: &str, on_accent: &str) -> Tokens {
    let mut t = base(scheme);
    t.insert("accent".into(), accent.into());
    t.insert("accent-ink".into(), accent_ink.into());
    t.insert("on-accent".into(), on_accent.into());
    t.insert("well-accent".into(), accent_ink.into());
    t
}

pub fn mau_mono(scheme: Scheme) -> Tokens {
    if scheme.is_light() {
        preset(scheme, "#262626", "#262626", "#ffffff")
    } else {
        preset(scheme, "#e6e6e6", "#f0f0f0", "#1e1e1e")
    }
}

pub fn mau_blue(scheme: Scheme) -> Tokens {
    if scheme.is_light() {
        preset(scheme, "#0a66d6", "#0758bd", "#ffffff")
    } else {
        preset(scheme, "#4c9aff", "#7fb3ff", "#0a1a33")
    }
}

pub fn mau_oklch_to_hex(l: f64, c: f64, h: f64) -> String {
    let mut c = c;
    let hr = h.to_radians();
    for _ in 0..40 {
        let a = c * hr.cos();
        let b = c * hr.sin();
        let lm = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
        let m = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
        let s = (l - 0.0894841775 * a - 1.291485548 * b).powi(3);
        let lin = [
            4.0767416621 * lm - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * lm + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * lm - 0.7034186147 * m + 1.707614701 * s,
        ];
        if lin.iter().all(|v| *v >= -0.0005 && *v <= 1.0005) || c <= 0.0 {
            let enc = |v: f64| {
                let x = v.clamp(0.0, 1.0);
                let g = if x <= 0.0031308 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
                js_round(g * 255.0) as u8
            };
            return format!("#{:02x}{:02x}{:02x}", enc(lin[0]), enc(lin[1]), enc(lin[2]));
        }
        c = (c - 0.005).max(0.0);
    }
    "#808080".to_string()
}

pub struct MauRng {
    t: u32,
}

pub fn mau_rng(seed: u32) -> MauRng {
    MauRng { t: seed }
}

impl MauRng {
    pub fn next_f64(&mut self) -> f64 {
        self.t = self.t.wrapping_add(0x6d2b79f5);
        let mut r = (self.t ^ (self.t >> 15)).wrapping_mul(1 | self.t);
        r = r.wrapping_add((r ^ (r >> 7)).wrapping_mul(61 | r)) ^ r;
        ((r ^ (r >> 14)) as f64) / 4294967296.0
    }
}

pub fn mau_hue_dist(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 360.0;
    d.min(360.0 - d)
}

pub fn mau_allowed_hues() -> Vec<u32> {
    (0..360u32).filter(|h| AVOID.iter().all(|(_, x)| mau_hue_dist(*h as f64, *x) >= HUE_GAP)).collect()
}

fn hex_rgb(h: &str) -> [f64; 3] {
    let n = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0);
    [((n >> 16) & 255) as f64 / 255.0, ((n >> 8) & 255) as f64 / 255.0, (n & 255) as f64 / 255.0]
}

pub fn mau_mix(a: &str, b: &str, p: f64) -> String {
    let (x, y) = (hex_rgb(a), hex_rgb(b));
    let ch = |i: usize| js_round((x[i] * p + y[i] * (1.0 - p)) * 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", ch(0), ch(1), ch(2))
}

fn lum(h: &str) -> f64 {
    let f = |v: f64| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    let [r, g, b] = hex_rgb(h);
    0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

pub fn mau_ratio(a: &str, b: &str) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn get<'a>(t: &'a Tokens, k: &str) -> &'a str {
    t.get(k).map(String::as_str).unwrap_or("#000000")
}

pub fn mau_checks(t: &Tokens) -> Vec<Check> {
    let mut rows = Vec::new();
    let mut push = |fg: &str, bg: &str, ratio: f64, min: f64| rows.push(Check { fg: fg.into(), bg: bg.into(), ratio, min });
    for k in MAU_TEXT {
        for bg in ["canvas", "side", "surface", "raised"] {
            push(k, bg, mau_ratio(get(t, k), get(t, bg)), 4.5);
        }
    }
    for (k, p) in MAU_SOFT {
        let src = if k == "accent-ink" { get(t, "accent") } else { get(t, k) };
        push(k, &format!("{k}-soft"), mau_ratio(get(t, k), &mau_mix(src, get(t, "surface"), p)), 4.5);
    }
    push("on-accent", "accent", mau_ratio(get(t, "on-accent"), get(t, "accent")), 4.5);
    push("ink", "control", mau_ratio(get(t, "ink"), get(t, "control")), 4.5);
    for k in MAU_GLYPH {
        push(k, "surface", mau_ratio(get(t, k), get(t, "surface")), 3.0);
    }
    for k in MAU_WELL {
        push(k, "well", mau_ratio(get(t, k), get(t, "well")), 4.5);
    }
    rows
}

pub fn mau_passes(t: &Tokens) -> bool {
    mau_checks(t).iter().all(|r| r.ratio >= r.min)
}

pub struct MauResult {
    pub tokens: Tokens,
    pub hue: f64,
    pub fallback: bool,
}

pub fn mau_generate(scheme: Scheme, seed: u32) -> MauResult {
    let mut rnd = mau_rng(seed);
    let hues = mau_allowed_hues();
    let light = scheme.is_light();
    let ladder: &[(&str, f64)] = if light { &LADDER_LIGHT } else { &LADDER_DARK };
    for _ in 0..20 {
        let h = hues[(rnd.next_f64() * hues.len() as f64).floor() as usize] as f64;
        let tint = rnd.next_f64() * 0.006;
        let ac = 0.08 + rnd.next_f64() * 0.05;
        let mut t = base(scheme);
        for (k, l) in ladder {
            let is_ink = k.contains("ink") || *k == "well-dim";
            t.insert(k.to_string(), mau_oklch_to_hex(*l, if is_ink { tint * 0.6 } else { tint }, h));
        }
        let mut a_l = if light { 0.5 + rnd.next_f64() * 0.06 } else { 0.72 + rnd.next_f64() * 0.08 };
        for _ in 0..30 {
            t.insert("accent".into(), mau_oklch_to_hex(a_l, ac, h));
            t.insert("accent-ink".into(), mau_oklch_to_hex(if light { a_l - 0.05 } else { a_l + 0.06 }, ac * 0.9, h));
            t.insert("on-accent".into(), if light { "#ffffff".into() } else { mau_oklch_to_hex(0.2, 0.03, h) });
            let ink = t["accent-ink"].clone();
            t.insert("well-accent".into(), ink);
            if mau_passes(&t) {
                return MauResult { tokens: t, hue: h, fallback: false };
            }
            a_l += if light { -0.015 } else { 0.015 };
        }
    }
    MauResult { tokens: mau_blue(scheme), hue: 255.0, fallback: true }
}

pub fn mau_vars(t: &Tokens, scheme: Scheme) -> MauVars {
    let x = if scheme.is_light() { &ANSI_LIGHT } else { &ANSI_DARK };
    let g = |k: &str| get(t, k).to_string();
    let ansi = [
        x[0].to_string(),
        g("well-red"),
        g("well-green"),
        g("well-yellow"),
        g("well-blue"),
        x[1].to_string(),
        x[2].to_string(),
        x[3].to_string(),
        x[4].to_string(),
        x[5].to_string(),
        x[6].to_string(),
        x[7].to_string(),
        x[8].to_string(),
        x[9].to_string(),
        x[10].to_string(),
        x[11].to_string(),
    ];
    let pairs: [(&str, String); 43] = [
        ("canvas", g("canvas")),
        ("bg-a", "transparent".into()),
        ("bg-b", "transparent".into()),
        ("bg-c", "transparent".into()),
        ("bg-image", "none".into()),
        ("side", g("side")),
        ("surface", g("surface")),
        ("raised", g("raised")),
        ("control", g("control")),
        ("glass", g("surface")),
        ("glass-pop", g("surface")),
        ("glass-edge", g("line")),
        ("glass-blur", "none".into()),
        ("glass-pop-blur", "none".into()),
        ("material", g("surface")),
        ("material-pop", g("raised")),
        ("line", g("line")),
        ("line-strong", g("line-strong")),
        ("ink", g("ink")),
        ("ink-muted", g("ink-muted")),
        ("ink-faint", g("ink-faint")),
        ("accent", g("accent")),
        ("accent-ink", g("accent-ink")),
        ("on-accent", g("on-accent")),
        ("accent-hi", g("accent")),
        ("working", g("working")),
        ("waiting", g("waiting")),
        ("idle", g("idle")),
        ("stale", g("idle")),
        ("done", g("done")),
        ("error", g("error")),
        ("diff-add", g("diff-add")),
        ("diff-del", g("diff-del")),
        ("agent-claude", g("agent-claude")),
        ("agent-codex", g("agent-codex")),
        ("agent-shell-mark", g("agent-shell")),
        ("well", g("well")),
        ("well-clear", g("well")),
        ("well-ink", g("well-ink")),
        ("well-dim", g("well-dim")),
        ("well-selection", mau_mix(get(t, "well-accent"), get(t, "well"), 0.22)),
        ("shadow", "0 0 #0000".into()),
        ("shadow-control", "0 0 #0000".into()),
    ];
    let mut vars = MauVars::new();
    for (k, v) in pairs {
        vars.insert(format!("--ccm-{k}"), v);
    }
    vars.insert("--ccm-shadow-accent".into(), "0 0 #0000".into());
    for (i, c) in ansi.into_iter().enumerate() {
        vars.insert(format!("--ccm-ansi-{i}"), c);
    }
    vars
}

pub struct MauTheme {
    pub seed: u32,
    pub hue: f64,
    pub light_tokens: Tokens,
    pub dark_tokens: Tokens,
    pub light_css: MauVars,
    pub dark_css: MauVars,
}

impl MauTheme {
    pub fn css(&self, scheme: Scheme) -> &MauVars {
        if scheme.is_light() {
            &self.light_css
        } else {
            &self.dark_css
        }
    }
}

pub fn mau_theme(seed: u32) -> MauTheme {
    let light = mau_generate(Scheme::Light, seed);
    let dark = mau_generate(Scheme::Dark, seed);
    MauTheme {
        seed,
        hue: light.hue,
        light_css: mau_vars(&light.tokens, Scheme::Light),
        dark_css: mau_vars(&dark.tokens, Scheme::Dark),
        light_tokens: light.tokens,
        dark_tokens: dark.tokens,
    }
}
