#![allow(dead_code)]

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

pub type Outcome = Option<Result<Value, String>>;

#[derive(Debug, Clone)]
pub struct Env {
    pub tz: String,
    pub now_ms: i64,
    pub locale: String,
}

impl Env {
    pub fn from_case(case: &Value) -> Env {
        let env = case.get("env").cloned().unwrap_or(Value::Null);
        let s = |k: &str| env.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Env { tz: s("tz"), now_ms: parse_iso_ms(&s("now")).unwrap_or(0), locale: s("locale") }
    }

    pub fn offset_min(&self, utc_ms: i64) -> i32 {
        tz_offset_min(&self.tz, utc_ms)
    }
}

pub fn arg<T: DeserializeOwned>(args: &[Value], i: usize) -> Result<T, String> {
    let v = args.get(i).cloned().unwrap_or(Value::Null);
    serde_json::from_value(v).map_err(|e| format!("arg {i}: {e}"))
}

pub fn out<T: Serialize>(t: T) -> Outcome {
    Some(serde_json::to_value(t).map_err(|e| e.to_string()))
}

pub fn num(x: f64) -> Value {
    if x.is_finite() {
        json!(x)
    } else if x.is_nan() {
        json!({ "$num": "NaN" })
    } else if x > 0.0 {
        json!({ "$num": "Infinity" })
    } else {
        json!({ "$num": "-Infinity" })
    }
}

pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn parse_iso_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let n = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let days = days_from_civil(n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let secs = days * 86_400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19)?;
    let ms = if b.get(19) == Some(&b'.') { n(20, 23).unwrap_or(0) } else { 0 };
    Some(secs * 1000 + ms)
}

fn nth_sunday_utc_ms(year: i64, month: i64, nth: i64, hour_utc: i64) -> i64 {
    let first = days_from_civil(year, month, 1);
    let dow = (first + 4).rem_euclid(7);
    let day = first + (7 - dow) % 7 + (nth - 1) * 7;
    day * 86_400_000 + hour_utc * 3_600_000
}

pub fn tz_offset_min(tz: &str, utc_ms: i64) -> i32 {
    match tz {
        "Asia/Ho_Chi_Minh" => 420,
        "America/Los_Angeles" => {
            let year = 1970 + utc_ms.div_euclid(86_400_000 * 365_2425 / 10_000);
            let year = (year - 1..=year + 1)
                .find(|y| utc_ms >= days_from_civil(*y, 1, 1) * 86_400_000 && utc_ms < days_from_civil(*y + 1, 1, 1) * 86_400_000)
                .unwrap_or(year);
            let start = nth_sunday_utc_ms(year, 3, 2, 10);
            let end = nth_sunday_utc_ms(year, 11, 1, 9);
            if utc_ms >= start && utc_ms < end {
                -420
            } else {
                -480
            }
        }
        _ => 0,
    }
}

pub fn val<T: Serialize>(t: T) -> Result<Value, String> {
    serde_json::to_value(t).map_err(|e| e.to_string())
}

pub fn opt_arg<T: DeserializeOwned>(args: &[Value], i: usize) -> Result<Option<T>, String> {
    match args.get(i) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => arg(args, i).map(Some),
    }
}

pub struct FnTable(Vec<(Vec<Value>, Value)>);

impl FnTable {
    pub fn read(v: Option<&Value>) -> Option<FnTable> {
        let calls = v?.get("calls")?.as_array()?;
        let rows = calls
            .iter()
            .map(|c| (c.get("input").and_then(Value::as_array).cloned().unwrap_or_default(), c.get("output").cloned().unwrap_or(Value::Null)))
            .collect();
        Some(FnTable(rows))
    }

    pub fn get(&self, input: &[Value]) -> Value {
        self.0.iter().find(|(i, _)| i.as_slice() == input).map_or(Value::Null, |(_, o)| o.clone())
    }
}
