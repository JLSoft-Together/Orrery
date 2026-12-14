use super::parse::Status;
use serde_json::{json, Value};
use std::collections::HashMap;

const FILES_SHOWN: usize = 50;

fn num(e: &Value, k: &str) -> Option<f64> {
    e.get(k).and_then(Value::as_f64)
}

fn text(e: &Value, k: &str) -> Option<String> {
    e.get(k).and_then(Value::as_str).map(String::from)
}

fn list(e: &Value, k: &str) -> Vec<String> {
    e.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn trend(before: Option<f64>, after: Option<f64>, higher_is_worse: bool) -> &'static str {
    match (before, after) {
        (Some(b), Some(a)) if a == b => "same",
        (Some(b), Some(a)) => {
            if (a > b) == higher_is_worse {
                "worse"
            } else {
                "better"
            }
        }
        _ => "na",
    }
}

fn metric(id: &str, unit: &str, before: Option<f64>, after: Option<f64>, higher_is_worse: bool) -> Value {
    let delta = match (before, after) {
        (Some(b), Some(a)) => json!(a - b),
        _ => Value::Null,
    };
    json!({"id": id, "unit": unit, "before": before, "after": after, "delta": delta, "trend": trend(before, after, higher_is_worse)})
}

fn status_rank(e: &Value) -> Option<f64> {
    e.get("status").and_then(Value::as_str).map(|s| Status::from_id(s).rank() as f64)
}

fn sdk(e: &Value, k: &str) -> Option<f64> {
    text(e, k).and_then(|s| s.parse::<f64>().ok())
}

fn flag(e: &Value, k: &str) -> Option<f64> {
    e.get(k).and_then(Value::as_bool).map(|b| if b { 1.0 } else { 0.0 })
}

fn cert_row(a: &Value, b: &Value) -> Value {
    let (x, y) = (text(a, "certSha"), text(b, "certSha"));
    let t = match (&x, &y) {
        (Some(x), Some(y)) if x == y => "same",
        (Some(_), Some(_)) => "worse",
        _ => "na",
    };
    json!({"id": "cert", "unit": "text", "before": x, "after": y, "delta": Value::Null, "trend": t})
}

fn set_diff(before: &[String], after: &[String]) -> (Vec<String>, Vec<String>) {
    let added = after.iter().filter(|p| !before.contains(p)).cloned().collect();
    let removed = before.iter().filter(|p| !after.contains(p)).cloned().collect();
    (added, removed)
}

fn files_of(e: &Value) -> HashMap<String, (u64, u64)> {
    let mut m = HashMap::new();
    if let Some(a) = e.get("files").and_then(Value::as_array) {
        for f in a {
            if let Some(f) = f.as_array() {
                if let (Some(n), Some(c), Some(s)) = (f.first().and_then(Value::as_str), f.get(1).and_then(Value::as_u64), f.get(2).and_then(Value::as_u64)) {
                    m.insert(n.to_string(), (c, s));
                }
            }
        }
    }
    m
}

fn file_rows(m: &HashMap<String, (u64, u64)>, names: Vec<&String>) -> Vec<Value> {
    let mut v: Vec<(&String, (u64, u64))> = names.into_iter().map(|n| (n, m[n])).collect();
    v.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
    v.into_iter().take(FILES_SHOWN).map(|(n, (c, s))| json!({"name": n, "compressed": c, "size": s})).collect()
}

