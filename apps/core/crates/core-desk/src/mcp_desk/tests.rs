use super::deps::Deps;
use super::desk::{run, Opts};
use super::scope::ProcRow;
use super::shot::screenshot;
use crate::resources::Target;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::path::PathBuf;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Default)]
struct Fake {
    report: Option<Value>,
    rows: Vec<ProcRow>,
    render: Option<Value>,
    shots: RefCell<Vec<String>>,
    kill: RefCell<Vec<(Vec<i64>, String, i64)>>,
    kill_result: Option<Value>,
    receive: i64,
    tg: RefCell<Value>,
    tg_report: Option<Value>,
    snapshot: Option<Value>,
    runs: Vec<Value>,
    cap: Option<Value>,
    active: bool,
    disk: Option<Value>,
    disk_calls: RefCell<Vec<Value>>,
}

impl Deps for Fake {
    fn render(&self, _f: &str, _d: &Value, _n: bool, _s: &str) -> Value {
        self.render.clone().unwrap_or(json!({"ok": false, "code": "unavailable"}))
    }
    fn write_shot(&self, _png: &[u8], name: &str) -> Option<String> {
        self.shots.borrow_mut().push(name.to_string());
        None
    }
    fn report(&self) -> Option<Value> {
        self.report.clone()
    }
    fn proc_rows(&self) -> Option<Vec<ProcRow>> {
        Some(self.rows.clone())
    }
    fn kill(&self, t: &[Target], pane: &str, port: i64) -> Value {
        self.kill.borrow_mut().push((t.iter().map(|x| x.pid).collect(), pane.to_string(), port));
        self.kill_result.clone().unwrap_or(json!({"ok": true, "killed": t.len()}))
    }
    fn confirm_receive(&self, _p: &str, _o: &str) -> i64 {
        self.receive
    }
    fn tg_available(&self) -> bool {
        !self.tg.borrow().is_null()
    }
    fn tg_state(&self) -> Value {
        self.tg.borrow().clone()
    }
    fn tg_set(&self, patch: Value) -> Value {
        let mut s = self.tg.borrow_mut();
        for (k, v) in patch.as_object().unwrap() {
            s[k.as_str()] = v.clone();
        }
        json!({"ok": true})
    }
    fn tg_route_for(&self, cwd: &str) -> Value {
        if cwd.ends_with("routed") { json!({"label": "x"}) } else { Value::Null }
    }
    fn tg_report(&self, _b: Value) -> Value {
        self.tg_report.clone().unwrap_or(json!({"ok": false, "error": "network"}))
    }
    fn snapshot(&self) -> Option<Value> {
        self.snapshot.clone()
    }
    fn screencap(&self, _s: &str, _limit_ms: u64) -> Value {
        self.cap.clone().unwrap_or(json!({"ok": false, "error": "x"}))
    }
    fn runs(&self) -> Vec<Value> {
        self.runs.clone()
    }
    fn capture_active(&self) -> bool {
        self.active
    }
    fn disk(&self, call: &Value) -> Value {
        self.disk_calls.borrow_mut().push(call.clone());
        self.disk.clone().unwrap_or(json!({"ok": false, "error": "unavailable"}))
    }
}

fn opts() -> Opts {
    Opts { win: false, home: "/Users/a".into(), self_pids: vec![], fallback_dir: std::env::temp_dir().join("ccm-mcpdesk-fb"), tmp_root: std::env::temp_dir().join("ccm-mcpdesk-tmp"), deadline_ms: 5000 }
}

fn call(tool: &str, extra: Value) -> Value {
    let mut c = json!({"id": "1", "from": "pane1", "cwd": "/Users/a/app", "pid": 10, "name": "app\u{1}x", "tool": tool});
    for (k, v) in extra.as_object().unwrap() {
        c[k.as_str()] = v.clone();
    }
    c
}

fn report() -> Value {
    json!({"at": "t", "sessions": [], "servers": [{"pid": 12, "start": "1", "name": "vite", "kind": "dev-server", "ports": [{"port": 5173}], "cwd": "/Users/a/app", "cmd": "node vite", "idleSinceMs": null, "orphan": false}]})
}

