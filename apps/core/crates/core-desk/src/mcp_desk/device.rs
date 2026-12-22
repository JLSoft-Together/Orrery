use super::deps::Deps;
use super::shot::pick_device;
use serde_json::{json, Value};

pub const TOOLS: [&str; 6] = ["device_ui_tree", "device_ui_tap", "device_input", "device_clipboard", "device_screen", "device_batch"];

pub fn run(d: &dyn Deps, tool: &str, call: &Value) -> Value {
    let picked = match pick_device(d, call, true) {
        Ok(p) => p,
        Err(r) => {
            let mut out = json!({"ok": false, "error": r.code});
            if let Some(list) = r.devices {
                out["devices"] = json!(list);
            }
            return out;
        }
    };
    let mut op = call["request"].clone();
    if !op.is_object() {
        return json!({"ok": false, "error": "invalid"});
    }
    op["serial"] = json!(picked.serial);
    op["from"] = call["from"].clone();
    let mut out = d.device(&op);
    if !out.is_object() {
        return json!({"ok": false, "error": "failed"});
    }
    out["tool"] = json!(tool);
    out["serial"] = json!(picked.serial);
    out["name"] = json!(picked.name);
    out
}
