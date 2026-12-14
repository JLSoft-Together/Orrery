pub type Rgb = [f64; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub h: f64,
    pub s: f64,
    pub v: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub rgb: Rgb,
    pub a: f64,
}

pub const WHITE: Rgb = [1.0, 1.0, 1.0];
pub const BLACK: Rgb = [0.0, 0.0, 0.0];
const MARGIN: f64 = 0.03;

pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.max(lo).min(hi)
}

pub fn wrap_hue(h: f64) -> f64 {
    ((h % 360.0) + 360.0) % 360.0
}

pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub fn fixed3(x: f64) -> f64 {
    format!("{:.3}", x).parse().unwrap_or(x)
}

pub fn fmt_number(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        x.to_string()
    }
}

pub fn parse_hex(value: &str) -> Option<String> {
    let t = value.trim();
    let raw = t.strip_prefix('#').unwrap_or(t);
    if !(raw.len() == 3 || raw.len() == 6) || !raw.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let raw = raw.to_ascii_lowercase();
    if raw.len() == 3 {
        let mut s = String::from("#");
        for c in raw.chars() {
            s.push(c);
            s.push(c);
        }
        Some(s)
    } else {
        Some(format!("#{raw}"))
    }
}

pub fn hex_to_rgb(hex: &str) -> Rgb {
    let h = parse_hex(hex).unwrap_or_else(|| "#000000".to_string());
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64 / 255.0;
    [c(1), c(3), c(5)]
}

