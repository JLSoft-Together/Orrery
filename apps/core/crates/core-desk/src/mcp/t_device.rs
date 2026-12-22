use super::host::{none, tool_result, Args, ToolHost};
use super::parse_run::is_mcp_run_id;
use super::t_common::str_of;
use super::t_desk::desk_call;
use super::text::quote;
use crate::devices::agent::{action, actions, Action, BATCH_MAX, CLIP_MAX, TEXT_MAX};
use serde_json::{json, Map, Value};

pub const RATE_MS: u64 = 60_000;
pub const TREE_RATE_MAX: usize = 60;
pub const INPUT_RATE_MAX: usize = 120;
pub const CLIP_RATE_MAX: usize = 20;
pub const SCREEN_RATE_MAX: usize = 10;
pub const BATCH_RATE_MAX: usize = 30;
const NODES_MAX: u64 = 500;
const NODE_KEYS: [&str; 8] = ["path", "text", "textContains", "id", "desc", "descContains", "cls", "index"];

fn error_text(code: &str) -> &'static str {
    match code {
        "rate" => "Too many device requests of this kind from this session in the last minute; wait a little.",
        "unavailable" => "Orrery gave no answer for the device. If you sent input, look at the screen before you repeat it.",
        "adb-missing" => "adb was not found; the Android SDK is not set up.",
        "no-device" => "No Android device is connected over adb.",
        "several" => "More than one device is connected; pass serial.",
        "not-connected" => "That device is not connected and ready.",
        "input-off" => "The user turned off \"Let agents tap and type on devices\" in Orrery Settings, so nothing was sent or read. Ask the user; do not work around it.",
        "needs-agent" => "This needs the Orrery device agent, which could not start on that device. Nothing was sent.",
        "unsupported" => "That device does not support this action.",
        "text-needs-agent" => "The device agent is not available and adb can only type plain ASCII text, so nothing was typed.",
        "not-confirmed" => "The action was sent but the device did not confirm it. It was not sent again: look at the screen before you repeat it.",
        "input-failed" => "The device reported that the action failed.",
        "node-missing" => "No element on the screen matches. Read device_ui_tree again; the screen may have changed.",
        "node-hidden" => "The matching element is disabled or outside the visible screen; scroll first.",
        "tree-failed" => "The device returned no UI tree.",
        "secure" => "The app on screen blocks reading its content.",
        "timeout" => "The device did not answer in time.",
        "invalid" => "Orrery rejected the arguments.",
        _ => "Orrery could not complete the device request.",
    }
}

fn arg_fail(text: &str) -> Value {
    tool_result(text, json!({"ok": false, "error": "invalid"}), true)
}

fn refused(res: &Value) -> Value {
    let mut text = error_text(str_of(res, "error")).to_string();
    if let Some(done) = res["done"].as_u64() {
        text = format!("Step {} of {} ({}) failed: {text} The {done} earlier steps were done; do not repeat them.", done + 1, res["steps"], str_of(res, "failed"));
    }
    if let Some(list) = res["devices"].as_array().filter(|l| !l.is_empty()) {
        let names: Vec<String> = list.iter().map(|d| format!("{} ({})", str_of(d, "serial"), quote(str_of(d, "name")))).collect();
        text.push_str(&format!("\nConnected: {}", names.join(", ")));
    }
    tool_result(&text, res.clone(), true)
}

fn ask(host: &dyn ToolHost, args: &Args, tool: &str, rate: (&str, usize), request: Value) -> Result<Value, Value> {
    let serial = args.get("serial");
    if !none(serial) && !is_mcp_run_id(serial) {
        return Err(arg_fail("serial must be an adb serial from run_status."));
    }
    if !host.take(rate.0, rate.1, RATE_MS) {
        return Err(refused(&json!({"ok": false, "error": "rate"})));
    }
    let mut call = json!({"tool": tool, "request": request});
    if let Some(s) = serial.and_then(Value::as_str) {
        call["serial"] = json!(s);
    }
    let res = desk_call(host, call).unwrap_or_else(|| json!({"ok": false, "error": "unavailable"}));
    if res["ok"] != json!(true) {
        return Err(refused(&res));
    }
    if str_of(&res, "tool") != tool {
        return Err(refused(&json!({"ok": false, "error": "failed"})));
    }
    Ok(res)
}

fn on(res: &Value) -> String {
    format!("{} ({})", quote(str_of(res, "name")), str_of(res, "serial"))
}

fn tree_text(t: &Value) -> String {
    let empty = Vec::new();
    let nodes = t["nodes"].as_array().unwrap_or(&empty);
    let mut lines = vec![format!("{} of {} elements, package {}.", nodes.len(), t["total"], str_of(t, "package"))];
    for n in nodes {
        let mut l = format!("- {} {}", str_of(n, "path"), str_of(n, "cls"));
        for (k, pre) in [("id", "#"), ("text", "text "), ("desc", "desc ")] {
            let v = str_of(n, k);
            if !v.is_empty() {
                l.push_str(&if k == "id" { format!(" {pre}{v}") } else { format!(" {pre}{}", quote(v)) });
            }
        }
        l.push_str(&format!(" {}", n["bounds"]));
        for k in ["clickable", "longClickable", "scrollable", "checked", "focused", "selected", "disabled", "password"] {
            if n[k] == json!(true) {
                l.push_str(&format!(" {k}"));
            }
        }
        lines.push(l);
    }
    if t["truncated"] == json!(true) {
        lines.push("More elements were left out; raise maxNodes or set interactive.".into());
    }
    lines.join("\n")
}

