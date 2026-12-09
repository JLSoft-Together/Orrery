use super::rules::{matches, rule_for, Ext, RULES};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

pub fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("đọc {}: {e}", path.display()))
}

pub struct Manifest {
    pub rule: String,
    pub path: PathBuf,
}

pub fn manifests() -> Vec<Manifest> {
    let root = repo();
    let mut out = Vec::new();
    let mut dirs: Vec<PathBuf> = fs::read_dir(root.join("apps/core/crates")).expect("apps/core/crates").flatten().map(|e| e.path()).collect();
    dirs.sort();
    for dir in dirs {
        let path = dir.join("Cargo.toml");
        if path.exists() {
            let rule = dir.file_name().and_then(|n| n.to_str()).unwrap_or("").to_owned();
            out.push(Manifest { rule, path });
        }
    }
    for app in ["apps/shell", "apps/win"] {
        let path = root.join(app).join("Cargo.toml");
        if path.exists() {
            out.push(Manifest { rule: app.to_owned(), path });
        }
    }
    out
}

pub struct Dep {
    pub key: String,
    pub name: String,
    pub internal: bool,
}

fn collect(table: Option<&Value>, out: &mut Vec<Dep>) {
    let Some(table) = table.and_then(Value::as_table) else { return };
    for (key, v) in table {
        let name = v.get("package").and_then(Value::as_str).unwrap_or(key).to_owned();
        let internal = v.get("path").is_some();
        out.push(Dep { key: key.clone(), name, internal });
    }
}

pub fn deps(text: &str) -> Result<Vec<Dep>, String> {
    let doc: Table = text.parse().map_err(|e| format!("{e}"))?;
    let mut out = Vec::new();
    collect(doc.get("dependencies"), &mut out);
    if let Some(targets) = doc.get("target").and_then(Value::as_table) {
        for t in targets.values() {
            collect(t.get("dependencies"), &mut out);
        }
    }
    Ok(out)
}

pub fn line_of(text: &str, key: &str) -> usize {
    text.lines()
        .position(|l| {
            let l = l.trim_start();
            l.strip_prefix(key).is_some_and(|r| r.starts_with([' ', '=', '.'])) || l.ends_with(&format!(".{key}]"))
        })
        .map_or(0, |i| i + 1)
}

pub fn check_manifest(label: &str, rule_name: &str, text: &str) -> Vec<String> {
    let Some(rule) = rule_for(rule_name) else {
        return vec![format!("crate lạ {label}: thêm vào SPEC-00 mục 1.1, 3.1 và RULES của layer-rules")];
    };
    let known: BTreeSet<&str> = RULES.iter().map(|r| r.name).collect();
    let deps = match deps(text) {
        Ok(d) => d,
        Err(e) => return vec![format!("{label}: không đọc được toml: {e}")],
    };
    let mut errs = Vec::new();
    for d in deps {
        let at = format!("{label}:{}", line_of(text, &d.key));
        if d.internal || known.contains(d.name.as_str()) {
            if !rule.internal.contains(&d.name.as_str()) {
                errs.push(format!("cạnh lạ {at}: {} -> {}", rule.name, d.name));
            }
            continue;
        }
        let bad = match &rule.ext {
            Ext::AnyExcept(f) => f.iter().any(|p| matches(p, &d.name)),
            Ext::Only(a) => !a.iter().any(|p| matches(p, &d.name)),
        };
        if bad {
            errs.push(format!("cạnh cấm {at}: {} -> {}", rule.name, d.name));
        }
    }
    errs
}

pub fn rs_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

pub fn is_test_file(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.contains("test"))
}

pub fn scan(files: &[PathBuf], hit: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut errs = Vec::new();
    for f in files {
        for (i, line) in read(f).lines().enumerate() {
            if let Some(what) = hit(line) {
                errs.push(format!("{}:{}: {what}", f.display(), i + 1));
            }
        }
    }
    errs
}

pub fn tokens_in(tokens: &'static [&'static str]) -> impl Fn(&str) -> Option<String> {
    move |line| tokens.iter().find(|t| line.contains(**t)).map(|t| format!("token cấm `{t}`"))
}

pub fn non_facade(line: &str) -> Option<String> {
    line.match_indices("host_core::")
        .any(|(i, m)| !line[i + m.len()..].starts_with("facade"))
        .then(|| "ffi-swift chỉ được dùng host_core::facade".to_owned())
}

pub fn pub_fns(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim_start();
            let rest = l.strip_prefix("pub fn ").or_else(|| l.strip_prefix("pub async fn "))?;
            let end = rest.find(['(', '<']).unwrap_or(rest.len());
            Some(rest[..end].trim().to_owned())
        })
        .collect()
}

fn major(version: &str) -> String {
    let mut parts = version.split(['.', '+', '-']);
    let first = parts.next().unwrap_or("");
    if first == "0" {
        format!("0.{}", parts.next().unwrap_or(""))
    } else {
        first.to_owned()
    }
}

pub fn lock_majors(text: &str, name: &str) -> BTreeSet<String> {
    let doc: Table = text.parse().unwrap_or_default();
    doc.get("package")
        .and_then(Value::as_array)
        .map(|pkgs| {
            pkgs.iter()
                .filter(|p| p.get("name").and_then(Value::as_str) == Some(name))
                .filter_map(|p| p.get("version").and_then(Value::as_str).map(major))
                .collect()
        })
        .unwrap_or_default()
}
