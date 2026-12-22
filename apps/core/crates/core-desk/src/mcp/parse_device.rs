use super::parse_desk::{int, line};
use serde_json::{json, Map, Value};

pub const DEVICE_ERRORS: [&str; 20] = [
    "unavailable", "failed", "invalid", "timeout", "adb-missing", "no-device", "several", "not-connected", "denied", "input-off", "needs-agent", "unsupported", "text-needs-agent", "not-confirmed", "input-failed", "node-missing",
    "node-hidden", "tree-failed", "secure", "capture-failed",
];
const NODES_MAX: usize = 500;
const FLAGS: [&str; 9] = ["clickable", "longClickable", "scrollable", "checkable", "checked", "focused", "selected", "disabled", "password"];
const DEVICES_MAX: usize = 20;
const CLIP_MAX: usize = 20_000;

fn yes(v: Option<&Value>) -> bool {
    v == Some(&json!(true))
}

fn error_of(v: Option<&Value>) -> &str {
    v.and_then(Value::as_str).filter(|e| DEVICE_ERRORS.contains(e)).unwrap_or("failed")
}

fn node(v: &Value) -> Option<Value> {
    let o = v.as_object()?;
    let bounds: Vec<i64> = o.get("bounds")?.as_array()?.iter().filter_map(|n| int(Some(n), -1_000_000, 1_000_000)).collect();
    if bounds.len() != 4 {
        return None;
    }
    let mut out = json!({"path": line(o.get("path"), 1_000)?, "cls": line(o.get("cls"), 200).unwrap_or_default()});
    for k in ["id", "text", "desc"] {
        if let Some(t) = line(o.get(k), 500) {
            out[k] = json!(t);
        }
    }
    if yes(o.get("password")) {
        out.as_object_mut()?.remove("text");
    }
    out["bounds"] = json!(bounds);
    for k in FLAGS {
        if yes(o.get(k)) {
            out[k] = json!(true);
        }
    }
    Some(out)
}

fn tree(o: &Map<String, Value>) -> Option<Value> {
    let nodes: Vec<Value> = o.get("nodes")?.as_array()?.iter().take(NODES_MAX).filter_map(node).collect();
    Some(json!({"package": line(o.get("package"), 200).unwrap_or_default(), "total": int(o.get("total"), 0, 100_000).unwrap_or(nodes.len() as i64), "truncated": yes(o.get("truncated")), "nodes": nodes}))
}

fn merge(out: &mut Value, more: Value) {
    if let (Some(a), Value::Object(b)) = (out.as_object_mut(), more) {
        a.extend(b);
    }
}

pub fn parse_device(raw: &Value, tool: &str) -> Value {
    let failed = || json!({"ok": false, "error": "failed"});
    let Some(o) = raw.as_object() else { return failed() };
    if !yes(o.get("ok")) {
        let mut out = json!({"ok": false, "error": error_of(o.get("error"))});
        if let Some(list) = o.get("devices").and_then(Value::as_array) {
            out["devices"] = json!(list.iter().take(DEVICES_MAX).filter_map(|d| Some(json!({"serial": line(d.get("serial"), 128)?, "name": line(d.get("name"), 120).unwrap_or_default()}))).collect::<Vec<_>>());
        }
        if let (Some(done), Some(steps)) = (int(o.get("done"), 0, 1_000), int(o.get("steps"), 0, 1_000)) {
            merge(&mut out, json!({"done": done, "steps": steps, "failed": line(o.get("failed"), 40).unwrap_or_default()}));
        }
        return out;
    }
    let Some(serial) = line(o.get("serial"), 128) else { return failed() };
    let mut out = json!({"ok": true, "tool": tool, "serial": serial, "name": line(o.get("name"), 120).unwrap_or_default()});
    if let Some(via) = o.get("via").and_then(Value::as_str).filter(|v| ["agent", "adb", "none"].contains(v)) {
        out["via"] = json!(via);
    }
    match tool {
        "device_ui_tree" => match tree(o) {
            Some(t) => merge(&mut out, t),
            None => return failed(),
        },
        "device_ui_tap" => {
            for k in ["x", "y"] {
                if let Some(n) = int(o.get(k), 0, 100_000) {
                    out[k] = json!(n);
                }
            }
        }
        "device_clipboard" if o.contains_key("text") => {
            out["text"] = json!(o["text"].as_str().map(|t| t.chars().take(CLIP_MAX).collect::<String>()));
            out["truncated"] = json!(yes(o.get("truncated")));
        }
        "device_batch" => {
            let Some(done) = int(o.get("done"), 0, 1_000) else { return failed() };
            out["done"] = json!(done);
            if let Some(t) = o.get("tree").and_then(Value::as_object) {
                out["tree"] = if yes(t.get("ok")) { tree(t).unwrap_or(Value::Null) } else { json!({"error": error_of(t.get("error"))}) };
            }
        }
        _ => {}
    }
    out
}