fn tree_args(args: &Args, out: &mut Value) -> Result<(), Value> {
    match args.get("maxNodes") {
        None | Some(Value::Null) => {}
        Some(n) if n.as_u64().is_some_and(|n| (1..=NODES_MAX).contains(&n)) => out["maxNodes"] = n.clone(),
        Some(_) => return Err(arg_fail("maxNodes must be a whole number from 1 to 500.")),
    }
    match args.get("interactive") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => out["interactive"] = json!(b),
        Some(_) => return Err(arg_fail("interactive must be true or false.")),
    }
    Ok(())
}

fn finish(r: Result<Value, Value>, text: impl FnOnce(&Value) -> String) -> Value {
    match r {
        Ok(res) => tool_result(&text(&res), res, false),
        Err(e) => e,
    }
}

pub fn ui_tree(args: &Args, host: &dyn ToolHost) -> Value {
    let mut req = json!({"op": "tree"});
    if let Err(e) = tree_args(args, &mut req) {
        return e;
    }
    finish(ask(host, args, "device_ui_tree", ("device-tree", TREE_RATE_MAX), req), |r| format!("Screen of {}: {}", on(r), tree_text(r)))
}

pub fn ui_tap(args: &Args, host: &dyn ToolHost) -> Value {
    let node: Map<String, Value> = NODE_KEYS.iter().filter_map(|k| args.get(*k).filter(|v| !v.is_null()).map(|v| (k.to_string(), v.clone()))).collect();
    let step = json!({"type": "tap_node", "node": node, "long": args.get("long") == Some(&json!(true))});
    if action(&step).is_none() {
        return arg_fail("Give at least one of path, text, textContains, id, desc, descContains, cls (strings of at most 500 characters); index is 0 to 100.");
    }
    finish(ask(host, args, "device_ui_tap", ("device-input", INPUT_RATE_MAX), json!({"op": "act", "action": step})), |r| format!("Tapped the element at {},{} on {}.", r["x"], r["y"], on(r)))
}

pub fn input(args: &Args, host: &dyn ToolHost) -> Value {
    let step = json!({"type": args.get("type"), "x": args.get("x"), "y": args.get("y"), "x2": args.get("x2"), "y2": args.get("y2"), "ms": args.get("ms"), "key": args.get("key"), "text": args.get("text")});
    match action(&step) {
        Some(Action::Do(_)) => {}
        _ => return arg_fail(&format!("type must be tap, long_press (x, y), swipe (x, y, x2, y2), key (key) or text (text, at most {TEXT_MAX} characters); ms is at most 5000.")),
    }
    let kind = str_of(&step, "type").to_string();
    finish(ask(host, args, "device_input", ("device-input", INPUT_RATE_MAX), json!({"op": "act", "action": step})), |r| format!("Sent {kind} to {}.", on(r)))
}

pub fn clipboard(args: &Args, host: &dyn ToolHost) -> Value {
    let paste = args.get("paste") == Some(&json!(true));
    let (req, set) = match (args.get("action").and_then(Value::as_str), args.get("text")) {
        (Some("get"), None | Some(Value::Null)) => (json!({"op": "clipboard_get"}), false),
        (Some("set"), Some(Value::String(t))) if t.chars().count() <= CLIP_MAX && !t.contains('\0') => (json!({"op": "clipboard_set", "text": t, "paste": paste}), true),
        _ => return arg_fail(&format!("action must be get, or set with text (at most {CLIP_MAX} characters).")),
    };
    finish(ask(host, args, "device_clipboard", ("device-clipboard", CLIP_RATE_MAX), req), |r| match (set, r["text"].as_str()) {
        (true, _) if paste => format!("Set the clipboard of {} and pasted it.", on(r)),
        (true, _) => format!("Set the clipboard of {}.", on(r)),
        (false, Some(t)) => format!("Clipboard of {}{}:\n{t}", on(r), if r["truncated"] == json!(true) { " (cut)" } else { "" }),
        (false, None) => format!("The clipboard of {} is empty.", on(r)),
    })
}

pub fn screen(args: &Args, host: &dyn ToolHost) -> Value {
    let on_ = match args.get("state").and_then(Value::as_str) {
        Some("on") => true,
        Some("off") => false,
        _ => return arg_fail("state must be on or off."),
    };
    finish(ask(host, args, "device_screen", ("device-screen", SCREEN_RATE_MAX), json!({"op": "screen", "on": on_})), |r| format!("The display of {} is {}.", on(r), if on_ { "on" } else { "off; the device keeps running" }))
}

pub fn batch(args: &Args, host: &dyn ToolHost) -> Value {
    let steps = args.get("steps").cloned().unwrap_or(Value::Null);
    if actions(&steps).is_none() {
        return arg_fail(&format!("steps must be a list of 1 to {BATCH_MAX} valid steps; see the tool schema."));
    }
    let mut req = json!({"op": "batch", "steps": steps, "tree": args.get("tree") == Some(&json!(true))});
    if let Err(e) = tree_args(args, &mut req) {
        return e;
    }
    finish(ask(host, args, "device_batch", ("device-batch", BATCH_RATE_MAX), req), |r| {
        let head = format!("Did all {} steps on {}.", r["done"], on(r));
        match r.get("tree") {
            Some(t) if t["error"].is_string() => format!("{head}\n{}", error_text(str_of(t, "error"))),
            Some(t) if t.is_object() => format!("{head}\n{}", tree_text(t)),
            _ => head,
        }
    })
}
