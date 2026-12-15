use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RailMode {
    Full,
    Icon,
    Overlay,
}

pub const RAIL_FULL_FROM: f64 = 1200.0;
pub const RAIL_ICON_FROM: f64 = 1024.0;
pub const RAIL_WIDE_FROM: f64 = 1440.0;
pub const RAIL_HYSTERESIS: f64 = 24.0;
pub const RAIL_ICON_W: f64 = 56.0;
pub const RAIL_OVERLAY_W: f64 = 248.0;
pub const RAIL_MIN: f64 = 224.0;
pub const RAIL_MAX: f64 = 360.0;
pub const RAIL_WIDTH_KEY: &str = "ccm.next.railWidth";

pub fn rail_mode_for(viewport: f64) -> RailMode {
    if viewport >= RAIL_FULL_FROM {
        RailMode::Full
    } else if viewport >= RAIL_ICON_FROM {
        RailMode::Icon
    } else {
        RailMode::Overlay
    }
}

pub fn next_rail_mode(prev: RailMode, viewport: f64) -> RailMode {
    if !viewport.is_finite() || viewport <= 0.0 {
        return prev;
    }
    let mut mode = prev;
    for _ in 0..2 {
        mode = match mode {
            RailMode::Overlay if viewport >= RAIL_ICON_FROM + RAIL_HYSTERESIS => RailMode::Icon,
            RailMode::Icon if viewport >= RAIL_FULL_FROM + RAIL_HYSTERESIS => RailMode::Full,
            RailMode::Full if viewport < RAIL_FULL_FROM - RAIL_HYSTERESIS => RailMode::Icon,
            RailMode::Icon if viewport < RAIL_ICON_FROM - RAIL_HYSTERESIS => RailMode::Overlay,
            _ => break,
        };
    }
    mode
}

pub fn default_rail_width(viewport: f64) -> f64 {
    if viewport >= RAIL_WIDE_FROM {
        264.0
    } else {
        248.0
    }
}

pub fn clamp_rail_width(px: f64) -> f64 {
    if !px.is_finite() {
        return RAIL_MIN;
    }
    js_round(RAIL_MAX.min(RAIL_MIN.max(px)))
}

fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub fn parse_rail_width(raw: Option<&str>) -> Option<f64> {
    let raw = raw.filter(|r| !r.is_empty())?;
    let n = js_number(raw);
    (n.is_finite() && n > 0.0).then(|| clamp_rail_width(n))
}

fn js_number(raw: &str) -> f64 {
    let t = crate::js::js_trim(raw);
    if t.is_empty() {
        return 0.0;
    }
    let lower = t.to_ascii_lowercase();
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            return u64::from_str_radix(rest, radix).map_or(f64::NAN, |v| v as f64);
        }
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let ok = t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if ok {
        t.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

pub fn rail_width(mode: RailMode, viewport: f64, custom: Option<f64>) -> f64 {
    match mode {
        RailMode::Icon => RAIL_ICON_W,
        RailMode::Overlay => RAIL_OVERLAY_W,
        RailMode::Full => custom.map_or_else(|| default_rail_width(viewport), clamp_rail_width),
    }
}

pub fn stored_rail_width(px: Option<f64>) -> Option<String> {
    px.map(|p| {
        let v = clamp_rail_width(p);
        if v.fract() == 0.0 {
            format!("{}", v as i64)
        } else {
            format!("{v}")
        }
    })
}
