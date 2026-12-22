use super::parse_desk::parse_mcp_desk_result;
use super::tests_tools::{call, is_error, text, Fake};
use serde_json::{json, Value};

fn host(raw: Value) -> Fake {
    Fake::with_desk(Box::new(move |c| parse_mcp_desk_result(&raw, c["tool"].as_str().unwrap_or(""))))
}

fn ok(more: Value) -> Value {
    let mut v = json!({"ok": true, "serial": "S1", "name": "Pixel", "via": "agent"});
    v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    v
}

#[test]
fn tree_lists_elements_and_drops_password_text() {
    let nodes = json!([{"path": "0.1", "cls": "Button", "id": "ok", "text": "OK\u{202e}\nnow", "bounds": [0, 1, 2, 3], "clickable": true, "extra": 1}, {"path": "0.2", "cls": "EditText", "text": "hunter2", "bounds": [0, 0, 1, 1], "password": true}, {"path": "0.3"}]);
    let h = host(ok(json!({"nodes": nodes, "total": 9, "truncated": true, "package": "com.a"})));
    let r = call(&h, "device_ui_tree", json!({"interactive": true, "maxNodes": 5}));
    assert!(!is_error(&r));
    assert!(text(&r).starts_with("Screen of \"Pixel\" (S1): 2 of 9 elements, package com.a.\n- 0.1 Button #ok text \"OK now\" [0,1,2,3] clickable\n- 0.2 EditText"), "{}", text(&r));
    assert!(!r.to_string().contains("hunter2") && !r.to_string().contains("extra"));
    assert_eq!(h.calls.lock().unwrap()[0], json!({"tool": "device_ui_tree", "request": {"op": "tree", "maxNodes": 5, "interactive": true}}));
    assert_eq!(h.takes.lock().unwrap()[0], ("device-tree".to_string(), 60, 60_000));
    assert!(is_error(&call(&h, "device_ui_tree", json!({"maxNodes": 501}))));
    assert!(is_error(&call(&h, "device_ui_tree", json!({"serial": "-s x"}))));
    assert_eq!(h.calls.lock().unwrap().len(), 1);
}

#[test]
fn input_tools_check_arguments_before_asking() {
    let h = host(ok(json!({"x": 5, "y": 6})));
    for (tool, args) in [
        ("device_input", json!({"type": "tap", "x": 1})),
        ("device_input", json!({"type": "key", "key": "launch missiles"})),
        ("device_input", json!({"type": "text", "text": ""})),
        ("device_input", json!({"type": "wait"})),
        ("device_input", json!({"type": "shell", "text": "id"})),
        ("device_ui_tap", json!({})),
        ("device_ui_tap", json!({"text": 5})),
        ("device_clipboard", json!({"action": "set"})),
        ("device_screen", json!({"state": "toggle"})),
        ("device_batch", json!({"steps": []})),
        ("device_batch", json!({"steps": vec![json!({"type": "wait"}); 21]})),
    ] {
        let r = call(&h, tool, args.clone());
        assert!(is_error(&r), "{tool} {args}");
        assert_eq!(r["structuredContent"]["error"], "invalid");
    }
    assert!(h.calls.lock().unwrap().is_empty() && h.takes.lock().unwrap().is_empty());
    assert_eq!(text(&call(&h, "device_ui_tap", json!({"text": "OK", "serial": "S1"}))), "Tapped the element at 5,6 on \"Pixel\" (S1).");
    assert_eq!(h.calls.lock().unwrap()[0], json!({"tool": "device_ui_tap", "request": {"op": "act", "action": {"type": "tap_node", "node": {"text": "OK"}, "long": false}}, "serial": "S1"}));
    assert_eq!(text(&call(&h, "device_input", json!({"type": "text", "text": "secret words"}))), "Sent text to \"Pixel\" (S1).");
    assert_eq!(text(&call(&h, "device_screen", json!({"state": "off"}))), "The display of \"Pixel\" (S1) is off; the device keeps running.");
}

#[test]
fn refusals_say_what_happened() {
    let r = call(&host(json!({"ok": false, "error": "input-off"})), "device_input", json!({"type": "key", "key": "back"}));
    assert!(is_error(&r) && text(&r).starts_with("The user turned off"));
    let r = call(&host(json!({"ok": false, "error": "not-confirmed"})), "device_input", json!({"type": "tap", "x": 1, "y": 1}));
    assert!(text(&r).contains("It was not sent again"));
    let r = call(&host(json!({"ok": false, "error": "several", "devices": [{"serial": "A", "name": "One"}, {"serial": "B", "name": "Two"}]})), "device_screen", json!({"state": "on"}));
    assert!(text(&r).ends_with("Connected: A (\"One\"), B (\"Two\")"));
    let r = call(&host(json!({"ok": false, "error": "node-missing", "done": 1, "steps": 3, "failed": "tap_node"})), "device_batch", json!({"steps": [{"type": "wait"}]}));
    assert!(text(&r).starts_with("Step 2 of 3 (tap_node) failed: No element") && text(&r).ends_with("The 1 earlier steps were done; do not repeat them."), "{}", text(&r));
    let r = call(&host(json!({"ok": false, "error": "/Users/a secret"})), "device_ui_tree", json!({}));
    assert_eq!(r["structuredContent"], json!({"ok": false, "error": "failed"}));
    let mut h = host(ok(json!({})));
    h.allow = false;
    let r = call(&h, "device_screen", json!({"state": "on"}));
    assert_eq!(r["structuredContent"]["error"], "rate");
    assert!(h.calls.lock().unwrap().is_empty());
}

#[test]
fn clipboard_and_batch_answers() {
    let r = call(&host(ok(json!({"text": "a\nb", "truncated": false}))), "device_clipboard", json!({"action": "get"}));
    assert_eq!(text(&r), "Clipboard of \"Pixel\" (S1):\na\nb");
    let r = call(&host(ok(json!({"text": null}))), "device_clipboard", json!({"action": "get"}));
    assert_eq!(text(&r), "The clipboard of \"Pixel\" (S1) is empty.");
    let tree = json!({"ok": true, "package": "p", "nodes": [], "total": 0});
    let r = call(&host(ok(json!({"done": 1, "steps": 1, "tree": tree}))), "device_batch", json!({"steps": [{"type": "wait"}], "tree": true}));
    assert_eq!(text(&r), "Did all 1 steps on \"Pixel\" (S1).\n0 of 0 elements, package p.");
}

#[test]
fn no_device_tool_offers_a_shell_and_input_tools_say_so() {
    let defs = super::defs::tool_defs();
    let device: Vec<&Value> = defs.iter().filter(|t| t["name"].as_str().is_some_and(|n| n.starts_with("device_"))).collect();
    assert_eq!(device.len(), 7);
    for t in &device {
        let s = t["inputSchema"].to_string();
        assert!(!s.contains("\"cmd\"") && !s.contains("shell"), "{}", t["name"]);
        if t["name"] != "device_screenshot" {
            assert!(t["description"].as_str().unwrap().contains("jin-tools"));
        }
    }
}