pub fn compare(a: &Value, b: &Value) -> Value {
    let (pa, pb) = (list(a, "permissions"), list(b, "permissions"));
    let (perm_added, perm_removed) = set_diff(&pa, &pb);
    let (ta, tb) = (list(a, "testAds"), list(b, "testAds"));
    let rows = vec![
        metric("fileSize", "bytes", num(a, "fileSize"), num(b, "fileSize"), true),
        metric("compressed", "bytes", num(a, "compressed"), num(b, "compressed"), true),
        metric("size", "bytes", num(a, "size"), num(b, "size"), true),
        metric("dexMethods", "count", num(a, "dexMethods"), num(b, "dexMethods"), true),
        metric("permissions", "count", a.get("permissions").map(|_| pa.len() as f64), b.get("permissions").map(|_| pb.len() as f64), true),
        metric("testAds", "count", a.get("testAds").map(|_| ta.len() as f64), b.get("testAds").map(|_| tb.len() as f64), true),
        metric("debuggable", "flag", flag(a, "debuggable"), flag(b, "debuggable"), true),
        metric("targetSdk", "sdk", sdk(a, "targetSdk"), sdk(b, "targetSdk"), false),
        metric("minSdk", "sdk", sdk(a, "minSdk"), sdk(b, "minSdk"), true),
        metric("status", "status", status_rank(a), status_rank(b), true),
        cert_row(a, b),
    ];
    let (fa, fb) = (files_of(a), files_of(b));
    let mut new_names: Vec<&String> = fb.keys().filter(|k| !fa.contains_key(*k)).collect();
    let mut gone: Vec<&String> = fa.keys().filter(|k| !fb.contains_key(*k)).collect();
    new_names.sort();
    gone.sort();
    let (added_count, removed_count) = (new_names.len(), gone.len());
    let manifest = json!({
        "versionName": [text(a, "versionName"), text(b, "versionName")],
        "versionCode": [text(a, "versionCode"), text(b, "versionCode")],
        "applicationId": [text(a, "applicationId"), text(b, "applicationId")],
        "permissionsAdded": perm_added,
        "permissionsRemoved": perm_removed,
        "testAdsBefore": ta,
        "testAdsAfter": tb,
    });
    json!({
        "rows": rows,
        "manifest": manifest,
        "added": file_rows(&fb, new_names),
        "removed": file_rows(&fa, gone),
        "addedCount": added_count,
        "removedCount": removed_count,
        "filesPartial": a["filesTruncated"] == json!(true) || b["filesTruncated"] == json!(true),
    })
}

pub fn same_machine(a: &Value, b: &Value) -> bool {
    match (text(a, "machine"), text(b, "machine")) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row<'a>(v: &'a Value, id: &str) -> &'a Value {
        v["rows"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap()
    }

    #[test]
    fn size_up_is_worse_and_missing_is_na() {
        let a = json!({"fileSize": 100, "dexMethods": 50, "permissions": ["A"], "targetSdk": "35", "status": "ok", "machine": "m", "files": [["a",1,1],["b",2,2]], "certSha": "X"});
        let b = json!({"fileSize": 120, "permissions": ["A", "B"], "targetSdk": "34", "status": "fail", "machine": "m", "files": [["a",1,1],["c",9,9]], "certSha": "Y"});
        let d = compare(&a, &b);
        assert_eq!(row(&d, "fileSize")["trend"], "worse");
        assert_eq!(row(&d, "fileSize")["delta"], 20.0);
        assert_eq!(row(&d, "dexMethods")["trend"], "na");
        assert_eq!(row(&d, "dexMethods")["after"], Value::Null);
        assert_eq!(row(&d, "permissions")["trend"], "worse");
        assert_eq!(row(&d, "targetSdk")["trend"], "worse");
        assert_eq!(row(&d, "status")["trend"], "worse");
        assert_eq!(row(&d, "cert")["trend"], "worse");
        assert_eq!(d["manifest"]["permissionsAdded"], json!(["B"]));
        assert_eq!(d["added"][0]["name"], "c");
        assert_eq!(d["removed"][0]["name"], "b");
        assert_eq!(d["addedCount"], 1);
    }

    #[test]
    fn smaller_and_equal() {
        let a = json!({"fileSize": 100, "debuggable": true, "status": "warn"});
        let b = json!({"fileSize": 90, "debuggable": false, "status": "warn"});
        let d = compare(&a, &b);
        assert_eq!(row(&d, "fileSize")["trend"], "better");
        assert_eq!(row(&d, "debuggable")["trend"], "better");
        assert_eq!(row(&d, "status")["trend"], "same");
        assert_eq!(row(&d, "cert")["trend"], "na");
    }

    #[test]
    fn machine_must_match() {
        assert!(same_machine(&json!({"machine": "m"}), &json!({"machine": "m"})));
        assert!(!same_machine(&json!({"machine": "m"}), &json!({"machine": "n"})));
        assert!(!same_machine(&json!({}), &json!({})));
    }
}