pub fn rgb_to_hex(rgb: Rgb) -> String {
    let b = |x: f64| js_round(clamp(x, 0.0, 1.0) * 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", b(rgb[0]), b(rgb[1]), b(rgb[2]))
}

pub fn parse_color(s: &str) -> Option<Rgba> {
    let t = s.trim();
    if t == "transparent" {
        return Some(Rgba { rgb: BLACK, a: 0.0 });
    }
    if let Some(raw) = t.strip_prefix('#') {
        if !raw.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        return match raw.len() {
            3 | 6 => parse_hex(t).map(|h| Rgba { rgb: hex_to_rgb(&h), a: 1.0 }),
            8 => {
                let a = u8::from_str_radix(&raw[6..8], 16).ok()? as f64 / 255.0;
                Some(Rgba { rgb: hex_to_rgb(&format!("#{}", &raw[..6])), a })
            }
            _ => None,
        };
    }
    let inner = t.strip_prefix("rgb(").or_else(|| t.strip_prefix("rgba("))?.strip_suffix(')')?;
    let nums: Vec<f64> = inner
        .split(|c: char| c.is_whitespace() || c == ',' || c == '/')
        .filter(|p| !p.is_empty())
        .map(|p| p.parse::<f64>())
        .collect::<Result<_, _>>()
        .ok()?;
    if nums.len() != 3 && nums.len() != 4 {
        return None;
    }
    Some(Rgba { rgb: [nums[0] / 255.0, nums[1] / 255.0, nums[2] / 255.0], a: nums.get(3).copied().unwrap_or(1.0) })
}

pub fn rgba_to_hex(c: Rgba) -> String {
    let a = js_round(clamp(c.a, 0.0, 1.0) * 255.0) as u8;
    if a == 255 {
        rgb_to_hex(c.rgb)
    } else {
        format!("{}{:02x}", rgb_to_hex(c.rgb), a)
    }
}

pub fn with_alpha(hex: &str, alpha: f64) -> String {
    let c = parse_color(hex).unwrap_or(Rgba { rgb: BLACK, a: 1.0 });
    rgba_to_hex(Rgba { rgb: c.rgb, a: alpha })
}

pub fn to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn from_linear(c: f64) -> f64 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn rgb_to_oklch(rgb: Rgb) -> Oklch {
    let (r, g, b) = (to_linear(rgb[0]), to_linear(rgb[1]), to_linear(rgb[2]));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let big_l = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
    let a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
    let bb = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
    let c = (a * a + bb * bb).sqrt();
    let tiny = c < 1e-4;
    Oklch { l: big_l, c: if tiny { 0.0 } else { c }, h: if tiny { 0.0 } else { wrap_hue(bb.atan2(a).to_degrees()) } }
}

pub fn oklch_to_linear(o: Oklch) -> Rgb {
    let hr = o.h.to_radians();
    let a = o.c * hr.cos();
    let b = o.c * hr.sin();
    let l = (o.l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (o.l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (o.l - 0.0894841775 * a - 1.291485548 * b).powi(3);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ]
}

pub fn in_gamut(o: Oklch) -> bool {
    oklch_to_linear(o).iter().all(|x| *x >= -1e-4 && *x <= 1.0 + 1e-4)
}

pub fn to_gamut(o: Oklch) -> Oklch {
    let base = Oklch { l: clamp(o.l, 0.0, 1.0), c: o.c.max(0.0), h: wrap_hue(o.h) };
    if in_gamut(base) {
        return base;
    }
    let (mut lo, mut hi) = (0.0, base.c);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if in_gamut(Oklch { c: mid, ..base }) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Oklch { c: lo, ..base }
}

pub fn oklch_to_rgb(o: Oklch) -> Rgb {
    let lin = oklch_to_linear(to_gamut(o));
    let f = |x: f64| js_round(clamp(from_linear(clamp(x, 0.0, 1.0)), 0.0, 1.0) * 255.0) / 255.0;
    [f(lin[0]), f(lin[1]), f(lin[2])]
}

pub fn oklch_to_hex(o: Oklch) -> String {
    rgb_to_hex(oklch_to_rgb(o))
}

pub fn hex_to_oklch(hex: &str) -> Oklch {
    rgb_to_oklch(hex_to_rgb(hex))
}

pub fn luminance(rgb: Rgb) -> f64 {
    0.2126 * to_linear(rgb[0]) + 0.7152 * to_linear(rgb[1]) + 0.0722 * to_linear(rgb[2])
}

pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn over(fg: Rgb, alpha: f64, bg: Rgb) -> Rgb {
    [fg[0] * alpha + bg[0] * (1.0 - alpha), fg[1] * alpha + bg[1] * (1.0 - alpha), fg[2] * alpha + bg[2] * (1.0 - alpha)]
}

fn min_contrast(fg: Rgb, grounds: &[Rgb]) -> f64 {
    grounds.iter().map(|g| contrast(fg, *g)).fold(f64::INFINITY, f64::min)
}

pub fn fit_contrast(color: Oklch, grounds: &[Rgb], min: f64, darker: bool) -> Oklch {
    let at = |l: f64| to_gamut(Oklch { l, ..color });
    let ok = |l: f64| min_contrast(oklch_to_rgb(at(l)), grounds) >= min + MARGIN;
    let start = to_gamut(color);
    if ok(start.l) {
        return start;
    }
    let edge = if darker { 0.0 } else { 1.0 };
    if !ok(edge) {
        return at(edge);
    }
    let (mut good, mut bad) = (edge, start.l);
    for _ in 0..30 {
        let mid = (good + bad) / 2.0;
        if ok(mid) {
            good = mid;
        } else {
            bad = mid;
        }
    }
    at(good)
}

pub fn hex_to_hsv(hex: &str) -> Hsv {
    let [r, g, b] = hex_to_rgb(hex);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let mut h = 0.0;
    if d > 0.0 {
        h = if max == r {
            60.0 * (((g - b) / d) % 6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
    }
    Hsv { h: wrap_hue(h), s: if max == 0.0 { 0.0 } else { d / max }, v: max }
}

pub fn hsv_to_hex(hsv: Hsv) -> String {
    let h = wrap_hue(hsv.h);
    let s = clamp(hsv.s, 0.0, 1.0);
    let v = clamp(hsv.v, 0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    rgb_to_hex([r + m, g + m, b + m])
}
