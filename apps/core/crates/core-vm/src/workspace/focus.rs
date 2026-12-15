use serde_json::Value;

pub const FOCUS_KEY: &str = "ccm.workspace.focusTabs";

pub fn parse_focus(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for s in list.iter().filter_map(Value::as_str) {
        if !out.iter().any(|x| x == s) {
            out.push(s.to_string());
        }
    }
    out
}

pub fn set_focus(set: &[String], key: &str, on: bool, live: &[String]) -> Vec<String> {
    let mut out: Vec<String> = set.iter().filter(|k| live.contains(k)).cloned().collect();
    if on && live.iter().any(|k| k == key) {
        if !out.iter().any(|k| k == key) {
            out.push(key.to_string());
        }
    } else {
        out.retain(|k| k != key);
    }
    out
}

pub fn serialize_focus(set: &[String]) -> String {
    serde_json::to_string(set).unwrap_or_else(|_| "[]".to_string())
}
