#![allow(dead_code)]
use serde_json::Value;
use std::collections::BTreeMap;
use ui_base::theme::color::parse_color;

pub fn golden(name: &str) -> Value {
    let path = format!("{}/tests/golden/{}.json", env!("CARGO_MANIFEST_DIR"), name);
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub fn close(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    match (parse_color(a), parse_color(b)) {
        (Some(x), Some(y)) => (0..3).all(|i| ((x.rgb[i] - y.rgb[i]) * 255.0).abs() <= 1.0 + 1e-9) && (x.a - y.a).abs() <= 0.003,
        _ => false,
    }
}

pub fn map(v: &Value) -> BTreeMap<String, String> {
    v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect()
}

pub fn assert_maps_close(label: &str, got: &BTreeMap<String, String>, want: &BTreeMap<String, String>) {
    assert_eq!(got.keys().collect::<Vec<_>>(), want.keys().collect::<Vec<_>>(), "{label} keys");
    for (k, w) in want {
        assert!(close(&got[k], w), "{label} {k}: got {} want {w}", got[k]);
    }
}
