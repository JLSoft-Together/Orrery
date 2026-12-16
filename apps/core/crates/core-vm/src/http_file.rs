use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::collate::locale_compare;
use crate::js::{js_num, js_space, js_trim};
use crate::js_re::Re;

pub const MASK: &str = "•••";

pub type Vars = BTreeMap<String, String>;
pub type HttpEnvs = BTreeMap<String, Vars>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpFileRequest {
    pub name: Option<String>,
    pub line: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HttpFile {
    pub requests: Vec<HttpFileRequest>,
    pub vars: Vars,
}

const METHODS: [&str; 9] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "TRACE", "CONNECT"];

struct Block {
    name: Option<String>,
    line: usize,
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: String,
}

struct Res {
    request_line: Re,
    bare_url: Re,
    file_var: Re,
    name_tag: Re,
    header: Re,
    trailing_http: Re,
}

fn res() -> Res {
    Res {
        request_line: Re::new(r"^([A-Z]+)\s+(\S.*?)(?:\s+HTTP\/\d(?:\.\d)?)?\s*$", ""),
        bare_url: Re::new(r"^(?:https?:\/\/|\{\{)\S*", ""),
        file_var: Re::new(r"^@([A-Za-z_$][\w.$-]*)\s*=\s*(.*?)\s*$", ""),
        name_tag: Re::new(r"^(?:#|\/\/)\s*@name\s*[=\s]\s*(\S.*?)\s*$", ""),
        header: Re::new(r"^([!#$%&'*+.^_`|~0-9A-Za-z-]+)\s*:\s*(.*?)\s*$", ""),
        trailing_http: Re::new(r"\s+HTTP\/\d(?:\.\d)?\s*$", ""),
    }
}

fn is_comment(l: &str) -> bool {
    let t = l.trim_start_matches(js_space);
    t.starts_with('#') || t.starts_with("//")
}

fn group(m: &[Option<String>], i: usize) -> String {
    m.get(i).cloned().flatten().unwrap_or_default()
}

fn is_handler(l: &str) -> bool {
    if let Some(rest) = l.strip_prefix("<>") {
        return rest.chars().next().is_some_and(js_space);
    }
    match l.strip_prefix('>') {
        Some(rest) => !rest.trim_start_matches(js_space).is_empty(),
        None => false,
    }
}

fn continues(l: &str) -> bool {
    let mut it = l.chars();
    matches!(it.next(), Some(c) if js_space(c)) && it.find(|c| !js_space(*c)).is_some_and(|c| c == '?' || c == '&' || c == '/')
}

fn parse_block(r: &Res, lines: &[&str], from: usize, to: usize, vars: &mut Vars) -> Option<Block> {
    let mut name: Option<String> = None;
    let mut i = from;
    let mut req_line: Option<usize> = None;
    let mut method = "GET".to_string();
    let mut url = String::new();
    while i < to {
        let l = js_trim(lines[i]);
        if l.is_empty() {
            i += 1;
            continue;
        }
        if let Some(tag) = r.name_tag.exec(l) {
            name = Some(group(&tag, 1));
            i += 1;
            continue;
        }
        if is_comment(l) {
            i += 1;
            continue;
        }
        if let Some(v) = r.file_var.exec(l) {
            vars.insert(group(&v, 1), group(&v, 2));
            i += 1;
            continue;
        }
        let rl = r.request_line.exec(l).filter(|m| METHODS.contains(&group(m, 1).as_str()));
        if let Some(m) = rl {
            method = group(&m, 1);
            url = group(&m, 2);
        } else if r.bare_url.is_match(l) {
            url = strip_http(r, l);
        } else {
            return None;
        }
        req_line = Some(i);
        i += 1;
        break;
    }
    let req_line = req_line?;
    while i < to && continues(lines[i]) {
        url.push_str(js_trim(lines[i]));
        i += 1;
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    while i < to {
        let raw = lines[i];
        if js_trim(raw).is_empty() {
            i += 1;
            break;
        }
        if is_comment(raw) {
            i += 1;
            continue;
        }
        match r.header.exec(js_trim(raw)) {
            Some(h) => headers.push((group(&h, 1), group(&h, 2))),
            None => break,
        }
        i += 1;
    }
    let body_lines: &[&str] = if i < to { &lines[i..to] } else { &[] };
    let cut = body_lines.iter().position(|l| is_handler(l)).unwrap_or(body_lines.len());
    let mut kept: Vec<&str> = body_lines[..cut].to_vec();
    while kept.last().is_some_and(|l| js_trim(l).is_empty()) {
        kept.pop();
    }
    Some(Block { name, line: req_line + 1, method, url, headers, body: kept.join("\n") })
}

fn strip_http(r: &Res, l: &str) -> String {
    let t: Vec<char> = l.chars().collect();
    match r.trailing_http.find_all(l).first() {
        Some((start, _)) => t[..*start].iter().collect(),
        None => l.to_string(),
    }
}

pub fn parse_http_file(text: &str) -> HttpFile {
    let r = res();
    let normalized = text.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut requests = Vec::new();
    let mut vars = Vars::new();
    let mut i = 0;
    while i < lines.len() {
        let mut name: Option<String> = None;
        let start_line = i + 1;
        if lines[i].starts_with("###") {
            let n = js_trim(lines[i].trim_start_matches('#'));
            name = if n.is_empty() { None } else { Some(n.to_string()) };
            i += 1;
        }
        let mut end = i;
        while end < lines.len() && !lines[end].starts_with("###") {
            end += 1;
        }
        if let Some(b) = parse_block(&r, &lines, i, end, &mut vars) {
            requests.push(HttpFileRequest { name: b.name.or(name), line: b.line, start_line, end_line: end, method: b.method, url: b.url, headers: b.headers, body: b.body });
        }
        i = end;
    }
    HttpFile { requests, vars }
}

pub fn env_vars(public: Option<&HttpEnvs>, private: Option<&HttpEnvs>, env: Option<&str>) -> Vars {
    let mut out = Vars::new();
    for src in [public, private].into_iter().flatten() {
        if let Some(s) = src.get("$shared") {
            out.extend(s.clone());
        }
    }
    if let Some(e) = env.filter(|e| !e.is_empty()) {
        for src in [public, private].into_iter().flatten() {
            if let Some(s) = src.get(e) {
                out.extend(s.clone());
            }
        }
    }
    out
}

fn json_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), js_num),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

pub fn parse_env_file(text: &str) -> Option<HttpEnvs> {
    let raw: Value = serde_json::from_str(text).ok()?;
    let obj = raw.as_object()?;
    let mut out = HttpEnvs::new();
    for (env, values) in obj {
        let Some(vals) = values.as_object() else { continue };
        out.insert(env.clone(), vals.iter().map(|(k, v)| (k.clone(), json_text(v))).collect());
    }
    Some(out)
}

pub fn env_names(sources: &[Option<&HttpEnvs>]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for s in sources.iter().flatten() {
        for k in s.keys() {
            if !names.contains(k) {
                names.push(k.clone());
            }
        }
    }
    names.retain(|n| n != "$shared");
    names.sort_by(|a, b| locale_compare(a, b));
    names
}

pub fn is_secret_name(name: &str) -> bool {
    let l = name.to_lowercase();
    ["token", "secret", "key", "password", "passwd", "auth"].iter().any(|w| l.contains(w))
}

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
