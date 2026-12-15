use serde::Serialize;
use serde_json::{Number, Value};

use super::url::https_authority_ok;
use super::{field, num_value, ser_num};
use crate::js::{cut_utf16, js_trim};

pub const INSTALL_TTL_MS: u64 = 10 * 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallError {
    Off,
    Apk,
    Url,
    Rng,
    Invalid,
    Unavailable,
    Save,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallSource {
    Custom,
    Bundled,
    Release,
    Dev,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InstallFile {
    pub path: String,
    pub name: String,
    #[serde(serialize_with = "ser_num")]
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InstallState {
    pub apk: Option<InstallFile>,
    pub source: Option<InstallSource>,
    pub version: String,
    pub missing: bool,
    pub suggested: Option<InstallFile>,
    pub url: String,
    pub running: bool,
    pub fetching: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InstallTicket {
    pub path: String,
    pub page: String,
    pub exp: Number,
    pub port: u16,
    pub addresses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SavedPath {
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InstallReply<T> {
    Done { ok: bool, value: T },
    Failed { ok: bool, error: InstallError },
}

fn done<T>(value: T) -> InstallReply<T> {
    InstallReply::Done { ok: true, value }
}

fn failed<T>(error: InstallError) -> InstallReply<T> {
    InstallReply::Failed { ok: false, error }
}

fn is_ok(v: &Value) -> bool {
    field(v, "ok") == Some(&Value::Bool(true))
}

fn string_of<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    field(v, k).and_then(Value::as_str)
}

fn parse_file(v: Option<&Value>) -> Option<InstallFile> {
    let v = v?;
    let (path, name) = (string_of(v, "path")?, string_of(v, "name")?);
    let size = field(v, "size").and_then(Value::as_f64).filter(|n| *n >= 0.0).unwrap_or(0.0);
    Some(InstallFile { path: path.into(), name: name.into(), size })
}

fn parse_error(v: &Value) -> InstallError {
    match string_of(v, "error") {
        Some("off") => InstallError::Off,
        Some("apk") => InstallError::Apk,
        Some("url") => InstallError::Url,
        Some("rng") => InstallError::Rng,
        Some("unavailable") => InstallError::Unavailable,
        Some("save") => InstallError::Save,
        Some("cancel") => InstallError::Cancel,
        _ => InstallError::Invalid,
    }
}

pub fn parse_state(v: &Value) -> InstallReply<InstallState> {
    if !is_ok(v) {
        return failed(parse_error(v));
    }
    let source = match string_of(v, "source") {
        Some("custom") => Some(InstallSource::Custom),
        Some("bundled") => Some(InstallSource::Bundled),
        Some("release") => Some(InstallSource::Release),
        Some("dev") => Some(InstallSource::Dev),
        _ => None,
    };
    let flag = |k: &str| field(v, k) == Some(&Value::Bool(true));
    done(InstallState {
        apk: parse_file(field(v, "apk")),
        source,
        version: cut_utf16(string_of(v, "version").unwrap_or(""), 32).to_string(),
        missing: flag("missing"),
        suggested: parse_file(field(v, "suggested")),
        url: string_of(v, "url").unwrap_or("").to_string(),
        running: flag("running"),
        fetching: flag("fetching"),
    })
}

pub fn parse_saved(v: &Value) -> InstallReply<SavedPath> {
    if !is_ok(v) {
        return failed(parse_error(v));
    }
    match string_of(v, "path") {
        Some(p) if !p.is_empty() => done(SavedPath { path: p.into() }),
        _ => failed(InstallError::Invalid),
    }
}

fn ticket_path_ok(p: &str) -> bool {
    let Some(rest) = p.strip_prefix("/install/").and_then(|r| r.strip_suffix("/orrery.apk")) else { return false };
    (1..=64).contains(&rest.len()) && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn ipv4_shape(a: &str) -> bool {
    let parts: Vec<&str> = a.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| (1..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

pub fn parse_ticket(v: &Value) -> InstallReply<InstallTicket> {
    if !is_ok(v) {
        return failed(parse_error(v));
    }
    let path = string_of(v, "path").filter(|p| ticket_path_ok(p)).unwrap_or("");
    let port = field(v, "port").and_then(Value::as_f64).filter(|p| p.fract() == 0.0 && *p > 0.0 && *p < 65_536.0).map_or(0, |p| p as u16);
    let exp = match field(v, "exp") {
        Some(Value::Number(n)) if n.as_f64().is_some_and(|x| x > 0.0) => Some(n.clone()),
        _ => None,
    };
    let addresses: Vec<String> = field(v, "addresses")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).filter(|s| ipv4_shape(s)).map(String::from).collect())
        .unwrap_or_default();
    match exp {
        Some(exp) if !path.is_empty() && port != 0 && !addresses.is_empty() => {
            let page = path[..path.len() - "orrery.apk".len()].to_string();
            done(InstallTicket { path: path.into(), page, exp, port, addresses })
        }
        _ => failed(InstallError::Invalid),
    }
}

pub fn install_url(ip: &str, port: u16, path: &str) -> String {
    format!("http://{ip}:{port}{path}")
}

pub fn ticket_left_ms(exp: f64, now_ms: f64) -> f64 {
    (exp * 1000.0 - now_ms).max(0.0)
}

pub fn is_https_url(text: &str) -> bool {
    let s = js_trim(text);
    if s.is_empty() || s.encode_utf16().count() > 2048 {
        return false;
    }
    if !s.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://")) {
        return false;
    }
    if s.bytes().any(|b| !(0x21..=0x7e).contains(&b)) {
        return false;
    }
    https_authority_ok(&s[8..])
}

pub fn relay_app_url(relay_url: Option<&str>) -> String {
    let base = js_trim(relay_url.unwrap_or("")).trim_end_matches('/');
    if is_https_url(base) {
        format!("{base}/app/")
    } else {
        String::new()
    }
}

pub fn format_size(bytes: f64) -> String {
    const MB: f64 = 1_048_576.0;
    const KB: f64 = 1_024.0;
    if bytes >= MB {
        let tenths = ((bytes * 10.0 + MB / 2.0) / MB).floor() as i64;
        format!("{}.{} MB", tenths / 10, tenths % 10)
    } else if bytes >= KB {
        format!("{} KB", (bytes / KB + 0.5).floor())
    } else {
        format!("{} B", num_value(bytes))
    }
}
