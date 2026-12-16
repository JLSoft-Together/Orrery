use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use super::{is_secret_name, HttpFile, HttpFileRequest, Vars, MASK};
use crate::js::{js_space, js_trim};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resolved {
    pub text: String,
    pub shown: String,
    pub missing: Vec<String>,
}

pub type Dynamic<'a> = &'a dyn Fn(&str) -> Option<String>;

pub struct Drawn<'a> {
    pub source: Dynamic<'a>,
    pub cache: BTreeMap<String, String>,
}

impl<'a> Drawn<'a> {
    pub fn new(source: Dynamic<'a>) -> Drawn<'a> {
        Drawn { source, cache: BTreeMap::new() }
    }

    fn draw(&mut self, name: &str) -> Option<String> {
        if let Some(v) = self.cache.get(name) {
            return Some(v.clone());
        }
        let v = (self.source)(name)?;
        self.cache.insert(name.to_string(), v.clone());
        Some(v)
    }
}

fn placeholders(t: &str) -> Vec<(usize, usize, String)> {
    let c: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < c.len() {
        if c[i] == '{' && c[i + 1] == '{' {
            let mut j = i + 2;
            while j < c.len() && js_space(c[j]) {
                j += 1;
            }
            let s = j;
            while j < c.len() && !js_space(c[j]) && c[j] != '{' && c[j] != '}' {
                j += 1;
            }
            let e = j;
            while j < c.len() && js_space(c[j]) {
                j += 1;
            }
            if e > s && j + 1 < c.len() && c[j] == '}' && c[j + 1] == '}' {
                out.push((i, j + 2, c[s..e].iter().collect()));
                i = j + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn fill(template: &str, vars: &Vars, depth: usize, drawn: &mut Drawn, masking: bool, missing: &mut Vec<String>) -> String {
    let c: Vec<char> = template.chars().collect();
    let mut out = String::new();
    let mut last = 0;
    for (a, b, name) in placeholders(template) {
        out.extend(&c[last..a]);
        last = b;
        let whole: String = c[a..b].iter().collect();
        if name.starts_with('$') {
            if let Some(d) = drawn.draw(&name) {
                out.push_str(&d);
                continue;
            }
        }
        let Some(value) = vars.get(&name) else {
            if !masking && !missing.contains(&name) {
                missing.push(name);
            }
            out.push_str(&whole);
            continue;
        };
        let inner = if depth < 4 { resolve(value, vars, depth + 1, drawn) } else { Resolved { text: value.clone(), shown: value.clone(), missing: Vec::new() } };
        if !masking {
            for m in &inner.missing {
                if !missing.contains(m) {
                    missing.push(m.clone());
                }
            }
        }
        out.push_str(&if masking {
            if is_secret_name(&name) {
                MASK.to_string()
            } else {
                inner.shown
            }
        } else {
            inner.text
        });
    }
    out.extend(&c[last..]);
    out
}

pub fn resolve(template: &str, vars: &Vars, depth: usize, drawn: &mut Drawn) -> Resolved {
    let mut missing = Vec::new();
    let text = fill(template, vars, depth, drawn, false, &mut missing);
    let shown = fill(template, vars, depth, drawn, true, &mut Vec::new());
    Resolved { text, shown, missing }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shown {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BuiltRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub shown: Shown,
    pub missing: Vec<String>,
}

pub fn build_request(req: &HttpFileRequest, file_vars: &Vars, env: &Vars, dynamic: Dynamic) -> BuiltRequest {
    let mut vars = env.clone();
    vars.extend(file_vars.clone());
    let mut missing: Vec<String> = Vec::new();
    let mut drawn = Drawn::new(dynamic);
    let mut r = |s: &str| {
        let out = resolve(s, &vars, 0, &mut drawn);
        for m in &out.missing {
            if !missing.contains(m) {
                missing.push(m.clone());
            }
        }
        out
    };
    let url = r(&req.url);
    let headers: Vec<(String, Resolved)> = req.headers.iter().map(|(k, v)| (k.clone(), r(v))).collect();
    let body = r(&req.body);
    BuiltRequest {
        method: req.method.clone(),
        url: url.text,
        headers: headers.iter().map(|(k, v)| (k.clone(), v.text.clone())).collect(),
        body: body.text,
        shown: Shown { url: url.shown, headers: headers.iter().map(|(k, v)| (k.clone(), v.shown.clone())).collect(), body: body.shown },
        missing,
    }
}

pub fn request_at(file: &HttpFile, line: usize) -> Option<&HttpFileRequest> {
    file.requests.iter().find(|r| line >= r.start_line && line <= r.end_line)
}

pub fn is_http_file(path: &str) -> bool {
    let l = path.to_lowercase();
    l.ends_with(".http") || l.ends_with(".rest")
}

pub fn pretty_json(body: &str, content_type: Option<&str>) -> Option<String> {
    let t = js_trim(body);
    let jsonish = content_type.is_some_and(|c| c.to_lowercase().contains("json")) || t.starts_with('[') || t.starts_with('{');
    if t.is_empty() || !jsonish {
        return None;
    }
    let v: Value = serde_json::from_str(t).ok()?;
    serde_json::to_string_pretty(&v).ok()
}

pub fn status_tone(status: f64) -> &'static str {
    if status >= 500.0 {
        "error"
    } else if status >= 400.0 {
        "warning"
    } else if status >= 300.0 {
        "redirect"
    } else {
        "success"
    }
}