fn fake() -> Fake {
    Fake { report: Some(report()), rows: vec![ProcRow { pid: 10, ppid: 1, start_ms: None }], ..Default::default() }
}

#[test]
fn list_servers_needs_a_report() {
    let none = Fake::default();
    assert_eq!(run(&none, &opts(), &call("list_servers", json!({}))), json!({"ok": false, "error": "no-report"}));
    let r = run(&fake(), &opts(), &call("list_servers", json!({})));
    assert_eq!(r["servers"][0]["mine"], true);
    assert_eq!(r["at"], "t");
}

#[test]
fn free_port_confirms_once_and_maps_errors() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let f = fake();
    let r = run(&f, &opts(), &call("free_port", json!({"port": 5173})));
    assert_eq!(r, json!({"ok": true, "tool": "free_port", "port": 5173, "stopped": [{"pid": 12, "name": "vite"}]}));
    assert_eq!(f.kill.borrow()[0], (vec![12], "app x".to_string(), 5173));
    let cancelled = Fake { kill_result: Some(json!({"ok": false, "error": "cancelled"})), ..fake() };
    assert_eq!(run(&cancelled, &opts(), &call("free_port", json!({"port": 5173}))), json!({"ok": false, "error": "cancelled"}));
    let invalid = Fake { kill_result: Some(json!({"ok": false, "error": "invalid"})), ..fake() };
    assert_eq!(run(&invalid, &opts(), &call("free_port", json!({"port": 5173}))), json!({"ok": false, "error": "failed"}));
    assert_eq!(run(&fake(), &opts(), &call("free_port", json!({"port": 9}))), json!({"ok": false, "error": "not-found"}));
}

#[test]
fn preview_layout_refuses_outside_and_maps_render_codes() {
    let f = fake();
    assert_eq!(run(&f, &opts(), &call("preview_layout", json!({"path": "/Users/a/other/x.xml", "device": "phone", "night": false}))), json!({"ok": false, "error": "outside"}));
    let busy = Fake { render: Some(json!({"ok": false, "code": "starting", "retryInSec": 8})), ..fake() };
    assert_eq!(run(&busy, &opts(), &call("preview_layout", json!({"path": "/Users/a/app/x.xml", "device": "phone", "night": false}))), json!({"ok": false, "error": "starting", "retryInSec": 8}));
    let odd = Fake { render: Some(json!({"ok": false, "code": "weird", "detail": "d"})), ..fake() };
    assert_eq!(run(&odd, &opts(), &call("preview_layout", json!({"path": "/Users/a/app/x.xml", "device": "tablet", "night": true}))), json!({"ok": false, "error": "failed"}));
}

#[test]
fn telegram_flows() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let off = Fake::default();
    assert_eq!(run(&off, &opts(), &call("telegram_notify", json!({"state": "status"}))), json!({"ok": false, "error": "unavailable"}));
    let f = Fake { tg: RefCell::new(json!({"configured": true, "enabled": false, "receiving": false, "owner": {"name": "Jin"}, "routes": [{"label": "A"}]})), receive: 0, ..fake() };
    let r = run(&f, &opts(), &call("telegram_notify", json!({"state": "on"})));
    assert_eq!(r, json!({"ok": true, "tool": "telegram_notify", "enabled": true, "configured": true, "projects": ["A"], "routed": false}));
    let r = run(&f, &opts(), &call("telegram_receive", json!({"state": "on"})));
    assert_eq!(r, json!({"ok": true, "tool": "telegram_receive", "receiving": true, "paired": true, "owner": "Jin"}));
    let no = Fake { tg: RefCell::new(json!({"configured": true, "owner": {"name": "J"}, "receiving": false})), receive: 1, ..fake() };
    assert_eq!(run(&no, &opts(), &call("telegram_receive", json!({"state": "on"}))), json!({"ok": false, "error": "cancelled"}));
    let unpaired = Fake { tg: RefCell::new(json!({"configured": true, "owner": null})), ..fake() };
    assert_eq!(run(&unpaired, &opts(), &call("telegram_receive", json!({"state": "on"}))), json!({"ok": false, "error": "not-paired"}));
    let both = run(&f, &opts(), &call("telegram_send", json!({"text": "t", "file": "/a", "buttons": [{"label": "x"}]})));
    assert_eq!(both, json!({"ok": false, "error": "buttons-file"}));
    let sent = Fake { tg_report: Some(json!({"ok": true, "topic": "T", "buttons": 2})), ..Fake { tg: RefCell::new(json!({"configured": true})), ..fake() } };
    assert_eq!(run(&sent, &opts(), &call("telegram_send", json!({"text": "t"}))), json!({"ok": true, "tool": "telegram_send", "topic": "T", "buttons": 2}));
    let bad = Fake { tg_report: Some(json!({"ok": false, "error": "rate"})), ..Fake { tg: RefCell::new(json!({"configured": true})), ..fake() } };
    assert_eq!(run(&bad, &opts(), &call("telegram_send", json!({"text": "t"}))), json!({"ok": false, "error": "rate", "detail": "rate"}));
}

