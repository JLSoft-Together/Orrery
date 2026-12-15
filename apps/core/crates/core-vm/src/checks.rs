use serde::{Deserialize, Serialize};
use serde_json::Value;

const RUNNERS: [&str; 8] = ["npm", "pnpm", "yarn", "bun", "make", "just", "cargo", "python"];
const NAMES: [&str; 12] = ["typecheck", "type-check", "types", "tsc", "check", "lint", "test", "tests", "analyze", "analyse", "vet", "verify"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckOption {
    pub source: String,
    pub name: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ScriptItem {
    pub name: String,
    pub run: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ScriptGroup {
    pub source: String,
    pub items: Vec<ScriptItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ScriptsResult {
    pub groups: Vec<ScriptGroup>,
}

fn check_name(name: &str) -> bool {
    let (base, suffix) = match name.split_once(':') {
        Some((b, s)) => (b, Some(s)),
        None => (name, None),
    };
    NAMES.contains(&base) && suffix.is_none_or(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')))
}

pub fn check_options(scripts: Option<&ScriptsResult>, flutter: bool) -> Vec<CheckOption> {
    let mut out = Vec::new();
    for g in scripts.map(|s| s.groups.as_slice()).unwrap_or_default() {
        if !RUNNERS.contains(&g.source.as_str()) {
            continue;
        }
        for item in g.items.iter().filter(|i| check_name(&i.name)) {
            out.push(CheckOption { source: g.source.clone(), name: item.name.clone(), label: item.run.clone() });
        }
    }
    if flutter {
        out.push(CheckOption { source: "flutter".into(), name: "analyze".into(), label: "flutter analyze".into() });
    }
    out.truncate(20);
    out
}

pub fn check_key(source: &str, name: &str) -> String {
    format!("{source}:{name}")
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ErrorGroup {
    pub file: String,
    pub items: Vec<Value>,
}

fn line_of(v: &Value) -> f64 {
    v.get("line").and_then(Value::as_f64).unwrap_or(0.0)
}

fn is_error(v: &Value) -> bool {
    v.get("severity").and_then(Value::as_str) == Some("error")
}

pub fn group_errors(errors: &[Value]) -> Vec<ErrorGroup> {
    let mut groups: Vec<ErrorGroup> = Vec::new();
    for e in errors {
        let file = e.get("file").and_then(Value::as_str).unwrap_or("").to_string();
        match groups.iter_mut().find(|g| g.file == file) {
            Some(g) => g.items.push(e.clone()),
            None => groups.push(ErrorGroup { file, items: vec![e.clone()] }),
        }
    }
    for g in &mut groups {
        g.items.sort_by(|a, b| {
            let same = a.get("severity") == b.get("severity");
            if same {
                line_of(a).partial_cmp(&line_of(b)).unwrap_or(std::cmp::Ordering::Equal)
            } else if is_error(a) {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        });
    }
    groups
}
