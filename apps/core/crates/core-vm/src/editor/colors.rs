use serde::{Deserialize, Serialize};

use crate::js::js_num;
use crate::js_re::Re;

macro_rules! re {
    ($src:expr, $flags:expr) => {{
        static R: std::sync::OnceLock<Re> = std::sync::OnceLock::new();
        R.get_or_init(|| Re::new($src, $flags))
    }};
}

const ARGB_GRAMMARS: [&str; 5] = ["xml", "kotlin", "java", "dart", "groovy"];
const NO_DIGIT_HEX: [&str; 10] = ["markdown", "diff", "shellscript", "powershell", "python", "ruby", "yaml", "toml", "ini", "dockerfile"];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorFormat {
    Hex,
    Rgb,
    Flutter,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ColorMatch {
    pub from: usize,
    pub to: usize,
    pub text: String,
    pub format: ColorFormat,
    pub color: Rgba,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub fn alpha_first(grammar: Option<&str>) -> bool {
    grammar.is_some_and(|g| ARGB_GRAMMARS.contains(&g))
}

fn byte(h: &str) -> u8 {
    let full = if h.chars().count() == 1 { format!("{h}{h}") } else { h.to_string() };
    u8::from_str_radix(&full, 16).unwrap_or(0)
}

pub fn parse_hex(digits: &str, argb: bool) -> Option<Rgba> {
    let chars: Vec<char> = digits.chars().collect();
    let mut parts: Vec<String> = if chars.len() <= 4 { chars.iter().map(|c| c.to_string()).collect() } else { (0..chars.len() / 2).map(|i| chars[2 * i..2 * i + 2].iter().collect()).collect() };
    if parts.len() < 3 || parts.len() > 4 {
        return None;
    }
    let a = if parts.len() == 4 {
        let part = if argb { parts.remove(0) } else { parts.pop().unwrap_or_default() };
        f64::from(byte(&part)) / 255.0
    } else {
        1.0
    };
    Some(Rgba { r: byte(&parts[0]), g: byte(&parts[1]), b: byte(&parts[2]), a })
}

fn is_num_tok(s: &str) -> bool {
    re!(r"^(?:\d+\.?\d*|\.\d+)%?$", "").is_match(s)
}

fn parse_float(tok: &str) -> f64 {
    tok.trim_end_matches('%').parse().unwrap_or(0.0)
}

fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn channel(tok: &str) -> u8 {
    let v = parse_float(tok);
    let v = if tok.ends_with('%') { v / 100.0 * 255.0 } else { v };
    round(v.clamp(0.0, 255.0)) as u8
}

pub fn parse_rgb_args(args: &str) -> Option<Rgba> {
    let comma = re!(r"^\s*([^\s,]+)\s*,\s*([^\s,]+)\s*,\s*([^\s,]+)\s*(?:,\s*([^\s,]+)\s*)?$", "").exec(args);
    let m = match comma {
        Some(m) => m,
        None => re!(r"^\s*([^\s/]+)\s+([^\s/]+)\s+([^\s/]+)\s*(?:/\s*([^\s/]+)\s*)?$", "").exec(args)?,
    };
    let toks: Vec<&str> = (1..=3).map(|i| m[i].as_deref().unwrap_or("")).collect();
    if !toks.iter().all(|t| is_num_tok(t)) {
        return None;
    }
    let mut a = 1.0;
    if let Some(t) = m.get(4).and_then(|x| x.as_deref()) {
        if !is_num_tok(t) {
            return None;
        }
        let v = parse_float(t);
        a = (if t.ends_with('%') { v / 100.0 } else { v }).clamp(0.0, 1.0);
    }
    Some(Rgba { r: channel(toks[0]), g: channel(toks[1]), b: channel(toks[2]), a })
}

fn utf16_prefix(chars: &[char]) -> Vec<usize> {
    let mut out = Vec::with_capacity(chars.len() + 1);
    let mut n = 0;
    out.push(0);
    for c in chars {
        n += c.len_utf16();
        out.push(n);
    }
    out
}

fn is_before_blocker(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '&' | '#' | '.')
}

pub fn find_colors(text: &str, grammar: Option<&str>) -> Vec<ColorMatch> {
    let chars: Vec<char> = text.chars().collect();
    let at16 = utf16_prefix(&chars);
    let argb = alpha_first(grammar);
    let skip_digits = grammar.is_none_or(|g| NO_DIGIT_HEX.contains(&g));
    let mut out = Vec::new();
    for (at, caps) in re!(r"#([0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})(?![\w-])", "").find_all(text) {
        let whole = caps[0].clone().unwrap_or_default();
        let digits = caps[1].clone().unwrap_or_default();
        if at > 0 && is_before_blocker(chars[at - 1]) {
            continue;
        }
        if skip_digits && digits.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if let Some(color) = parse_hex(&digits, argb) {
            let len = whole.chars().count();
            out.push(ColorMatch { from: at16[at], to: at16[at + len], text: whole, format: ColorFormat::Hex, color });
        }
    }
    for (at, caps) in re!(r"\brgba?\(([^()]*)\)", "i").find_all(text) {
        let whole = caps[0].clone().unwrap_or_default();
        if let Some(color) = parse_rgb_args(caps[1].as_deref().unwrap_or("")) {
            let len = whole.chars().count();
            out.push(ColorMatch { from: at16[at], to: at16[at + len], text: whole, format: ColorFormat::Rgb, color });
        }
    }
    for (at, caps) in re!(r"\bColor\(\s*0[xX]([0-9a-fA-F]{8})\s*\)", "").find_all(text) {
        let whole = caps[0].clone().unwrap_or_default();
        if let Some(color) = parse_hex(caps[1].as_deref().unwrap_or(""), true) {
            let len = whole.chars().count();
            out.push(ColorMatch { from: at16[at], to: at16[at + len], text: whole, format: ColorFormat::Flutter, color });
        }
    }
    out.sort_by_key(|m| m.from);
    out
}

fn hex2(n: u8) -> String {
    format!("{n:02x}")
}

pub fn to_input_hex(c: &Rgba) -> String {
    format!("#{}{}{}", hex2(c.r), hex2(c.g), hex2(c.b))
}

pub fn from_input_hex(value: &str) -> Option<Rgb> {
    if !re!(r"^#[0-9a-fA-F]{6}$", "").is_match(value) {
        return None;
    }
    parse_hex(&value[1..], false).map(|c| Rgb { r: c.r, g: c.g, b: c.b })
}

pub fn css_color(c: &Rgba) -> String {
    format!("rgb({} {} {} / {})", c.r, c.g, c.b, js_num(round(c.a * 1000.0) / 1000.0))
}

fn casing(sample: &str, out: String) -> String {
    if sample.chars().any(|c| ('A'..='F').contains(&c)) {
        out.to_uppercase()
    } else {
        out
    }
}

fn at(s: &[char], i: usize) -> String {
    s[i].to_string()
}

fn replace_hex(literal: &str, rgb_hex: &str, grammar: Option<&str>) -> String {
    let digits: Vec<char> = literal.chars().skip(1).collect();
    let rgb: Vec<char> = rgb_hex.chars().collect();
    let argb = alpha_first(grammar);
    let head: String = digits.iter().collect();
    if digits.len() <= 4 {
        let fits = rgb[0] == rgb[1] && rgb[2] == rgb[3] && rgb[4] == rgb[5];
        let alpha = if digits.len() == 4 { at(&digits, if argb { 0 } else { 3 }) } else { String::new() };
        let body = if fits { format!("{}{}{}", rgb[0], rgb[2], rgb[4]) } else { rgb_hex.to_string() };
        let a = if fits { alpha } else { format!("{alpha}{alpha}") };
        let joined = if argb { format!("{a}{body}") } else { format!("{body}{a}") };
        return format!("#{}", casing(&head, joined));
    }
    let alpha: String = if digits.len() == 8 {
        if argb {
            digits[..2].iter().collect()
        } else {
            digits[6..].iter().collect()
        }
    } else {
        String::new()
    };
    let joined = if argb { format!("{alpha}{rgb_hex}") } else { format!("{rgb_hex}{alpha}") };
    format!("#{}", casing(&head, joined))
}

pub fn replace_rgb(literal: &str, rgb: &Rgb, grammar: Option<&str>) -> String {
    let rgb_hex = format!("{}{}{}", hex2(rgb.r), hex2(rgb.g), hex2(rgb.b));
    if literal.starts_with('#') {
        return replace_hex(literal, &rgb_hex, grammar);
    }
    if let Some(m) = re!(r"^(Color\(\s*0[xX])([0-9a-fA-F]{2})[0-9a-fA-F]{6}(\s*\))$", "").exec(literal) {
        let head = m[1].clone().unwrap_or_default();
        let sample: String = literal.chars().skip(head.chars().count() + 2).collect();
        return format!("{head}{}{}{}", m[2].clone().unwrap_or_default(), casing(&sample, rgb_hex), m[3].clone().unwrap_or_default());
    }
    let Some(m) = re!(r"^(rgba?\()([^()]*)(\))$", "i").exec(literal) else {
        return literal.to_string();
    };
    let values = [rgb.r, rgb.g, rgb.b];
    let args: Vec<char> = m[2].clone().unwrap_or_default().chars().collect();
    let mut out = String::new();
    let mut last = 0;
    for (k, (start, caps)) in re!(r"-?(?:\d+\.?\d*|\.\d+)%?", "").find_all(&args.iter().collect::<String>()).into_iter().enumerate() {
        let tok = caps[0].clone().unwrap_or_default();
        let len = tok.chars().count();
        out.extend(&args[last..start]);
        last = start + len;
        if k >= 3 {
            out.push_str(&tok);
        } else {
            let v = f64::from(values[k]);
            if tok.ends_with('%') {
                out.push_str(&format!("{}%", js_num(round(v / 255.0 * 1000.0) / 10.0)));
            } else {
                out.push_str(&js_num(v));
            }
        }
    }
    out.extend(&args[last..]);
    format!("{}{out}{}", m[1].clone().unwrap_or_default(), m[3].clone().unwrap_or_default())
}
