use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ver::is_lib_name;
use crate::js::{js_space, js_trim};
use crate::js_re::Re;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DepFileKind {
    Toml,
    Gradle,
    Pubspec,
    Npm,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dep {
    pub eco: String,
    pub name: String,
    pub current: String,
    pub spec: String,
    pub line: usize,
    pub section: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(default, rename = "ref", skip_serializing_if = "Option::is_none")]
    pub r#ref: Option<String>,
}

pub fn depfile_kind(name: &str) -> Option<DepFileKind> {
    let n = name.to_lowercase();
    if n.ends_with(".versions.toml") {
        Some(DepFileKind::Toml)
    } else if n == "build.gradle" || n == "build.gradle.kts" {
        Some(DepFileKind::Gradle)
    } else if n == "pubspec.yaml" {
        Some(DepFileKind::Pubspec)
    } else if n == "package.json" {
        Some(DepFileKind::Npm)
    } else {
        None
    }
}

pub(crate) fn split_crlf(text: &str) -> Vec<&str> {
    let parts: Vec<&str> = text.split('\n').collect();
    let last = parts.len() - 1;
    parts.into_iter().enumerate().map(|(i, p)| if i < last { p.strip_suffix('\r').unwrap_or(p) } else { p }).collect()
}

fn is_line_term(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn strip_comment(raw: &str) -> &str {
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        if !js_space(chars[i].1) {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && js_space(chars[i].1) {
            i += 1;
        }
        if i < chars.len() && chars[i].1 == '#' && !chars[i + 1..].iter().any(|(_, c)| is_line_term(*c)) {
            return &raw[..chars[start].0];
        }
    }
    raw
}

fn strip_quotes(s: &str) -> &str {
    let s = s.strip_prefix(['"', '\'']).unwrap_or(s);
    s.strip_suffix(['"', '\'']).unwrap_or(s)
}

fn capture(re: &Re, text: &str, i: usize) -> Option<String> {
    re.exec(text).and_then(|m| m.into_iter().nth(i).flatten())
}

pub fn range_base(spec: &str) -> Option<String> {
    let s = js_trim(spec);
    if s.is_empty()
        || re!(r"^(\*|x|latest|next|any)$", "i").is_match(s)
        || re!(r"^(workspace|file|link|git|github|https?|npm|portal|patch):", "i").is_match(s)
        || s.contains('/')
    {
        return None;
    }
    let stripped = s.trim_start_matches(|c: char| matches!(c, '^' | '~' | '=' | 'v' | '<' | '>') || js_space(c));
    let m = capture(re!(r"\d+(?:\.(?:\d+|x|\*))*(?:[-+][0-9A-Za-z.+-]*)?", ""), stripped, 0)?;
    let chars: Vec<char> = m.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '.' && matches!(chars.get(i + 1), Some('x' | 'X' | '*')) {
            out.push_str(".0");
            i += 2;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    Some(out)
}

fn line_index(text: &str) -> Vec<usize> {
    text.chars().enumerate().filter(|(_, c)| *c == '\n').map(|(i, _)| i).collect()
}

fn line_at(nl: &[usize], idx: usize) -> usize {
    nl.partition_point(|p| *p < idx) + 1
}

fn toml_string(v: &str) -> Option<String> {
    capture(re!(r#"^\s*["']([^"']*)["']"#, ""), v, 1)
}

fn rich_version(v: &str) -> Option<String> {
    capture(re!(r#"(?:strictly|require|prefer)\s*=\s*("[^"]*"|'[^']*')"#, ""), v, 1)
}

macro_rules! field_re {
    ($lit:literal) => {
        re!(concat!(r#"(?:^|[{,\s])"#, $lit, r#"\s*=\s*("[^"]*"|'[^']*'|\{[^}]*\})"#), "")
    };
}

fn inline_field(table: &str, field: &str) -> Option<String> {
    let re = match field {
        "version.ref" => field_re!(r"version\.ref"),
        "version" => field_re!("version"),
        "id" => field_re!("id"),
        "module" => field_re!("module"),
        "group" => field_re!("group"),
        _ => field_re!("name"),
    };
    let v = capture(re, table, 1)?;
    if !v.starts_with('{') {
        return toml_string(&v);
    }
    let inner = rich_version(&v).unwrap_or_default();
    if let Some(s) = toml_string(&inner) {
        return Some(s);
    }
    let rref = re!(r#"\bref\s*=\s*("[^"]*"|'[^']*')"#, "");
    capture(rref, &v, 1).map(|g| format!("ref:{}", toml_string(&g).unwrap_or_default()))
}

fn nonempty(s: Option<String>) -> Option<String> {
    s.filter(|v| !v.is_empty())
}

struct TomlRow {
    section: String,
    value: String,
    line: usize,
}

pub fn parse_versions_toml(text: &str) -> Vec<Dep> {
    let mut versions: BTreeMap<String, String> = BTreeMap::new();
    let mut rows: Vec<TomlRow> = Vec::new();
    let mut section = String::new();
    for (i, raw) in split_crlf(text).into_iter().enumerate() {
        let line = strip_comment(raw);
        if let Some(sec) = capture(re!(r"^\s*\[([^\]]+)\]\s*$", ""), line, 1) {
            section = js_trim(&sec).to_string();
            continue;
        }
        let Some(kv) = re!(r#"^\s*([A-Za-z0-9_.-]+|"[^"]+")\s*=\s*(.+)$"#, "").exec(line) else { continue };
        let key = kv[1].clone().unwrap_or_default().replace('"', "");
        let value = kv[2].clone().unwrap_or_default();
        if section == "versions" {
            let v = if js_trim(&value).starts_with('{') { toml_string(&rich_version(&value).unwrap_or_default()) } else { toml_string(&value) };
            if let Some(v) = nonempty(v) {
                versions.insert(key, v);
            }
        } else if section == "libraries" || section == "plugins" {
            rows.push(TomlRow { section: section.clone(), value: js_trim(&value).to_string(), line: i + 1 });
        }
    }
    let mut out = Vec::new();
    for r in rows {
        let mut coord: Option<String> = None;
        let mut version: Option<String> = None;
        let mut plugin: Option<String> = None;
        let mut rref: Option<String> = None;
        if r.value.starts_with('{') {
            let vr = nonempty(inline_field(&r.value, "version.ref"));
            let v = inline_field(&r.value, "version");
            if let Some(vr) = vr {
                rref = Some(vr);
            } else if let Some(rest) = v.as_deref().and_then(|v| v.strip_prefix("ref:")) {
                rref = Some(rest.to_string());
            } else {
                version = v;
            }
            if let Some(rf) = rref.as_deref().filter(|s| !s.is_empty()) {
                version = versions.get(rf).cloned();
            }
            if r.section == "plugins" {
                plugin = inline_field(&r.value, "id");
            } else {
                let module = inline_field(&r.value, "module");
                let group = inline_field(&r.value, "group");
                let name = inline_field(&r.value, "name");
                coord = match module {
                    Some(m) => Some(m),
                    None => match (nonempty(group), nonempty(name)) {
                        (Some(g), Some(n)) => Some(format!("{g}:{n}")),
                        _ => None,
                    },
                };
            }
        } else {
            let Some(s) = nonempty(toml_string(&r.value)) else { continue };
            let parts: Vec<&str> = s.split(':').collect();
            if r.section == "plugins" && parts.len() == 2 {
                plugin = Some(parts[0].to_string());
                version = Some(parts[1].to_string());
            } else if parts.len() == 3 {
                coord = Some(format!("{}:{}", parts[0], parts[1]));
                version = Some(parts[2].to_string());
            }
        }
        let plugin = nonempty(plugin);
        if let Some(p) = &plugin {
            coord = Some(format!("{p}:{p}.gradle.plugin"));
        }
        let (Some(coord), Some(version)) = (nonempty(coord), nonempty(version)) else { continue };
        if !is_lib_name("maven", &coord) {
            continue;
        }
        out.push(Dep { eco: "maven".into(), name: coord, current: version.clone(), spec: version, line: r.line, section: r.section, plugin, r#ref: nonempty(rref) });
    }
    out
}

pub fn parse_gradle_deps(text: &str) -> Vec<Dep> {
    let nl = line_index(text);
    let mut out: Vec<Dep> = Vec::new();
    let lit = re!(r#"["']([A-Za-z0-9_.-]+):([A-Za-z0-9_.-]+):([0-9][A-Za-z0-9_.+-]*)(?:@[a-z]+)?["']"#, "");
    for (idx, m) in lit.find_all(text) {
        let g = |i: usize| m[i].clone().unwrap_or_default();
        let name = format!("{}:{}", g(1), g(2));
        if is_lib_name("maven", &name) {
            out.push(Dep { eco: "maven".into(), name, current: g(3), spec: g(3), line: line_at(&nl, idx), section: "dependencies".into(), plugin: None, r#ref: None });
        }
    }
    let plug = re!(r#"\bid\s*\(?\s*["']([A-Za-z0-9_.-]+)["']\s*\)?\s+version\s*\(?\s*["']([0-9][A-Za-z0-9_.+-]*)["']"#, "");
    for (idx, m) in plug.find_all(text) {
        let g = |i: usize| m[i].clone().unwrap_or_default();
        let name = format!("{}:{}.gradle.plugin", g(1), g(1));
        if is_lib_name("maven", &name) {
            out.push(Dep { eco: "maven".into(), name, current: g(2), spec: g(2), line: line_at(&nl, idx), section: "plugins".into(), plugin: Some(g(1)), r#ref: None });
        }
    }
    out.sort_by_key(|d| d.line);
    out
}

struct Pending {
    name: String,
    line: usize,
    indent: usize,
    skip: bool,
}

pub fn parse_pubspec(text: &str) -> Vec<Dep> {
    let mut out = Vec::new();
    let mut section: Option<String> = None;
    let mut pending: Option<Pending> = None;
    for (i, raw) in split_crlf(text).into_iter().enumerate() {
        let line = strip_comment(raw);
        if js_trim(line).is_empty() {
            continue;
        }
        let indent = line.chars().take_while(|c| *c == ' ').count();
        if indent == 0 {
            pending = None;
            section = capture(re!(r"^([A-Za-z_]+)\s*:", ""), line, 1).filter(|t| matches!(t.as_str(), "dependencies" | "dev_dependencies" | "dependency_overrides"));
            continue;
        }
        let Some(sec) = section.clone() else { continue };
        if let Some(p) = pending.as_mut().filter(|p| indent > p.indent) {
            let kv = re!(r"^\s*([a-z_]+)\s*:\s*(.*)$", "").exec(line);
            let key = kv.as_ref().and_then(|m| m[1].clone());
            if matches!(key.as_deref(), Some("sdk" | "path" | "git")) {
                p.skip = true;
            }
            if key.as_deref() == Some("version") && !p.skip {
                let spec = strip_quotes(kv.as_ref().and_then(|m| m[2].as_deref()).unwrap_or("")).to_string();
                if let Some(base) = nonempty(range_base(&spec)) {
                    if is_lib_name("pub", &p.name) {
                        out.push(Dep { eco: "pub".into(), name: p.name.clone(), current: base, spec, line: p.line, section: sec, plugin: None, r#ref: None });
                    }
                }
                p.skip = true;
            }
            continue;
        }
        pending = None;
        let Some(dep) = re!(r"^(\s+)([a-z][a-z0-9_]*)\s*:\s*(.*)$", "").exec(line) else { continue };
        let name = dep[2].clone().unwrap_or_default();
        let value = strip_quotes(js_trim(dep[3].as_deref().unwrap_or(""))).to_string();
        if value.is_empty() {
            pending = Some(Pending { name, line: i + 1, indent: dep[1].as_deref().map_or(0, |s| s.encode_utf16().count()), skip: false });
            continue;
        }
        if let Some(base) = nonempty(range_base(&value)) {
            if is_lib_name("pub", &name) {
                out.push(Dep { eco: "pub".into(), name, current: base, spec: value, line: i + 1, section: sec, plugin: None, r#ref: None });
            }
        }
    }
    out
}

pub fn parse_package_json(text: &str) -> Vec<Dep> {
    let Ok(Value::Object(doc)) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    let nl = line_index(text);
    let line_of_byte = |b: usize| line_at(&nl, text[..b].chars().count());
    let mut out = Vec::new();
    for section in ["dependencies", "devDependencies", "optionalDependencies"] {
        let entries: Vec<(String, Value)> = match doc.get(section) {
            Some(Value::Object(o)) => o.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            Some(Value::Array(a)) => a.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect(),
            _ => continue,
        };
        let sec_at = text.find(&format!("\"{section}\"")).unwrap_or(0);
        for (name, spec) in entries {
            let Value::String(spec) = spec else { continue };
            if !is_lib_name("npm", &name) {
                continue;
            }
            let Some(base) = nonempty(range_base(&spec)) else { continue };
            let line = text[sec_at..].find(&format!("\"{name}\"")).map_or(1, |p| line_of_byte(sec_at + p));
            out.push(Dep { eco: "npm".into(), name, current: base, spec, line, section: section.into(), plugin: None, r#ref: None });
        }
    }
    out
}

pub fn parse_dep_file(kind: DepFileKind, text: &str) -> Vec<Dep> {
    match kind {
        DepFileKind::Toml => parse_versions_toml(text),
        DepFileKind::Gradle => parse_gradle_deps(text),
        DepFileKind::Pubspec => parse_pubspec(text),
        DepFileKind::Npm => parse_package_json(text),
    }
}
