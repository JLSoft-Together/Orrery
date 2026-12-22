use crate::time::parse_iso;
use serde_json::Value;

pub fn uuid(b: &[u8]) -> bool {
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}

pub fn file_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() == 41 && b[36..].eq_ignore_ascii_case(b".json") && uuid(&b[..36])
}

pub fn date(v: Option<&Value>) -> Option<String> {
    let s = v?.as_str()?;
    parse_iso(s).map(|_| s.to_owned())
}

pub fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite())
}

pub fn pct(v: Option<&Value>) -> Option<f64> {
    num(v).filter(|n| (0.0..=100.0).contains(n))
}
