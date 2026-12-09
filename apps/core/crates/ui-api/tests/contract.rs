use core_desk::{Desk, DeskEnv};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use ui_api::cmdhist::CmdHistEntry;

fn fixture(name: &str) -> (Value, Value) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contract").join(name);
    let v: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    (v["args"].clone(), v["output"].clone())
}

fn same(a: &Value, b: &Value, path: &str, out: &mut Vec<String>) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            if x.as_f64() != y.as_f64() {
                out.push(format!("{path}: {x} != {y}"));
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                out.push(format!("{path}: len {} != {}", x.len(), y.len()));
            }
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                same(p, q, &format!("{path}[{i}]"), out);
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().filter(|k| !y.contains_key(*k)) {
                out.push(format!("{path}.{k}: dropped"));
            }
            for k in y.keys().filter(|k| !x.contains_key(*k)) {
                out.push(format!("{path}.{k}: added"));
            }
            for (k, p) in x {
                if let Some(q) = y.get(k) {
                    same(p, q, &format!("{path}.{k}"), out);
                }
            }
        }
        _ => {
            if a != b {
                out.push(format!("{path}: {a} != {b}"));
            }
        }
    }
}

fn roundtrip<T: DeserializeOwned + Serialize>(output: &Value) -> Vec<String> {
    let typed: T = serde_json::from_value(output.clone()).unwrap();
    let back = serde_json::to_value(typed).unwrap();
    let mut diffs = Vec::new();
    same(output, &back, "$", &mut diffs);
    diffs
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ui-api-contract-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn stamp_free(mut v: Value) -> Value {
    if let Some(list) = v.as_array_mut() {
        for e in list {
            if e["at"].as_u64().is_some_and(|at| at > 1_000_000_000_000) {
                e["at"] = json!(0);
            }
        }
    }
    v
}

fn project() -> &'static str {
    if cfg!(windows) {
        "C:\\work\\app"
    } else {
        "/work/app"
    }
}

fn old_desk(dir: &Path) -> Desk {
    let env = DeskEnv { data_dir: dir.to_path_buf(), ..DeskEnv::default() };
    let mut desk = Desk::new();
    core_desk::cmdhist::register(&mut desk, &env);
    desk
}

fn typed_desk(dir: &Path) -> Desk {
    let env = DeskEnv { data_dir: dir.to_path_buf(), ..DeskEnv::default() };
    let mut desk = Desk::new();
    ui_api::cmdhist::register(&mut desk, &env);
    desk
}

#[test]
fn cmdhist_list_output_roundtrips_through_the_typed_response() {
    let (args, output) = fixture("ccm_cmdhist-list.json");
    assert!(args.is_array());
    assert_eq!(roundtrip::<Vec<CmdHistEntry>>(&output), Vec::<String>::new());
}

#[test]
fn cmdhist_add_output_roundtrips_through_the_typed_response() {
    let (args, output) = fixture("ccm_cmdhist-add.json");
    assert!(args.is_array());
    assert_eq!(roundtrip::<bool>(&output), Vec::<String>::new());
}

#[test]
fn same_reports_dropped_added_and_numeric_drift() {
    let mut d = Vec::new();
    same(&json!({"a": 1, "b": 2}), &json!({"a": 1.5, "c": 3}), "$", &mut d);
    d.sort();
    assert_eq!(d, vec!["$.a: 1 != 1.5", "$.b: dropped", "$.c: added"]);
}

#[test]
fn typed_handlers_answer_exactly_like_the_old_ones() {
    let (old_dir, new_dir) = (tmp("old"), tmp("new"));
    let (old, new) = (old_desk(&old_dir), typed_desk(&new_dir));
    let p = project();
    let calls: Vec<(&str, Value)> = vec![
        ("ccm:cmdhist-add", json!([p, {"cmd": "git status", "code": 0, "ms": 12, "at": 1}])),
        ("ccm:cmdhist-add", json!([p, {"cmd": "npm run build", "code": 2, "ms": 12.0, "at": 2}])),
        ("ccm:cmdhist-add", json!([p, {"cmd": "npm run build", "code": 0, "ms": 3, "at": 3}])),
        ("ccm:cmdhist-add", json!([p, {"cmd": "  ", "code": 0, "at": 4}])),
        ("ccm:cmdhist-add", json!([p, {"cmd": "x", "code": "bad"}])),
        ("ccm:cmdhist-add", json!([p, {"cmd": "x", "code": 0, "ms": -1, "at": 1.5}])),
        ("ccm:cmdhist-add", json!([p])),
        ("ccm:cmdhist-add", json!(["relative", {"cmd": "x", "code": 0}])),
        ("ccm:cmdhist-add", json!([7, {"cmd": "x", "code": 0}])),
        ("ccm:cmdhist-add", json!(null)),
        ("ccm:cmdhist-add", json!([p, {"cmd": "curl -H 'Authorization: Bearer abcdefghijklmnop' x", "code": 1, "ms": 1, "at": 9}])),
        ("ccm:cmdhist-list", json!([p])),
        ("ccm:cmdhist-list", json!(["relative"])),
        ("ccm:cmdhist-list", json!([])),
        ("ccm:cmdhist-list", json!(p)),
    ];
    for (channel, args) in calls {
        let (a, b) = (old.dispatch(channel, args.clone()), new.dispatch(channel, args.clone()));
        let (a, b) = (stamp_free(a.unwrap()), stamp_free(b.unwrap()));
        let mut diffs = Vec::new();
        same(&a, &b, "$", &mut diffs);
        assert!(diffs.is_empty(), "{channel} {args}: {diffs:?}");
    }
    let _ = std::fs::remove_dir_all(&old_dir);
    let _ = std::fs::remove_dir_all(&new_dir);
}

#[test]
fn list_output_never_leaks_masked_secrets() {
    let dir = tmp("secret");
    let desk = typed_desk(&dir);
    let p = project();
    desk.dispatch("ccm:cmdhist-add", json!([p, {"cmd": "curl -H 'Authorization: Bearer abcdefghijklmnop' x", "code": 0, "at": 1}])).unwrap();
    let text = desk.dispatch("ccm:cmdhist-list", json!([p])).unwrap().to_string();
    assert!(!text.contains("abcdefghijklmnop"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}
