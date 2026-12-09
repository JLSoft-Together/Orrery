#[allow(dead_code)]
mod support;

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
