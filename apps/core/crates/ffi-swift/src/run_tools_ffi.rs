use core_vm::run::lib_versions::{depfile_kind, lib_page, lib_rows, parse_dep_file, queries_of, upgrade_prompt, vuln_map, vuln_queries_of, worst_severity, Dep, LibLookup, LibVulnLookup};
use serde_json::{json, Value};

fn typed<T: serde::de::DeserializeOwned>(text: &str) -> Vec<T> {
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    list.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect()
}

#[uniffi::export]
pub fn libs_scan(file_name: String, text: String) -> Option<String> {
    let kind = depfile_kind(&file_name)?;
    let deps = parse_dep_file(kind, &text);
    Some(json!({"deps": deps, "queries": queries_of(&deps), "vulnQueries": vuln_queries_of(&deps)}).to_string())
}

#[uniffi::export]
pub fn libs_report(path: String, deps_json: String, lookups_json: String, vulns_json: String) -> String {
    let deps: Vec<Dep> = typed(&deps_json);
    let lookups: Vec<LibLookup> = typed(&lookups_json);
    let vulns: Vec<LibVulnLookup> = typed(&vulns_json);
    let map = vuln_map(Some(&vulns));
    let rows = lib_rows(&deps, (!lookups.is_empty()).then_some(lookups.as_slice()));
    let out: Vec<Value> = rows
        .iter()
        .map(|r| {
            let found = map.get(&format!("{}:{}@{}", r.dep.eco, r.dep.name, r.dep.current)).filter(|l| l.ok).and_then(|l| l.vulns.as_ref()).filter(|v| !v.is_empty());
            let registry = r.lookup.as_ref().and_then(|l| l.rest.get("registry")).and_then(Value::as_str);
            json!({
                "name": r.dep.name, "section": r.dep.section, "current": r.dep.current, "latest": r.latest, "status": r.status, "bump": r.bump,
                "vulns": found.map_or(0, Vec::len), "worst": found.and_then(|v| worst_severity(v.iter().map(|x| x.severity))),
                "page": lib_page(&r.dep.eco, &r.dep.name, registry),
            })
        })
        .collect();
    json!({"rows": out, "prompt": upgrade_prompt(&path, &rows, &map)}).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pubspec_is_scanned_then_reported_with_vulns() {
        let scan: Value = serde_json::from_str(&libs_scan("pubspec.yaml".into(), "dependencies:\n  http: ^1.0.0\n".into()).unwrap()).unwrap();
        assert_eq!(scan["queries"][0]["name"], "http");
        let report: Value = serde_json::from_str(&libs_report(
            "/p/pubspec.yaml".into(),
            scan["deps"].to_string(),
            r#"[{"eco":"pub","name":"http","ok":true,"stable":"2.0.0","registry":"pub"},null]"#.into(),
            r#"[{"eco":"pub","name":"http","version":"1.0.0","ok":true,"vulns":[{"id":"G1","severity":"high","summary":"s"}]}]"#.into(),
        ))
        .unwrap();
        assert_eq!((report["rows"][0]["latest"].as_str(), report["rows"][0]["status"].as_str(), report["rows"][0]["vulns"].as_i64(), report["rows"][0]["worst"].as_str()), (Some("2.0.0"), Some("outdated"), Some(1), Some("high")));
        assert!(report["prompt"].as_str().is_some_and(|p| p.contains("SECURITY")));
    }

    #[test]
    fn unknown_files_are_refused_and_broken_json_gives_no_rows() {
        assert!(libs_scan("readme.md".into(), String::new()).is_none());
        let report: Value = serde_json::from_str(&libs_report("p".into(), "x".into(), "y".into(), "z".into())).unwrap();
        assert_eq!(report["rows"].as_array().map(Vec::len), Some(0));
    }
}