fn png_data() -> String {
    "data:image/png;base64,iVBORw0KGgo=".to_string()
}

fn snap() -> Value {
    json!({"adb": "/adb", "devices": [{"id": "A1", "name": "Pixel", "online": true, "state": "ready"}, {"id": "B2", "name": "Tab", "online": true, "state": "ready"}, {"id": "C3", "name": "Off", "online": false, "state": "ready"}]})
}

#[test]
fn screenshot_picks_the_device_and_reports_refusals() {
    let tmp = std::env::temp_dir().join(format!("ccm-mcpshot-{}", std::process::id()));
    let call = json!({"cwd": "/Users/a/app"});
    let go = |f: &Fake, c: &Value| screenshot(f, &PathBuf::from(&tmp), 5000, c);
    assert_eq!(go(&Fake::default(), &call), json!({"ok": false, "error": "unavailable"}));
    let noadb = Fake { snapshot: Some(json!({"adb": null, "devices": []})), ..Default::default() };
    assert_eq!(go(&noadb, &call)["refused"]["code"], "adb-missing");
    let two = Fake { snapshot: Some(snap()), ..Default::default() };
    let r = go(&two, &call);
    assert_eq!(r["refused"]["code"], "several");
    assert_eq!(r["devices"], json!([{"serial": "A1", "name": "Pixel"}, {"serial": "B2", "name": "Tab"}]));
    assert_eq!(go(&two, &json!({"cwd": "/x", "serial": "C3"}))["refused"]["code"], "not-connected");
    let run = Fake { snapshot: Some(snap()), runs: vec![json!({"state": "running", "deviceId": "B2", "cwd": "/Users/a/app", "startedAt": 5})], cap: Some(json!({"ok": true, "png": png_data(), "width": 1, "height": 2})), ..Default::default() };
    let r = go(&run, &call);
    assert_eq!(r["shot"]["serial"], "B2");
    assert_eq!(r["shot"]["saved"], "temp");
    assert!(std::fs::read(r["shot"]["path"].as_str().unwrap()).unwrap().starts_with(&[0x89, 0x50]));
    let secure = Fake { snapshot: Some(snap()), cap: Some(json!({"ok": false, "error": "secure"})), ..Default::default() };
    assert_eq!(go(&secure, &json!({"cwd": "/x", "serial": "A1"}))["refused"]["code"], "secure");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn disk_tools_are_forwarded_to_the_host_untouched() {
    let none = Fake::default();
    for tool in ["disk_search", "disk_usage", "disk_propose_delete"] {
        assert_eq!(run(&none, &opts(), &call(tool, json!({}))), json!({"ok": false, "error": "unavailable"}));
    }
    let f = Fake { disk: Some(json!({"ok": true, "tool": "disk_search", "total": 0, "ms": 0, "items": []})), ..Default::default() };
    let r = run(&f, &opts(), &call("disk_search", json!({"query": "zip", "limit": 5})));
    assert_eq!(r["tool"], "disk_search");
    let sent = f.disk_calls.borrow()[0].clone();
    assert_eq!(sent["query"], "zip");
    assert_eq!(sent["name"], "appx");
}

struct DeviceDeps {
    snap: Value,
    live: Option<&'static str>,
    ops: RefCell<Vec<Value>>,
}

impl Deps for DeviceDeps {
    fn render(&self, _f: &str, _d: &Value, _n: bool, _s: &str) -> Value {
        Value::Null
    }
    fn write_shot(&self, _png: &[u8], _name: &str) -> Option<String> {
        None
    }
    fn report(&self) -> Option<Value> {
        None
    }
    fn proc_rows(&self) -> Option<Vec<ProcRow>> {
        None
    }
    fn kill(&self, _t: &[Target], _pane: &str, _port: i64) -> Value {
        Value::Null
    }
    fn confirm_receive(&self, _p: &str, _o: &str) -> i64 {
        -1
    }
    fn tg_available(&self) -> bool {
        false
    }
    fn tg_state(&self) -> Value {
        Value::Null
    }
    fn tg_set(&self, _patch: Value) -> Value {
        Value::Null
    }
    fn tg_route_for(&self, _cwd: &str) -> Value {
        Value::Null
    }
    fn tg_report(&self, _body: Value) -> Value {
        Value::Null
    }
    fn snapshot(&self) -> Option<Value> {
        Some(self.snap.clone())
    }
    fn screencap(&self, _s: &str, _limit_ms: u64) -> Value {
        Value::Null
    }
    fn runs(&self) -> Vec<Value> {
        self.live.iter().map(|id| json!({"state": "running", "deviceId": id, "cwd": "/Users/a/app", "startedAt": 5})).collect()
    }
    fn capture_active(&self) -> bool {
        false
    }
    fn device(&self, op: &Value) -> Value {
        self.ops.borrow_mut().push(op.clone());
        json!({"ok": true, "via": "agent"})
    }
}

#[test]
fn device_tools_pick_the_device_like_the_screenshot() {
    let dev = |id: &str| json!({"id": id, "name": format!("Phone {id}"), "online": true, "state": "ready"});
    let d = DeviceDeps { snap: json!({"adb": "/a", "devices": [dev("A"), dev("B")]}), live: Some("B"), ops: RefCell::default() };
    let req = json!({"request": {"op": "act", "serial": "EVIL", "from": "other-pane", "action": {"type": "tap", "x": 1, "y": 1}}});
    let r = run(&d, &opts(), &call("device_input", req.clone()));
    assert_eq!(r, json!({"ok": true, "via": "agent", "tool": "device_input", "serial": "B", "name": "Phone B"}));
    assert_eq!((&d.ops.borrow()[0]["serial"], &d.ops.borrow()[0]["from"]), (&json!("B"), &json!("pane1")));
    let mut far = call("device_input", req.clone());
    far["cwd"] = json!("/elsewhere");
    let r = run(&d, &opts(), &far);
    assert_eq!((&r["error"], r["devices"].as_array().unwrap().len()), (&json!("several"), 2));
    far["serial"] = json!("C");
    assert_eq!(run(&d, &opts(), &far)["error"], "not-connected");
    let none = DeviceDeps { snap: json!({"adb": null}), live: None, ops: RefCell::default() };
    assert_eq!(run(&none, &opts(), &call("device_screen", json!({})))["error"], "adb-missing");
    assert_eq!(d.ops.borrow().len(), 1);
}

#[test]
fn device_tools_do_not_move_to_another_device() {
    let one = json!({"adb": "/a", "devices": [{"id": "A", "name": "Phone A", "online": true, "state": "ready"}]});
    let req = json!({"request": {"op": "act", "action": {"type": "tap", "x": 1, "y": 1}}});
    let gone = DeviceDeps { snap: one.clone(), live: Some("B"), ops: RefCell::default() };
    for tool in ["device_input", "device_ui_tap", "device_clipboard", "device_screen", "device_batch", "device_ui_tree"] {
        let r = run(&gone, &opts(), &call(tool, req.clone()));
        assert_eq!(r, json!({"ok": false, "error": "not-connected", "devices": [{"serial": "A", "name": "Phone A"}]}), "{tool}");
    }
    assert!(gone.ops.borrow().is_empty());
    let idle = DeviceDeps { snap: one, live: None, ops: RefCell::default() };
    let r = run(&idle, &opts(), &call("device_input", req));
    assert_eq!((&r["ok"], &r["serial"], &r["name"]), (&json!(true), &json!("A"), &json!("Phone A")));
}
