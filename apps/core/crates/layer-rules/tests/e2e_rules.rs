#[allow(dead_code)]
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use support::check::{manifests, read, repo};
use toml::{Table, Value};

const E2E_CRATES: [&str; 2] = ["e2e-proto", "e2e-host"];

fn dep_tables(doc: &Table) -> Vec<&Table> {
    let mut out: Vec<&Table> = ["dependencies", "build-dependencies"].iter().filter_map(|k| doc.get(*k)?.as_table()).collect();
    if let Some(targets) = doc.get("target").and_then(Value::as_table) {
        out.extend(targets.values().filter_map(|t| t.get("dependencies")?.as_table()));
    }
    out
}

#[test]
fn e2e_crates_are_only_optional_dependencies() {
    let mut errs = Vec::new();
    for m in manifests().iter().filter(|m| !E2E_CRATES.contains(&m.rule.as_str()) && m.rule != "layer-rules") {
        let doc: Table = read(&m.path).parse().expect("toml");
        for table in dep_tables(&doc) {
            for (key, v) in table {
                let name = v.get("package").and_then(Value::as_str).unwrap_or(key);
                if E2E_CRATES.contains(&name) && v.get("optional").and_then(Value::as_bool) != Some(true) {
                    errs.push(format!("{}: {name} phải optional = true, chỉ bật qua feature e2e", m.path.display()));
                }
            }
        }
    }
    assert!(errs.is_empty(), "\n{}", errs.join("\n"));
}

#[test]
fn e2e_feature_is_never_default() {
    let mut errs = Vec::new();
    for m in manifests() {
        let doc: Table = read(&m.path).parse().expect("toml");
        let Some(features) = doc.get("features").and_then(Value::as_table) else { continue };
        let default = features.get("default").and_then(Value::as_array).cloned().unwrap_or_default();
        for item in default {
            let s = item.as_str().unwrap_or("");
            if s == "e2e" || s.starts_with("e2e-") || s.contains("e2e-host/") {
                errs.push(format!("{}: feature e2e nằm trong default", m.path.display()));
            }
        }
    }
    assert!(errs.is_empty(), "\n{}", errs.join("\n"));
}

#[test]
fn e2e_host_binds_loopback_only() {
    let src = read(&repo().join("apps/core/crates/e2e-host/src/server.rs"));
    assert!(src.contains("[127, 0, 0, 1]"));
    assert!(!src.contains("0.0.0.0") && !src.contains("[0, 0, 0, 0]") && !src.contains("UNSPECIFIED"));
}

const GUARD_PENDING: [&str; 0] = [];

fn native_manifests() -> Vec<PathBuf> {
    let root = repo();
    let mut out: Vec<PathBuf> = manifests().into_iter().map(|m| m.path).collect();
    for entry in fs::read_dir(root.join("apps")).expect("apps").flatten() {
        let p = entry.path().join("Cargo.toml");
        if p.exists() {
            out.push(p);
        }
    }
    out.sort();
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().and_then(|n| n.to_str()) != Some("target") {
                rust_files(&p, out);
            }
        } else if p.extension().and_then(|x| x.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

fn rel(root: &Path, dir: &Path) -> String {
    let r = dir.canonicalize().expect("dir");
    let base = root.canonicalize().expect("root");
    r.strip_prefix(base).expect("under root").to_string_lossy().replace('\\', "/")
}

fn has_guard(dir: &Path) -> bool {
    let mut files = vec![dir.join("build.rs")];
    rust_files(&dir.join("src"), &mut files);
    files.iter().filter(|f| f.exists()).any(|f| {
        let src = read(f);
        src.contains("compile_error!") && src.contains("e2e") && src.contains("ORRERY_CHANNEL")
    })
}

#[test]
fn native_apps_never_default_e2e() {
    let mut errs = Vec::new();
    for path in native_manifests() {
        let doc: Table = read(&path).parse().expect("toml");
        let Some(features) = doc.get("features").and_then(Value::as_table) else { continue };
        let mut seen = vec!["default".to_string()];
        let mut i = 0;
        while i < seen.len() {
            let items = features.get(&seen[i]).and_then(Value::as_array).cloned().unwrap_or_default();
            i += 1;
            for item in items {
                let s = item.as_str().unwrap_or("").to_string();
                if s == "e2e" || s.contains("e2e-host") || s.contains("e2e-proto") {
                    errs.push(format!("{}: default kéo theo e2e qua {s}", path.display()));
                } else if features.contains_key(&s) && !seen.contains(&s) {
                    seen.push(s);
                }
            }
        }
    }
    assert!(errs.is_empty(), "\n{}", errs.join("\n"));
}

#[test]
fn crates_with_e2e_feature_have_release_channel_guard() {
    let root = repo();
    let mut errs = Vec::new();
    for path in native_manifests() {
        let doc: Table = read(&path).parse().expect("toml");
        let exposes = doc.get("features").and_then(Value::as_table).is_some_and(|f| f.contains_key("e2e"));
        let is_host = path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("e2e-host");
        if !exposes || is_host {
            continue;
        }
        let dir = path.parent().expect("dir");
        let name = rel(&root, dir);
        let guarded = has_guard(dir);
        let pending = GUARD_PENDING.contains(&name.as_str());
        if !guarded && !pending {
            errs.push(format!("{name}: thiếu compile_error! chặn feature e2e khi ORRERY_CHANNEL là preview / stable"));
        }
        if guarded && pending {
            errs.push(format!("{name}: đã có guard, bỏ khỏi GUARD_PENDING"));
        }
    }
    assert!(errs.is_empty(), "\n{}", errs.join("\n"));
}
