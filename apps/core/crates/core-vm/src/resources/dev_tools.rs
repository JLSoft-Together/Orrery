use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::js::{js_space, js_trim};

pub const DEV_TOOLS: [&str; 6] = ["jwt", "base64", "url", "time", "count", "uuid"];
pub const UUID_MAX: usize = 100;
const MS_THRESHOLD: f64 = 1e11;
const MAX_DATE_MS: f64 = 8.64e15;
const STD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(text: &str, url_safe: bool) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(STD[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    if url_safe {
        out.replace('+', "-").replace('/', "_").trim_end_matches('=').to_string()
    } else {
        out
    }
}

pub fn base64_bytes(input: &str) -> Option<Vec<u8>> {
    let clean: String = input.chars().filter(|c| !js_space(*c)).map(|c| if c == '-' { '+' } else if c == '_' { '/' } else { c }).collect();
    let bare = clean.trim_end_matches('=');
    let pad = clean.len() - bare.len();
    if pad > 2 || !bare.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/') || bare.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(bare.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for b in bare.bytes() {
        let v = STD.iter().position(|c| *c == b)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

pub fn base64_decode(input: &str) -> Option<String> {
    let bytes = base64_bytes(input)?;
    let text = String::from_utf8(bytes).ok()?;
    Some(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}

pub fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn url_decode(text: &str, plus_as_space: bool) -> Option<String> {
    let src = if plus_as_space { text.replace('+', " ") } else { text.to_string() };
    let b = src.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = src.get(i + 1..i + 3)?;
            if !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                return None;
            }
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[derive(Debug, Clone, PartialEq)]
pub struct JwtTime {
    pub claim: &'static str,
    pub seconds: f64,
    pub ms: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JwtDecoded {
    Ok { header: Map<String, Value>, payload: Value, signature: String, times: Vec<JwtTime>, expired: Option<bool>, not_yet_valid: bool },
    Err(&'static str),
}

impl Serialize for JwtDecoded {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            JwtDecoded::Err(e) => json!({ "ok": false, "error": e }).serialize(s),
            JwtDecoded::Ok { header, payload, signature, times, expired, not_yet_valid } => {
                let times: Vec<Value> = times.iter().map(|t| json!({ "claim": t.claim, "seconds": t.seconds, "ms": t.ms })).collect();
                json!({ "ok": true, "header": header, "payload": payload, "signature": signature, "times": times, "expired": expired, "notYetValid": not_yet_valid }).serialize(s)
            }
        }
    }
}

fn part_json(part: &str) -> Result<Value, &'static str> {
    let text = base64_decode(part).ok_or("base64")?;
    serde_json::from_str(&text).map_err(|_| "json")
}

fn strip_bearer(token: &str) -> &str {
    let b = token.as_bytes();
    if b.len() > 6 && token.is_char_boundary(6) && token[..6].eq_ignore_ascii_case("bearer") {
        let rest = &token[6..];
        let trimmed = rest.trim_start_matches(js_space);
        if trimmed.len() < rest.len() {
            return trimmed;
        }
    }
    token
}

pub fn decode_jwt(input: &str, now_ms: f64) -> JwtDecoded {
    let token = strip_bearer(js_trim(input));
    if token.is_empty() {
        return JwtDecoded::Err("empty");
    }
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 || parts[0].is_empty() || parts[1].is_empty() {
        return JwtDecoded::Err("parts");
    }
    let header = part_json(parts[0]);
    let payload = part_json(parts[1]);
    let (header, payload) = match (header, payload) {
        (Err(e), _) | (_, Err(e)) => return JwtDecoded::Err(e),
        (Ok(h), Ok(p)) => (h, p),
    };
    let Value::Object(header) = header else { return JwtDecoded::Err("json") };
    let mut times = Vec::new();
    if let Value::Object(claims) = &payload {
        for claim in ["exp", "iat", "nbf"] {
            if let Some(v) = claims.get(claim).and_then(Value::as_f64) {
                times.push(JwtTime { claim, seconds: v, ms: v * 1000.0 });
            }
        }
    }
    let exp = times.iter().find(|t| t.claim == "exp");
    let nbf = times.iter().find(|t| t.claim == "nbf");
    JwtDecoded::Ok {
        header,
        expired: exp.map(|t| t.ms <= now_ms),
        not_yet_valid: nbf.is_some_and(|t| t.ms > now_ms),
        payload,
        signature: parts[2].to_string(),
        times,
    }
}

pub fn pretty_json(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StampUnit {
    S,
    Ms,
    Date,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Stamp {
    pub ms: f64,
    pub unit: StampUnit,
}

fn is_plain_number(s: &str) -> bool {
    let body = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (int, frac) = match body.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (body, None),
    };
    !int.is_empty() && int.bytes().all(|b| b.is_ascii_digit()) && frac.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
}

pub fn parse_stamp(input: &str, offset_min_at: &dyn Fn(i64) -> i32) -> Option<Stamp> {
    let s = js_trim(input);
    if s.is_empty() {
        return None;
    }
    if is_plain_number(s) {
        let n: f64 = s.parse().ok()?;
        if !n.is_finite() {
            return None;
        }
        let unit = if n.abs() >= MS_THRESHOLD { StampUnit::Ms } else { StampUnit::S };
        let ms = if unit == StampUnit::Ms { n } else { n * 1000.0 };
        return (ms.abs() <= MAX_DATE_MS).then_some(Stamp { ms, unit });
    }
    let ms = parse_iso(s, offset_min_at)?;
    Some(Stamp { ms, unit: StampUnit::Date })
}

fn digits(b: &[u8], from: usize, n: usize) -> Option<i64> {
    let sl = b.get(from..from + n)?;
    sl.iter().all(u8::is_ascii_digit).then(|| sl.iter().fold(0i64, |a, d| a * 10 + i64::from(d - b'0')))
}

fn civil_days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

fn month_len(y: i64, m: i64) -> i64 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn parse_iso(s: &str, offset_min_at: &dyn Fn(i64) -> i32) -> Option<f64> {
    let b = s.as_bytes();
    let y = digits(b, 0, 4)?;
    let mut i = 4;
    let (mut m, mut d) = (1, 1);
    if b.get(i) == Some(&b'-') {
        m = digits(b, i + 1, 2)?;
        i += 3;
        if b.get(i) == Some(&b'-') {
            d = digits(b, i + 1, 2)?;
            i += 3;
        }
    }
    if !(1..=12).contains(&m) || d < 1 || d > month_len(y, m) {
        return None;
    }
    let day_ms = civil_days(y, m, d) as f64 * 86_400_000.0;
    if i == b.len() {
        return Some(day_ms).filter(|v| v.abs() <= MAX_DATE_MS);
    }
    if !matches!(b.get(i), Some(b'T' | b't' | b' ')) {
        return None;
    }
    let hh = digits(b, i + 1, 2)?;
    if b.get(i + 3) != Some(&b':') {
        return None;
    }
    let mm = digits(b, i + 4, 2)?;
    i += 6;
    let (mut ss, mut frac_ms) = (0, 0.0);
    if b.get(i) == Some(&b':') {
        ss = digits(b, i + 1, 2)?;
        i += 3;
        if b.get(i) == Some(&b'.') {
            let start = i + 1;
            let mut j = start;
            while b.get(j).is_some_and(u8::is_ascii_digit) {
                j += 1;
            }
            if j == start {
                return None;
            }
            let padded = format!("{:0<3}", &s[start..j]);
            frac_ms = padded[..3].parse::<f64>().ok()?;
            i = j;
        }
    }
    if hh > 24 || mm > 59 || ss > 59 || (hh == 24 && (mm > 0 || ss > 0 || frac_ms > 0.0)) {
        return None;
    }
    let clock = (hh * 3600 + mm * 60 + ss) as f64 * 1000.0 + frac_ms;
    let offset = match b.get(i) {
        None => None,
        Some(b'Z' | b'z') if i + 1 == b.len() => Some(0),
        Some(sign @ (b'+' | b'-')) => {
            let oh = digits(b, i + 1, 2)?;
            let (om, end) = if b.get(i + 3) == Some(&b':') { (digits(b, i + 4, 2)?, i + 6) } else { (digits(b, i + 3, 2)?, i + 5) };
            if end != b.len() || oh > 23 || om > 59 {
                return None;
            }
            let v = (oh * 60 + om) as i32;
            Some(if *sign == b'-' { -v } else { v })
        }
        _ => return None,
    };
    let local = day_ms + clock;
    let ms = match offset {
        Some(o) => local - f64::from(o) * 60_000.0,
        None => {
            let first = local - f64::from(offset_min_at(local as i64)) * 60_000.0;
            local - f64::from(offset_min_at(first as i64)) * 60_000.0
        }
    };
    (ms.abs() <= MAX_DATE_MS).then_some(ms)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StampViews {
    pub seconds: String,
    pub millis: String,
    pub iso: String,
}

pub fn stamp_views(ms: f64) -> StampViews {
    StampViews { seconds: format_int((ms / 1000.0).floor()), millis: format_int(ms.trunc()), iso: iso_string(ms) }
}

fn format_int(x: f64) -> String {
    format!("{}", x as i64)
}

fn iso_string(ms: f64) -> String {
    let total = ms as i64;
    let days = total.div_euclid(86_400_000);
    let rem = total.rem_euclid(86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rem / 3_600_000, rem / 60_000 % 60, rem / 1000 % 60, rem % 1000)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextCounts {
    pub chars: usize,
    pub code_points: usize,
    pub bytes: usize,
    pub lines: usize,
    pub words: usize,
}

pub fn count_text(text: &str) -> TextCounts {
    let lines = if text.is_empty() {
        0
    } else {
        let b = text.as_bytes();
        let mut n = 1;
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'\r' {
                n += 1;
                if b.get(i + 1) == Some(&b'\n') {
                    i += 1;
                }
            } else if b[i] == b'\n' {
                n += 1;
            }
            i += 1;
        }
        n
    };
    TextCounts {
        chars: text.encode_utf16().count(),
        code_points: text.chars().count(),
        bytes: text.len(),
        lines,
        words: text.split(js_space).filter(|w| !w.is_empty()).count(),
    }
}

pub fn uuid_count(n: f64) -> usize {
    let n = if n.is_finite() { n.floor() } else { 1.0 };
    n.clamp(1.0, UUID_MAX as f64) as usize
}
