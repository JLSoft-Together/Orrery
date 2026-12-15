use crate::release_check::rules::{parse_gradle_app, parse_pubspec_version};
use crate::release_check::scan::{read_text, AppTarget};
use serde_json::{json, Value};
use std::path::Path;

const LINE_MAX: usize = 200;
const PART_MAX: usize = 9;

#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    pub name: Option<String>,
    pub code: Option<i64>,
}

impl Version {
    pub fn to_value(&self) -> Value {
        json!({"name": self.name, "code": self.code})
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bump {
    pub file: String,
    pub from: Version,
    pub to: Version,
    pub text: String,
    pub lines: Vec<(usize, String, String)>,
}

impl Bump {
    pub fn to_value(&self) -> Value {
        let lines: Vec<Value> = self.lines.iter().map(|(n, b, a)| json!({"line": n, "before": b, "after": a})).collect();
        json!({"file": self.file, "from": self.from.to_value(), "to": self.to.to_value(), "lines": lines})
    }
}

pub fn next_name(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split('.').collect();
    if parts.is_empty() || parts.len() > 4 || parts.iter().any(|p| p.is_empty() || p.len() > PART_MAX || !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let last: u64 = parts.last()?.parse().ok()?;
    let mut out: Vec<String> = parts[..parts.len() - 1].iter().map(|p| p.to_string()).collect();
    out.push((last + 1).to_string());
    Some(out.join("."))
}

fn next_code(code: i64) -> Option<i64> {
    code.checked_add(1).filter(|c| *c <= 2_100_000_000)
}

fn split_lines(text: &str) -> Vec<(String, String)> {
    text.split_inclusive('\n')
        .map(|l| {
            let body = l.trim_end_matches(['\n', '\r']);
            (body.to_string(), l[body.len()..].to_string())
        })
        .collect()
}

fn replace_after(line: &str, key: &str, from: &str, to: &str) -> Option<String> {
    let k = line.find(key)? + key.len();
    let at = k + line[k..].find(from)?;
    Some(format!("{}{}{}", &line[..at], to, &line[at + from.len()..]))
}

fn clip(s: &str) -> String {
    s.chars().take(LINE_MAX).collect()
}

fn finish(file: &str, text: &str, edits: &[(usize, String, String, String)], from: Version, to: Version) -> Result<Bump, &'static str> {
    let mut rows = split_lines(text);
    let mut changed: Vec<usize> = Vec::new();
    for (line, key, old, new) in edits {
        let row = rows.get_mut(line.wrapping_sub(1)).ok_or("not-literal")?;
        row.0 = replace_after(&row.0, key, old, new).ok_or("not-literal")?;
        if !changed.contains(line) {
            changed.push(*line);
        }
    }
    let before = split_lines(text);
    let lines = changed.iter().map(|n| (*n, clip(&before[n - 1].0), clip(&rows[n - 1].0))).collect();
    let out: String = rows.iter().map(|(b, e)| format!("{b}{e}")).collect();
    Ok(Bump { file: file.to_string(), from, to, text: out, lines })
}

pub fn bump_pubspec(file: &str, text: &str) -> Result<Bump, &'static str> {
    let pv = parse_pubspec_version(text).ok_or("no-version")?;
    let name = pv.name.clone().ok_or("no-version")?;
    let next = next_name(&name).ok_or("not-semver")?;
    let code = match pv.code {
        Some(c) => Some(next_code(c).ok_or("not-literal")?),
        None if pv.raw.contains('+') => return Err("not-literal"),
        None => None,
    };
    let raw = match code {
        Some(c) => format!("{next}+{c}"),
        None => next.clone(),
    };
    let edits = vec![(pv.line, "version:".to_string(), pv.raw.clone(), raw)];
    finish(file, text, &edits, Version { name: Some(name), code: pv.code }, Version { name: Some(next), code })
}

pub fn bump_gradle(file: &str, text: &str) -> Result<Bump, &'static str> {
    let g = parse_gradle_app(text);
    let vc = g.version_code.ok_or("no-version")?;
    let code = vc.value.ok_or("not-literal")?;
    let next_c = next_code(code).ok_or("not-literal")?;
    let mut edits = vec![(vc.line, "versionCode".to_string(), vc.raw.clone(), next_c.to_string())];
    let (name, next_n) = match g.version_name {
        None => (None, None),
        Some(vn) => {
            let name = vn.value.ok_or("not-literal")?;
            let next = next_name(&name).ok_or("not-semver")?;
            edits.push((vn.line, "versionName".to_string(), name.clone(), next.clone()));
            (Some(name), Some(next))
        }
    };
    finish(file, text, &edits, Version { name, code: Some(code) }, Version { name: next_n, code: Some(next_c) })
}

fn join(a: &str, b: &str) -> String {
    Path::new(a).join(b).to_string_lossy().to_string()
}

pub fn plan_for(target: &AppTarget) -> Result<Bump, &'static str> {
    let flutter = target.kind == "flutter";
    let gradle = [join(&target.module, "build.gradle.kts"), join(&target.module, "build.gradle")].into_iter().find_map(|f| read_text(&f).map(|t| (f, t)));
    let gradle_literal = gradle.as_ref().is_some_and(|(_, t)| parse_gradle_app(t).version_code.is_some_and(|c| c.value.is_some()));
    if !flutter || gradle_literal {
        let (file, text) = gradle.ok_or("no-version")?;
        return bump_gradle(&file, &text);
    }
    let file = join(&target.dir, "pubspec.yaml");
    let text = read_text(&file).ok_or("no-version")?;
    bump_pubspec(&file, &text)
}

pub fn same_from(b: &Bump, req: &Value) -> bool {
    let name = req.get("name").and_then(Value::as_str);
    let code = req.get("code").and_then(Value::as_i64);
    b.from.name.as_deref() == name && b.from.code == code
}
