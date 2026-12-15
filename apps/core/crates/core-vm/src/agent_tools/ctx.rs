use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::remote::{ser_num, ser_opt_num};

pub const CONTEXT_WARNED_KEY: &str = "ccm.contextWarned";
pub const CONTEXT_WARN_DEFAULT: f64 = 500_000.0;
pub const CONTEXT_WARN_MAX: f64 = 2_000_000.0;
const WARNED_MAX: usize = 200;

pub const CTX_GROUPS: [(&str, &[&str]); 4] = [
    ("instructions", &["managed", "user", "project", "local", "rules", "import"]),
    ("memory", &["memory-index", "memory"]),
    ("skills", &["skill"]),
    ("mcp", &["mcp-config"]),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CtxSource {
    pub kind: String,
    pub load: String,
    pub path: String,
    #[serde(serialize_with = "ser_num")]
    pub bytes: f64,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub lines: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CtxGroup {
    pub id: String,
    pub files: Vec<CtxSource>,
    #[serde(serialize_with = "ser_num")]
    pub start_bytes: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Measured {
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub first: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub now: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub window: Option<f64>,
}

pub fn start_bytes(files: &[CtxSource]) -> f64 {
    files.iter().filter(|f| f.load == "start").map(|f| f.bytes).sum()
}

pub fn group_sources(files: &[CtxSource]) -> Vec<CtxGroup> {
    CTX_GROUPS
        .iter()
        .map(|(id, kinds)| {
            let list: Vec<CtxSource> = files.iter().filter(|f| kinds.contains(&f.kind.as_str())).cloned().collect();
            CtxGroup { id: id.to_string(), start_bytes: start_bytes(&list), files: list }
        })
        .filter(|g| !g.files.is_empty())
        .collect()
}

pub fn kb(bytes: f64) -> String {
    let v = bytes / 1024.0;
    if v < 10.0 {
        format!("{v:.1}")
    } else {
        crate::js::js_num((v + 0.5).floor())
    }
}

pub fn measured(agent: Option<&Value>) -> Measured {
    let Some(a) = agent else { return Measured::default() };
    let n = |k: &str| a.get(k).and_then(Value::as_f64);
    Measured { first: n("firstContextTokens"), now: n("contextTokens"), window: n("contextWindow") }
}

fn norm(p: &str) -> String {
    p.replace('\\', "/").trim_end_matches('/').to_string()
}

fn drive(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

pub fn display_path(file: &str, cwd: &str, home: Option<&str>) -> String {
    let f = norm(file);
    let win = drive(&f);
    let starts = |base: &str| -> bool {
        let b = norm(base);
        !b.is_empty() && if win { f.to_lowercase().starts_with(&format!("{}/", b.to_lowercase())) } else { f.starts_with(&format!("{b}/")) }
    };
    let tail = |base: &str| -> String {
        let n = norm(base).encode_utf16().count() + 1;
        let units: Vec<u16> = f.encode_utf16().collect();
        String::from_utf16_lossy(units.get(n..).unwrap_or(&[]))
    };
    if starts(cwd) {
        return tail(cwd);
    }
    if let Some(h) = home.filter(|h| !h.is_empty() && starts(h)) {
        return format!("~/{}", tail(h));
    }
    f
}

pub fn clamp_context_warn(value: f64) -> f64 {
    if !value.is_finite() {
        return CONTEXT_WARN_DEFAULT;
    }
    CONTEXT_WARN_MAX.min((value + 0.5).floor().max(0.0))
}

pub fn context_over_warn(tokens: Option<f64>, threshold: f64) -> bool {
    threshold > 0.0 && tokens.is_some_and(|t| t.is_finite() && t >= threshold)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextSample {
    pub id: String,
    #[serde(default)]
    pub tokens: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crossings {
    pub fire: Vec<String>,
    pub armed: Vec<String>,
}

fn add_unique(list: &mut Vec<String>, id: &str) {
    if !list.iter().any(|x| x == id) {
        list.push(id.to_string());
    }
}

pub fn context_crossings(armed: &[String], samples: &[ContextSample], threshold: f64) -> Crossings {
    let mut next: Vec<String> = Vec::new();
    let mut fire = Vec::new();
    for s in samples {
        let was = armed.contains(&s.id);
        if s.tokens.is_none() && was {
            add_unique(&mut next, &s.id);
            continue;
        }
        if !context_over_warn(s.tokens, threshold) {
            continue;
        }
        add_unique(&mut next, &s.id);
        if !was {
            fire.push(s.id.clone());
        }
    }
    Crossings { fire, armed: next }
}

fn tail_max(list: &[String]) -> &[String] {
    &list[list.len().saturating_sub(WARNED_MAX)..]
}

pub fn parse_warned(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw) else { return Vec::new() };
    let strings: Vec<String> = list.iter().filter_map(|x| x.as_str().map(String::from)).collect();
    let mut out = Vec::new();
    for s in tail_max(&strings) {
        add_unique(&mut out, s);
    }
    out
}

pub fn serialize_warned(armed: &[String]) -> String {
    serde_json::to_string(tail_max(armed)).unwrap_or_else(|_| "[]".into())
}
