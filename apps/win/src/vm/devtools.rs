use jiff::tz::TimeZone;
use jiff::{Timestamp, civil};
use serde_json::Value;

pub const UUID_MAX: usize = 100;
const MS_THRESHOLD: f64 = 1e11;
const MS_LIMIT: f64 = 8.64e15;
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Jwt,
    Base64,
    Url,
    Time,
    Count,
    Uuid,
}

impl Tool {
    pub const ALL: [Tool; 6] = [Tool::Jwt, Tool::Base64, Tool::Url, Tool::Time, Tool::Count, Tool::Uuid];

    pub fn id(self) -> &'static str {
        ["jwt", "base64", "url", "time", "count", "uuid"][self as usize]
    }
}

pub fn base64_encode(text: &str, url_safe: bool) -> String {
    let mut out = String::with_capacity(text.len() * 4 / 3 + 4);
    for chunk in text.as_bytes().chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(B64[((n >> (18 - 6 * i)) & 63) as usize]));
            } else if !url_safe {
                out.push('=');
            }
        }
    }
    if url_safe { out.replace('+', "-").replace('/', "_") } else { out }
}

pub fn base64_bytes(input: &str) -> Option<Vec<u8>> {
    let clean = input.split_whitespace().collect::<String>().replace('-', "+").replace('_', "/");
    let bare = clean.trim_end_matches('=');
    if clean.len() - bare.len() > 2 || !bare.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/') || bare.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(bare.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for b in bare.bytes() {
        acc = (acc << 6) | B64.iter().position(|x| *x == b)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

pub fn base64_decode(input: &str) -> Option<String> {
    String::from_utf8(base64_bytes(input)?).ok()
}

pub fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn url_decode(text: &str, plus_as_space: bool) -> Option<String> {
    let src = text.as_bytes();
    let (mut out, mut i) = (Vec::with_capacity(src.len()), 0);
    while i < src.len() {
        let (byte, step) = match src[i] {
            b'%' => {
                let hex = std::str::from_utf8(src.get(i + 1..i + 3)?).ok()?;
                (u8::from_str_radix(hex, 16).ok().filter(|_| hex.bytes().all(|b| b.is_ascii_hexdigit()))?, 3)
            }
            b'+' if plus_as_space => (b' ', 1),
            b => (b, 1),
        };
        out.push(byte);
        i += step;
    }
    String::from_utf8(out).ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JwtError {
    Empty,
    Parts,
    Base64,
    Json,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JwtTime {
    pub claim: &'static str,
    pub seconds: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Jwt {
    pub header: Value,
    pub payload: Value,
    pub header_pretty: String,
    pub payload_pretty: String,
    pub signature: String,
    pub times: Vec<JwtTime>,
    pub expired: Option<bool>,
    pub not_yet_valid: bool,
}

fn part_json(part: &str) -> Result<Value, JwtError> {
    let text = base64_decode(part).ok_or(JwtError::Base64)?;
    serde_json::from_str(&text).map_err(|_| JwtError::Json)
}

pub fn pretty_json(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

pub fn decode_jwt(input: &str, now_secs: i64) -> Result<Jwt, JwtError> {
    let trimmed = input.trim();
    let token = match trimmed.get(..6) {
        Some(p) if p.eq_ignore_ascii_case("bearer") && trimmed[6..].starts_with(char::is_whitespace) => trimmed[6..].trim_start(),
        _ => trimmed,
    };
    if token.is_empty() {
        return Err(JwtError::Empty);
    }
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(JwtError::Parts);
    }
    let header = part_json(parts[0])?;
    let payload = part_json(parts[1])?;
    if !header.is_object() {
        return Err(JwtError::Json);
    }
    let times: Vec<JwtTime> = ["exp", "iat", "nbf"].into_iter().filter_map(|claim| Some(JwtTime { claim, seconds: payload.get(claim)?.as_f64()? })).collect();
    let now = now_secs as f64;
    let claim = |name: &str| times.iter().find(|t| t.claim == name).map(|t| t.seconds);
    Ok(Jwt {
        header_pretty: pretty_json(&header),
        payload_pretty: pretty_json(&payload),
        header,
        payload,
        signature: parts[2].to_owned(),
        expired: claim("exp").map(|s| s <= now),
        not_yet_valid: claim("nbf").is_some_and(|s| s > now),
        times,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StampUnit {
    Seconds,
    Millis,
    Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub ms: i64,
    pub unit: StampUnit,
}

pub fn parse_stamp(input: &str, tz: &TimeZone) -> Option<Stamp> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let numeric = s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'+'));
    if let (true, Ok(n)) = (numeric, s.parse::<f64>()) {
        let unit = if n.abs() >= MS_THRESHOLD { StampUnit::Millis } else { StampUnit::Seconds };
        let ms = if unit == StampUnit::Millis { n } else { n * 1000.0 };
        return (ms.abs() <= MS_LIMIT).then_some(Stamp { ms: ms.round() as i64, unit });
    }
    let ts = s.parse::<Timestamp>().ok();
    let ts = ts.or_else(|| s.parse::<civil::Date>().ok().filter(|_| !s.contains(':'))?.to_zoned(TimeZone::UTC).ok().map(|z| z.timestamp()));
    let ts = ts.or_else(|| s.parse::<civil::DateTime>().ok()?.to_zoned(tz.clone()).ok().map(|z| z.timestamp()))?;
    Some(Stamp { ms: ts.as_millisecond(), unit: StampUnit::Date })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StampViews {
    pub seconds: String,
    pub millis: String,
    pub iso: String,
    pub utc: String,
    pub local: String,
}

pub fn stamp_views(ms: i64, tz: &TimeZone) -> Option<StampViews> {
    let ts = Timestamp::from_millisecond(ms).ok()?;
    let utc = ts.to_zoned(TimeZone::UTC);
    let local = ts.to_zoned(tz.clone());
    let zone = tz.iana_name().map(|n| format!(" ({n})")).unwrap_or_default();
    Some(StampViews {
        seconds: ms.div_euclid(1000).to_string(),
        millis: ms.to_string(),
        iso: format!("{}.{:03}Z", utc.strftime("%Y-%m-%dT%H:%M:%S"), ms.rem_euclid(1000)),
        utc: utc.strftime("%Y-%m-%d %H:%M:%S UTC").to_string(),
        local: format!("{}{zone}", local.strftime("%Y-%m-%d %H:%M:%S %:z")),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextCounts {
    pub chars: usize,
    pub words: usize,
    pub lines: usize,
    pub bytes: usize,
}

pub fn count_text(text: &str) -> TextCounts {
    let lines = if text.is_empty() { 0 } else { text.replace("\r\n", "\n").matches(['\n', '\r']).count() + 1 };
    TextCounts { chars: text.chars().count(), words: text.split_whitespace().count(), lines, bytes: text.len() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UuidKind {
    V4,
    V7,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Rng((z ^ (z >> 31)) | 1)
    }

    pub fn from_entropy() -> Self {
        use std::hash::{BuildHasher, Hasher};
        let hashed = std::collections::hash_map::RandomState::new().build_hasher().finish();
        Rng::new(hashed ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_nanos() as u64).rotate_left(32)))
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

fn random_bytes(rng: &mut Rng) -> [u8; 16] {
    let (a, b) = (rng.next_u64().to_le_bytes(), rng.next_u64().to_le_bytes());
    std::array::from_fn(|i| if i < 8 { a[i] } else { b[i - 8] })
}

fn format_uuid(mut b: [u8; 16], version: u8) -> String {
    b[6] = (b[6] & 0x0f) | version;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

pub fn uuid_v4(rng: &mut Rng) -> String {
    format_uuid(random_bytes(rng), 0x40)
}

pub fn uuid_v7(rng: &mut Rng, unix_ms: u64) -> String {
    let mut b = random_bytes(rng);
    b[..6].copy_from_slice(&unix_ms.to_be_bytes()[2..]);
    format_uuid(b, 0x70)
}

pub fn uuids(n: i64, kind: UuidKind, rng: &mut Rng, unix_ms: u64) -> Vec<String> {
    let count = n.clamp(1, UUID_MAX as i64) as usize;
    (0..count).map(|_| if kind == UuidKind::V4 { uuid_v4(rng) } else { uuid_v7(rng, unix_ms) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn jwt(h: &Value, p: &Value, sig: &str) -> String {
        format!("{}.{}.{sig}", base64_encode(&h.to_string(), true), base64_encode(&p.to_string(), true))
    }

    #[test]
    fn base64_codec() {
        for s in ["", "a", "hello world", "Tiếng Việt có dấu", "😀 emoji 𝄞", "ab\u{0}c"] {
            assert_eq!(base64_decode(&base64_encode(s, false)).as_deref(), Some(s));
            assert_eq!(base64_decode(&base64_encode(s, true)).as_deref(), Some(s));
        }
        let enc = [("foobar", "Zm9vYmFy"), ("fo", "Zm8="), ("é", "w6k="), (">>>???", "Pj4+Pz8/")];
        assert!(enc.iter().all(|(a, b)| base64_encode(a, false) == *b));
        assert_eq!((base64_encode(">>>???", true), base64_encode("fo", true)), ("Pj4-Pz8_".into(), "Zm8".into()));
        for ok in ["Pj4-Pz8_", "Pj4+Pz8/"] {
            assert_eq!(base64_decode(ok).as_deref(), Some(">>>???"));
        }
        assert_eq!((base64_decode("Zm8").as_deref(), base64_decode(" Zm9v\nYmFy ").as_deref()), (Some("fo"), Some("foobar")));
        assert!(["a$b", "Zm9vY", "Zm=9v", "/w=="].iter().all(|bad| base64_decode(bad).is_none()));
        assert_eq!(base64_bytes("/w=="), Some(vec![255]));
        let big = "x".repeat(200_000);
        assert_eq!(base64_decode(&base64_encode(&big, false)), Some(big));
    }

    #[test]
    fn url_codec() {
        assert_eq!(Tool::ALL.map(Tool::id), ["jwt", "base64", "url", "time", "count", "uuid"]);
        assert_eq!(url_encode("a b&c=d/é?"), "a%20b%26c%3Dd%2F%C3%A9%3F");
        assert_eq!(url_encode("-_.!~*'()"), "-_.!~*'()");
        assert_eq!(url_decode("a%20b%26c%3Dd%2F%C3%A9%3F", false).as_deref(), Some("a b&c=d/é?"));
        assert_eq!((url_decode("a+b", false).as_deref(), url_decode("a+b", true).as_deref()), (Some("a+b"), Some("a b")));
        assert!(["%E0%A4%A", "%", "%+1", "%FF"].iter().all(|bad| url_decode(bad, false).is_none()));
    }

    #[test]
    fn jwt_decodes_and_flags() {
        let h = json!({"alg": "HS256"});
        let full = jwt(&h, &json!({"name": "Đoàn", "iat": 1_700_000_000, "exp": 1_900_000_000, "nbf": 1_700_000_000}), "c2ln");
        let j = decode_jwt(&full, 1_800_000_000).unwrap();
        assert_eq!((j.header["alg"].as_str(), j.payload["name"].as_str(), j.signature.as_str()), (Some("HS256"), Some("Đoàn"), "c2ln"));
        assert_eq!(j.times.iter().map(|x| x.claim).collect::<Vec<_>>(), ["exp", "iat", "nbf"]);
        assert_eq!((j.expired, j.not_yet_valid), (Some(false), false));
        assert!(j.header_pretty.contains("\n  \"alg\""));
        let at = |p: Value| decode_jwt(&jwt(&h, &p, "x"), 1_800_000_000).unwrap();
        assert_eq!((at(json!({"exp": 1_700_000_000})).expired, at(json!({"exp": 1_800_000_000})).expired), (Some(true), Some(true)));
        let f = at(json!({"nbf": 1_900_000_000}));
        assert_eq!((f.not_yet_valid, f.expired), (true, None));
        assert!(at(json!({"exp": "1900000000"})).times.is_empty());
        assert_eq!(at(json!([1, 2])).payload, json!([1, 2]));
        assert_eq!(decode_jwt(&format!("  Bearer {}\n", jwt(&h, &json!({"a": 1}), "")), 0).unwrap().payload["a"], 1);
    }

    #[test]
    fn jwt_errors() {
        let enc = |v: Value| base64_encode(&v.to_string(), true);
        let cases = [("   ", JwtError::Empty), ("a.b", JwtError::Parts), ("a.b.c.d", JwtError::Parts), (".b.c", JwtError::Parts), ("a$.b.c", JwtError::Base64)];
        assert!(cases.iter().all(|(t, e)| decode_jwt(t, 0) == Err(*e)));
        assert_eq!(decode_jwt(&format!("{}.{}.x", base64_encode("not json", true), enc(json!({}))), 0), Err(JwtError::Json));
        assert_eq!(decode_jwt(&format!("{}.{}.x", enc(json!([1])), enc(json!({}))), 0), Err(JwtError::Json));
        assert_eq!(pretty_json(&json!({"a": [1]})), "{\n  \"a\": [\n    1\n  ]\n}");
    }

    #[test]
    fn stamps_and_views() {
        let vn = TimeZone::get("Asia/Ho_Chi_Minh").unwrap();
        let s = |x: &str| parse_stamp(x, &vn);
        assert_eq!(s("1700000000"), Some(Stamp { ms: 1_700_000_000_000, unit: StampUnit::Seconds }));
        assert_eq!(s("1700000000123"), Some(Stamp { ms: 1_700_000_000_123, unit: StampUnit::Millis }));
        assert_eq!((s(" 0 ").map(|x| x.ms), s("-86400").map(|x| x.ms), s("1700000000.5").map(|x| x.ms)), (Some(0), Some(-86_400_000), Some(1_700_000_000_500)));
        assert_eq!(s("2023-11-14T22:13:20Z"), Some(Stamp { ms: 1_700_000_000_000, unit: StampUnit::Date }));
        assert_eq!(s("2023-11-14T22:13:20.000+07:00").map(|x| x.ms), Some(1_700_000_000_000 - 7 * 3_600_000));
        assert_eq!((s("2023-11-15 05:13:20").map(|x| x.ms), s("2023-11-14").map(|x| x.ms)), (Some(1_700_000_000_000), Some(1_699_920_000_000)));
        assert_eq!((s(""), s("soon"), s("99999999999999999999")), (None, None, None));
        let v = stamp_views(1_700_000_000_123, &vn).unwrap();
        assert_eq!((v.seconds.as_str(), v.millis.as_str(), v.iso.as_str()), ("1700000000", "1700000000123", "2023-11-14T22:13:20.123Z"));
        assert_eq!((v.utc.as_str(), v.local.as_str()), ("2023-11-14 22:13:20 UTC", "2023-11-15 05:13:20 +07:00 (Asia/Ho_Chi_Minh)"));
        assert_eq!(stamp_views(-1, &TimeZone::UTC).unwrap().seconds, "-1");
    }

    #[test]
    fn counts() {
        let c = |t: &str| count_text(t);
        assert_eq!(c(""), TextCounts { chars: 0, words: 0, lines: 0, bytes: 0 });
        assert_eq!(c("😀"), TextCounts { chars: 1, words: 1, lines: 1, bytes: 4 });
        assert_eq!(c("Việt"), TextCounts { chars: 4, words: 1, lines: 1, bytes: 6 });
        assert_eq!(c("a\nb\r\nc\rd"), TextCounts { chars: 8, words: 4, lines: 4, bytes: 8 });
        assert_eq!((c("one  two\tthree\n").words, c("one  two\tthree\n").lines, c("   ").words), (3, 2, 0));
    }

    #[test]
    fn uuid_shapes_and_clamp() {
        let mut rng = Rng::new(7);
        let list = uuids(5, UuidKind::V4, &mut rng, 0);
        for u in &list {
            let b: Vec<char> = u.chars().collect();
            assert_eq!((u.len(), b[14], "89ab".contains(b[19])), (36, '4', true));
        }
        assert_eq!(list.iter().collect::<std::collections::HashSet<_>>().len(), 5);
        assert_eq!((uuids(0, UuidKind::V4, &mut rng, 0).len(), uuids(-3, UuidKind::V4, &mut rng, 0).len()), (1, 1));
        assert_eq!(uuids(10_000, UuidKind::V7, &mut rng, 0).len(), UUID_MAX);
        assert_eq!(uuids(3, UuidKind::V4, &mut Rng::new(1), 0), uuids(3, UuidKind::V4, &mut Rng::new(1), 0));
        let v7 = uuid_v7(&mut rng, 0x0123_4567_89AB);
        assert!(v7.starts_with("01234567-89ab-7") && "89ab".contains(v7.chars().nth(19).unwrap()));
        assert_ne!(Rng::from_entropy(), Rng::from_entropy());
    }
}
